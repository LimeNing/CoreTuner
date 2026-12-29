#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod cpu;
mod guard;
mod power;
mod affinity;
mod topology;
mod games;
mod store;
mod record;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE, INFINITE};
use windows::Win32::System::Registry::*;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};

#[tauri::command]
fn status() -> Result<power::Status, String> {
    power::status()
}

#[tauri::command]
fn set_unpark(on: bool) -> Result<power::Status, String> {
    guard::set_manual(on)
}

#[tauri::command]
fn get_config() -> guard::Config {
    guard::get()
}

#[tauri::command]
fn set_config(cfg: guard::Config) -> Result<guard::Config, String> {
    guard::set(cfg)
}

#[tauri::command]
fn topology_report() -> String {
    guard::topology_report()
}

#[tauri::command]
fn restore_scheduling() {
    guard::restore_scheduling();
}

#[tauri::command]
fn topology_detail() -> topology::TopologyDetail {
    guard::topology_detail()
}

#[tauri::command]
fn apply_now() {
    guard::apply_now();
}

#[tauri::command]
fn launch_game(exe: String, path: Option<String>) -> Result<(), String> {
    guard::launch_game(&exe, path.as_deref())
}

#[tauri::command]
async fn scan_games() -> Vec<games::GameCandidate> {
    tauri::async_runtime::spawn_blocking(games::scan).await.unwrap_or_default()
}

#[tauri::command]
async fn scan_local_apps() -> Vec<games::LocalApp> {
    tauri::async_runtime::spawn_blocking(games::scan_local_apps).await.unwrap_or_default()
}

#[tauri::command]
async fn scan_background() -> Vec<games::GameCandidate> {
    tauri::async_runtime::spawn_blocking(games::scan_background).await.unwrap_or_default()
}

#[tauri::command]
async fn pick_game_exe() -> Option<String> {
    tauri::async_runtime::spawn_blocking(games::pick_exe).await.ok().flatten()
}

#[tauri::command]
fn policy_state() -> guard::PolicyState {
    guard::policy_state()
}

#[tauri::command]
fn record_history() -> Vec<record::Sample> {
    record::history()
}

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const RUN_VAL: PCWSTR = w!("CoreTuner");

#[tauri::command]
fn get_autostart() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VAL, RRF_RT_REG_SZ, None, None, None) == ERROR_SUCCESS }
}

#[tauri::command]
fn set_autostart(on: bool) -> Result<bool, String> {
    let r = unsafe {
        if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let cmd: Vec<u16> = format!("\"{}\" --tray", exe.display()).encode_utf16().chain([0]).collect();
            RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VAL, REG_SZ.0, Some(cmd.as_ptr() as _), (cmd.len() * 2) as u32)
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VAL)
        }
    };
    if r == ERROR_SUCCESS || (!on && r == ERROR_FILE_NOT_FOUND) { Ok(on) } else { Err(format!("Windows error {}", r.0)) }
}

/// One-time migration of the pre-1.0.1 `Coreflow` autostart value: move it to the
/// new CoreTuner value pointing at this executable, so upgrading neither loses
/// autostart nor keeps launching the old binary.
fn migrate_legacy_autostart() {
    const OLD_VAL: PCWSTR = w!("Coreflow");
    unsafe {
        let mut size = 0u32;
        let r = RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, OLD_VAL, RRF_RT_REG_SZ, None, None, Some(&mut size as *mut u32));
        if r != ERROR_SUCCESS || size == 0 {
            return;
        }
        let Ok(exe) = std::env::current_exe() else { return; };
        let cmd: Vec<u16> = format!("\"{}\" --tray", exe.display()).encode_utf16().chain([0]).collect();
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VAL, REG_SZ.0, Some(cmd.as_ptr() as _), (cmd.len() * 2) as u32);
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, OLD_VAL);
    }
}

#[tauri::command]
fn cores() -> Result<Vec<cpu::Core>, String> {
    cpu::cores()
}

/// The window is created on demand and destroyed on close, so the webview costs no RAM while in the tray.
fn show(app: &AppHandle) -> bool {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.set_focus();
        return true;
    }
    let data_dir = webview_data_dir();
    boot_log(&format!("webview data dir={}", data_dir.display()));
    let r = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("CoreTuner")
        .inner_size(1000.0, 680.0)
        .min_inner_size(860.0, 560.0)
        .resizable(true)
        .maximizable(true)
        .decorations(false)
        .data_directory(data_dir)
        .center()
        .build();
    match r {
        Ok(_) => {
            boot_log("main window built");
            true
        }
        Err(e) => {
            boot_log(&format!("main window build error: {e:?}"));
            false
        }
    }
}

/// WebView2's default user-data folder sits next to the exe, which can be
/// non-writable (e.g. a sandboxed/read-only folder), surfacing as os error 5
/// on window creation. Prefer a folder under the user's local app data.
fn webview_data_dir() -> std::path::PathBuf {
    let mut bases: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("LOCALAPPDATA") {
        if !p.is_empty() {
            bases.push(std::path::PathBuf::from(p).join("CoreTuner").join("WebView2"));
        }
    }
    if let Ok(p) = std::env::var("APPDATA") {
        if !p.is_empty() {
            bases.push(std::path::PathBuf::from(p).join("CoreTuner").join("WebView2"));
        }
    }
    bases.push(std::env::temp_dir().join("CoreTuner-WebView2"));
    for p in &bases {
        if std::fs::create_dir_all(p).is_ok() {
            return p.clone();
        }
    }
    bases.into_iter().next().unwrap_or_else(|| std::env::temp_dir().join("CoreTuner-WebView2"))
}

/// Diagnostics for startup failures: append-only log under %APPDATA%\unpark-cpu\startup.log
const BOOT_LOG_MAX: u64 = 256 * 1024;

fn boot_log(msg: &str) {
    use std::io::Write;
    let path = match std::env::var("CORETUNER_BOOT_LOG") {
        Ok(p) if !p.is_empty() => std::path::PathBuf::from(p),
        _ => std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or_default())
            .join("unpark-cpu")
            .join("startup.log"),
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Keep the local diagnostics log bounded: it contains local paths/arguments and
    // is only meant for startup troubleshooting.
    if let Ok(m) = std::fs::metadata(&path) {
        if m.len() >= BOOT_LOG_MAX {
            let _ = std::fs::write(&path, b"");
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{msg}");
    }
}

const MENU_SIZE: (f64, f64) = (210.0, 112.0);

/// When the popup was shown (ms since epoch). Right after a tray click the shell often steals focus back;
/// blurs in that grace window re-take focus instead of closing the popup.
static MENU_SHOWN_AT: AtomicU64 = AtomicU64::new(0);
const MENU_GRACE_MS: u64 = 800;
static MENU_LAST_USED: AtomicU64 = AtomicU64::new(0);
const MENU_KEEP_MS: u64 = 20_000;

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Hide (not destroy): the popup stays warm for a while so the next right-click is instant.
fn close_menu(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("menu") {
        let _ = w.hide();
        MENU_LAST_USED.store(now_ms(), Ordering::SeqCst);
    }
}

/// Build the popup hidden, so a right-click only has to show it. Called when the mouse reaches the tray icon.
/// A reaper destroys it after MENU_KEEP_MS of no use, so idle RAM stays near zero.
fn prewarm_menu(app: &AppHandle) {
    MENU_LAST_USED.store(now_ms(), Ordering::SeqCst);
    if app.get_webview_window("menu").is_some() {
        return;
    }
    MENU_SHOWN_AT.store(now_ms(), Ordering::SeqCst); // blurs fired while the window is built must not close it
    let built = WebviewWindowBuilder::new(app, "menu", WebviewUrl::App("menu.html".into()))
        .inner_size(MENU_SIZE.0, MENU_SIZE.1)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build();
    if built.is_err() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        let Some(w) = app.get_webview_window("menu") else { break };
        if matches!(w.is_visible(), Ok(true)) {
            MENU_LAST_USED.store(now_ms(), Ordering::SeqCst);
        } else if now_ms().saturating_sub(MENU_LAST_USED.load(Ordering::SeqCst)) > MENU_KEEP_MS {
            let _ = w.destroy();
            break;
        }
    });
}

/// Tray right-click: a small styled window above the cursor (native tray menus cannot be themed).
fn popup_menu(app: &AppHandle, pos: PhysicalPosition<f64>) {
    prewarm_menu(app); // no-op when already warm
    let Some(w) = app.get_webview_window("menu") else { return };
    let sf = w.scale_factor().unwrap_or(1.0);
    let (ww, wh, gap) = (MENU_SIZE.0 * sf, MENU_SIZE.1 * sf, 8.0 * sf);
    let (mx, my, mw, mh) = app
        .monitor_from_point(pos.x, pos.y)
        .ok()
        .flatten()
        .map(|m| (m.position().x as f64, m.position().y as f64, m.size().width as f64, m.size().height as f64))
        .unwrap_or((0.0, 0.0, 1e9, 1e9));
    let x = (pos.x - ww / 2.0).clamp(mx, (mx + mw - ww).max(mx));
    let y = if pos.y - wh - gap >= my { pos.y - wh - gap } else { pos.y + gap };
    let _ = w.set_position(PhysicalPosition::new(x, y.min(my + mh - wh)));
    let _ = app.emit_to("menu", "refresh", ()); // a warm popup may hold a stale state
    MENU_SHOWN_AT.store(now_ms(), Ordering::SeqCst); // restart the grace window at the real show
    let _ = w.show();
    let _ = w.set_focus();
    // if focus never sticks, no blur event will ever fire: hide it once the grace window ends
    std::thread::sleep(std::time::Duration::from_millis(MENU_GRACE_MS + 150));
    if matches!(w.is_focused(), Ok(false)) {
        let _ = w.hide();
    }
}

#[tauri::command]
async fn open_main(app: AppHandle) {
    close_menu(&app);
    show(&app);
}

#[tauri::command]
fn tray_toggle(app: AppHandle) -> Result<(), String> {
    let s = guard::set_manual(!power::unparked_now()?)?;
    let _ = app.emit("status", s);
    close_menu(&app);
    Ok(())
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

/// `coretuner --on|--off|--status|--report|--scan` runs without opening the window.
fn cli() -> Option<i32> {
    use std::io::Write;
    let arg = std::env::args().nth(1)?;
    if !matches!(arg.as_str(), "--on" | "--off" | "--status" | "--report" | "--scan" | "--scan-bg") {
        return None;
    }
    unsafe { let _ = windows::Win32::System::Console::AttachConsole(u32::MAX); }
    let mut out = std::fs::OpenOptions::new().write(true).open("CONOUT$").ok();
    if arg == "--report" {
        let msg = topology::report();
        if writeln!(std::io::stdout(), "{msg}").is_err() {
            if let Some(o) = out.as_mut() { let _ = writeln!(o, "{msg}"); }
        }
        return Some(0);
    }
    if arg == "--scan" {
        let msg = games::cli_report();
        if writeln!(std::io::stdout(), "{msg}").is_err() {
            if let Some(o) = out.as_mut() { let _ = writeln!(o, "{msg}"); }
        }
        return Some(0);
    }
    if arg == "--scan-bg" {
        let msg = games::cli_bg_report();
        if writeln!(std::io::stdout(), "{msg}").is_err() {
            if let Some(o) = out.as_mut() { let _ = writeln!(o, "{msg}"); }
        }
        return Some(0);
    }
    let r = match arg.as_str() {
        "--on" => guard::set_manual(true),
        "--off" => guard::set_manual(false),
        _ => power::status(),
    };
    let msg = match &r {
        Ok(s) => format!("{}: {}", s.scheme, if s.unparked { "unparked" } else { "Windows parking" }),
        Err(e) => format!("error: {e}"),
    };
    // redirected/piped stdout works as is; otherwise fall back to the parent console
    if writeln!(std::io::stdout(), "{msg}").is_err() {
        if let Some(o) = out.as_mut() { let _ = writeln!(o, "{msg}"); }
    }
    Some(r.is_err() as i32)
}

/// Returns true when another CoreTuner (or legacy Coreflow) GUI instance already
/// holds its per-session mutex.
fn already_running() -> bool {
    unsafe {
        match CreateMutexW(None, false, w!("Local\\CoreTunerSingleInstance")) {
            // Keep the handle open for the process lifetime; the OS releases it on exit.
            Ok(_h) => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    return true;
                }
            }
            Err(_) => return false,
        }
        // Upgrade bridge: v0.1.x Coreflow used a different mutex. If it is still
        // running, wake its window and do not start a second guardian. If it is
        // not running, hold the legacy mutex for this process lifetime so a later
        // old-binary launch exits before touching the shared config/power state.
        if let Ok(old) = CreateMutexW(None, false, w!("Local\\CoreflowSingleInstance")) {
            if GetLastError() == ERROR_ALREADY_EXISTS {
                if let Ok(ev) = OpenEventW(EVENT_MODIFY_STATE, false, w!("Local\\CoreflowShowMain")) {
                    let _ = SetEvent(ev);
                    let _ = CloseHandle(ev);
                }
                let _ = CloseHandle(old);
                return true;
            }
            // Intentionally keep `old` open; the OS releases it on exit.
        }
        false
    }
}

const SHOW_EVENT: PCWSTR = w!("Local\\CoreTunerShowMain");

/// A later launch signals this event so the running instance shows its main
/// window again (for example after the window was closed to the tray).
fn signal_show_main() -> bool {
    unsafe {
        match OpenEventW(EVENT_MODIFY_STATE, false, SHOW_EVENT) {
            Ok(h) => {
                let ok = SetEvent(h).is_ok();
                let _ = CloseHandle(h);
                ok
            }
            Err(_) => false,
        }
    }
}

fn spawn_show_listener(app: AppHandle) {
    unsafe {
        let Ok(event) = CreateEventW(None, false, false, SHOW_EVENT) else {
            boot_log("show event create error");
            return;
        };
        let raw = event.0 as usize;
        std::thread::spawn(move || {
            let event = HANDLE(raw as *mut std::ffi::c_void);
            loop {
                if WaitForSingleObject(event, INFINITE) != WAIT_OBJECT_0 {
                    break;
                }
                let ok = show(&app);
                boot_log(&format!("show event handled ok={ok}"));
            }
        });
    }
}

fn main() {
    if let Some(code) = cli() {
        std::process::exit(code);
    }
    // Single instance: a second GUI launch exits instead of spawning another window/tray icon.
    if already_running() {
        if signal_show_main() {
            boot_log("another instance is running; main window signaled");
        } else {
            boot_log("another instance is running; exiting");
        }
        std::process::exit(0);
    }
    boot_log(&format!("main start args={:?}", std::env::args().collect::<Vec<_>>()));
    let built = tauri::Builder::default()
        .setup(|app| {
            boot_log("setup enter");
            migrate_legacy_autostart();
            let tray_res = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("CoreTuner")
                // building a window on the event-loop thread deadlocks on Windows: use worker threads
                .on_tray_icon_event(|t, e| match e {
                    TrayIconEvent::Enter { .. } | TrayIconEvent::Move { .. } => {
                        // hovering the icon: start warming the popup (throttled, Move fires constantly)
                        if now_ms().saturating_sub(MENU_LAST_USED.load(Ordering::SeqCst)) > 1000 {
                            MENU_LAST_USED.store(now_ms(), Ordering::SeqCst);
                            let app = t.app_handle().clone();
                            std::thread::spawn(move || prewarm_menu(&app));
                        }
                    }
                    TrayIconEvent::Click { button, button_state: MouseButtonState::Up, position, .. } => {
                        let app = t.app_handle().clone();
                        match button {
                            MouseButton::Left => { std::thread::spawn(move || show(&app)); }
                            MouseButton::Right => { std::thread::spawn(move || popup_menu(&app, position)); }
                            _ => {}
                        }
                    }
                    _ => {}
                })
                .build(app);
            if let Err(e) = tray_res {
                boot_log(&format!("tray build error: {e}"));
                return Err(e.into());
            }
            boot_log("tray built");
            spawn_show_listener(app.handle().clone());
            if !std::env::args().any(|a| a == "--tray") {
                if show(app.handle()) {
                    boot_log("show returned");
                } else {
                    boot_log("initial window failed; exiting to release single-instance lock");
                    std::process::exit(1);
                }
            }
            guard::spawn(app.handle().clone());
            record::spawn();
            cpu::trim();
            Ok(())
        })
        .on_window_event(|w, e| {
            if w.label() == "main" && matches!(e, WindowEvent::Destroyed) {
                cpu::close();
                if guard::get().background {
                    cpu::trim();
                } else {
                    w.app_handle().exit(0);
                }
            }
            if let (true, WindowEvent::Focused(false)) = (w.label() == "menu", e) {
                if now_ms().saturating_sub(MENU_SHOWN_AT.load(Ordering::SeqCst)) < MENU_GRACE_MS {
                    let w = w.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(60));
                        let _ = w.set_focus();
                    });
                } else {
                    let _ = w.hide();
                    MENU_LAST_USED.store(now_ms(), Ordering::SeqCst);
                }
            }
            if w.label() == "menu" && matches!(e, WindowEvent::Destroyed) {
                cpu::trim();
            }
        })
        .invoke_handler(tauri::generate_handler![status, set_unpark, cores, get_config, set_config, topology_report, topology_detail, restore_scheduling, apply_now, launch_game, scan_games, scan_local_apps, scan_background, pick_game_exe, policy_state, record_history, get_autostart, set_autostart, open_main, tray_toggle, quit_app])
        .build(tauri::generate_context!());
    let app = match built {
        Ok(a) => {
            boot_log("tauri built");
            a
        }
        Err(e) => {
            boot_log(&format!("tauri build error: {e}"));
            return;
        }
    };
    app.run(|_, e| {
            // closing the last window must not quit: the app lives in the tray (code is Some on app.exit)
            if let RunEvent::ExitRequested { api, code: None, .. } = e {
                api.prevent_exit();
            }
        });
}
