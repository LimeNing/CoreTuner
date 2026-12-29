//! In-memory frame-rate and CPU-scheduling history for the dashboard charts.
//!
//! Frame rate is the *screen update rate*: DXGI desktop duplication (public,
//! read-only, no injection / ETW / admin) is polled and a frame is counted only
//! when the sampled screen region actually changed. Collection runs only while
//! a whitelisted game is running, independently of the core-binding switch.
//! CPU utilization comes from GetSystemTimes plus CoreTuner's policy state.
//! Samples live in RAM only (about 2 minutes) and are never persisted.

use serde::Serialize;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::Interface;
use windows::Win32::Foundation::{FILETIME, HMODULE};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_BOX,
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_FLAG, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
    D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIDevice, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication,
    DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};
use windows::Win32::System::Threading::GetSystemTimes;

const MAX_SAMPLES: usize = 120;
/// Screen region compared for frame changes (centered on the primary display).
const REGION_W: u32 = 480;
const REGION_H: u32 = 270;

#[derive(Clone, Serialize)]
pub struct Sample {
    /// Unix epoch milliseconds.
    pub t: u64,
    /// Screen update frames per second (None when not recording / no game / unavailable).
    pub fps: Option<f32>,
    /// System CPU utilization percent (None until two samples or when off).
    pub cpu: Option<f32>,
    pub unparked: bool,
    pub active: bool,
    pub scheduler_enabled: bool,
    pub game_running: bool,
    pub game_cores: u32,
    pub bg_cores: u32,
}

static HISTORY: Mutex<VecDeque<Sample>> = Mutex::new(VecDeque::new());

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

fn filetime(v: FILETIME) -> u64 {
    ((v.dwHighDateTime as u64) << 32) | v.dwLowDateTime as u64
}

/// (busy ticks, total ticks); kernel time includes idle time.
fn system_times() -> Option<(u64, u64)> {
    let (mut idle, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    unsafe {
        GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()?;
    }
    let total = filetime(kernel).saturating_add(filetime(user));
    Some((total.saturating_sub(filetime(idle)), total))
}

fn cpu_percent(prev: (u64, u64), cur: (u64, u64)) -> Option<f32> {
    if cur.1 <= prev.1 || cur.0 < prev.0 {
        return None;
    }
    Some((((cur.0 - prev.0) as f64 / (cur.1 - prev.1) as f64) * 100.0).clamp(0.0, 100.0) as f32)
}

/// DXGI desktop-duplication probe that counts frames whose sampled region
/// actually changed since the previous frame.
struct FpsProbe {
    context: ID3D11DeviceContext,
    duplication: IDXGIOutputDuplication,
    staging: ID3D11Texture2D,
    /// (left, top, width, height) of the compared region in desktop coordinates.
    region: (u32, u32, u32, u32),
    prev: Vec<u8>,
    _device: ID3D11Device,
}

impl FpsProbe {
    fn new() -> Option<Self> {
        let mut device_out: Option<ID3D11Device> = None;
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_FLAG(0),
                None,
                D3D11_SDK_VERSION,
                Some(&mut device_out),
                None,
                None,
            )
        }
        .ok()?;
        let device = device_out?;
        let dxgi_device: IDXGIDevice = device.cast().ok()?;
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
        let mut ai = 0u32;
        loop {
            let Ok(adapter) = (unsafe { factory.EnumAdapters1(ai) }) else {
                break;
            };
            ai += 1;
            let mut oi = 0u32;
            loop {
                let Ok(output) = (unsafe { adapter.EnumOutputs(oi) }) else {
                    break;
                };
                oi += 1;
                let Ok(out_desc) = (unsafe { output.GetDesc() }) else {
                    continue;
                };
                let r = out_desc.DesktopCoordinates;
                if !out_desc.AttachedToDesktop.as_bool()
                    || r.left > 0
                    || r.top > 0
                    || r.right <= 0
                    || r.bottom <= 0
                {
                    continue;
                }
                let sw = (r.right - r.left).max(1) as u32;
                let sh = (r.bottom - r.top).max(1) as u32;
                let out1: IDXGIOutput1 = output.cast().ok()?;
                let duplication = unsafe { out1.DuplicateOutput(&dxgi_device) }.ok()?;
                let w = REGION_W.min(sw);
                let h = REGION_H.min(sh);
                let left = (r.left + ((sw - w) / 2) as i32).max(0) as u32;
                let top = (r.top + ((sh - h) / 2) as i32).max(0) as u32;
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: w,
                    Height: h,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                };
                let mut staging_out = None;
                unsafe { device.CreateTexture2D(&desc, None, Some(&mut staging_out)) }.ok()?;
                let staging = staging_out?;
                let context = unsafe { device.GetImmediateContext() }.ok()?;
                return Some(Self {
                    context,
                    duplication,
                    staging,
                    region: (left, top, w, h),
                    prev: Vec::new(),
                    _device: device,
                });
            }
        }
        None
    }

    /// Copy the sampled region of one presented frame and report whether it
    /// differs from the previous one.
    fn copy_and_compare(&mut self, tex: &ID3D11Texture2D) -> bool {
        let (left, top, w, h) = self.region;
        let bx = D3D11_BOX {
            left,
            top,
            front: 0,
            right: left + w,
            bottom: top + h,
            back: 1,
        };
        unsafe {
            self.context.CopySubresourceRegion(
                &self.staging,
                0,
                0,
                0,
                0,
                tex,
                0,
                Some(&bx),
            );
        }
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        if unsafe {
            self.context
                .Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
        }
        .is_err()
        {
            return false;
        }
        let row_bytes = (w * 4) as usize;
        let total = row_bytes * h as usize;
        let changed = unsafe {
            if self.prev.len() != total {
                self.prev.resize(total, 0);
            }
            let mut diff = false;
            for y in 0..h as usize {
                let row = std::slice::from_raw_parts(
                    (mapped.pData as *const u8).add(y * mapped.RowPitch as usize),
                    row_bytes,
                );
                let p = &mut self.prev[y * row_bytes..(y + 1) * row_bytes];
                if row != p {
                    p.copy_from_slice(row);
                    diff = true;
                }
            }
            diff
        };
        unsafe { self.context.Unmap(&self.staging, 0) };
        changed
    }

    /// Poll for `span`, returning the number of frames whose sampled region
    /// changed, or None if desktop duplication was lost.
    fn sample_window(&mut self, span: Duration) -> Option<u32> {
        let deadline = Instant::now() + span;
        let mut changed = 0u32;
        while Instant::now() < deadline {
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource = None;
            match unsafe {
                self.duplication
                    .AcquireNextFrame(5, &mut info, &mut resource)
            } {
                Ok(()) => {
                    if let Some(res) = resource {
                        if let Ok(tex) = res.cast::<ID3D11Texture2D>() {
                            if self.copy_and_compare(&tex) {
                                changed += 1;
                            }
                        }
                    }
                    let _ = unsafe { self.duplication.ReleaseFrame() };
                }
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {}
                Err(_) => return None,
            }
        }
        Some(changed)
    }
}

pub fn history() -> Vec<Sample> {
    HISTORY
        .lock()
        .map(|h| h.iter().cloned().collect())
        .unwrap_or_default()
}

/// One sampler for the process lifetime; reads config each tick so the two
/// record switches are independent of the scheduler/core-binding switches.
pub fn spawn() {
    std::thread::spawn(move || {
        let mut probe: Option<FpsProbe> = None;
        loop {
            let c = crate::guard::get();
            if !c.record_fps && !c.record_sched {
                probe = None;
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
            let t0 = Instant::now();
            let cpu0 = if c.record_sched { system_times() } else { None };
            let ps = crate::guard::policy_state();
            let mut fps: Option<f32> = None;
            if c.record_fps && ps.game_running {
                if probe.is_none() {
                    probe = FpsProbe::new();
                }
                if let Some(p) = probe.as_mut() {
                    let w0 = Instant::now();
                    match p.sample_window(Duration::from_secs(1)) {
                        Some(frames) => {
                            let secs = w0.elapsed().as_secs_f32();
                            if secs > 0.2 {
                                fps = Some((frames as f32 / secs).clamp(0.0, 1000.0));
                            }
                        }
                        None => {
                            // ACCESS_LOST (mode switch / exclusive fullscreen): back off
                            // briefly instead of spinning device creation every loop.
                            probe = None;
                            std::thread::sleep(Duration::from_millis(500));
                        }
                    }
                } else {
                    std::thread::sleep(Duration::from_secs(1));
                }
            } else {
                probe = None;
                std::thread::sleep(Duration::from_secs(1));
            }
            let _ = t0.elapsed();
            let cpu = cpu0.and_then(|a| system_times().and_then(|b| cpu_percent(a, b)));
            let sample = Sample {
                t: now_ms(),
                fps,
                cpu,
                unparked: ps.unparked,
                active: ps.active,
                scheduler_enabled: ps.scheduler_enabled,
                game_running: ps.game_running,
                game_cores: if ps.active { ps.game_sets.len() as u32 } else { 0 },
                bg_cores: if ps.active { ps.bg_sets.len() as u32 } else { 0 },
            };
            if let Ok(mut h) = HISTORY.lock() {
                h.push_back(sample);
                while h.len() > MAX_SAMPLES {
                    h.pop_front();
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::cpu_percent;

    #[test]
    fn cpu_delta_needs_progress() {
        assert_eq!(cpu_percent((100, 200), (150, 300)), Some(50.0));
        assert_eq!(cpu_percent((100, 200), (100, 200)), None);
        assert_eq!(cpu_percent((100, 200), (90, 300)), None);
    }
}
