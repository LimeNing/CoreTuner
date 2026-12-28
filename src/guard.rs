//! Desired state = manual switch OR any listed process running.
//! While the guard is on, a background loop re-applies it if Windows (or an OEM tool) reverts it.
//! When scheduler_enabled is on, the same loop also reconciles topology-aware CPU Sets
//! AFTER unpark has been applied.
use crate::power::{self, Status};
use crate::{affinity, topology};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::*;

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub manual: bool,
    pub guard: bool,
    pub processes: Vec<String>,
    /// keep running in the tray when the window is closed (otherwise closing it quits)
    #[serde(default = "yes")]
    pub background: bool,
    /// UI language code or "auto" (follow the system)
    #[serde(default = "auto")]
    pub lang: String,
    /// "auto" | "dark" | "light"
    #[serde(default = "auto")]
    pub theme: String,
    /// Opt-in: topology-aware CPU Set scheduling (unpark stays the base feature)
    #[serde(default)]
    pub scheduler_enabled: bool,
    /// Opt-in: bind these background processes away from the game core set
    #[serde(default)]
    pub bg_processes: Vec<String>,
    /// Opt-in: avoid the lowest-index physical core (uniform topologies only)
    #[serde(default)]
    pub avoid_core0: bool,
    /// Opt-in manual override: CPU Set Ids the game should be bound to (empty = auto policy)
    #[serde(default)]
    pub custom_sets: Vec<u32>,
    /// Opt-in: bind the busiest game threads to these physical cores (-1 = auto)
    #[serde(default = "auto_key_cores")]
    pub key_cores: [i16; 3],
}

fn yes() -> bool {
    true
}

fn auto() -> String {
    "auto".into()
}

fn auto_key_cores() -> [i16; 3] {
    [-1, -1, -1]
}

impl Default for Config {
    fn default() -> Self {
        Config {
            manual: false,
            guard: true,
            processes: vec![],
            background: true,
            lang: auto(),
            theme: auto(),
            scheduler_enabled: false,
            bg_processes: vec![],
            avoid_core0: false,
            custom_sets: vec![],
            key_cores: [-1, -1, -1],
        }
    }
}

static CFG: Mutex<Option<Config>> = Mutex::new(None);
static TOPO: std::sync::OnceLock<topology::Topology> = std::sync::OnceLock::new();
static KEY_THREADS: Mutex<std::collections::BTreeMap<u32, Vec<u32>>> =
    Mutex::new(std::collections::BTreeMap::new());

fn path() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("unpark-cpu").join("config.json")
}

pub fn get() -> Config {
    let mut g = CFG.lock().unwrap();
    g.get_or_insert_with(|| {
        std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    })
    .clone()
}

pub fn set(mut c: Config) -> Result<Config, String> {
    c.processes = normalize(&c.processes);
    c.bg_processes = normalize(&c.bg_processes);
    c.custom_sets.sort_unstable();
    c.custom_sets.dedup();
    for k in &mut c.key_cores {
        if *k < 0 || *k > 512 {
            *k = -1;
        }
    }
    let p = path();
    std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::write(&p, serde_json::to_string_pretty(&c).unwrap()).map_err(|e| e.to_string())?;
    *CFG.lock().unwrap() = Some(c.clone());
    Ok(c)
}

fn normalize(list: &[String]) -> Vec<String> {
    let mut out: Vec<String> = list
        .iter()
        .map(|p| p.trim().to_lowercase())
        .filter(|p| !p.is_empty())
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

pub fn restore_scheduling() {
    affinity::restore_all();
    if let Ok(mut g) = KEY_THREADS.lock() {
        g.clear();
    }
}

pub fn topology_report() -> String {
    topology::report()
}

pub fn topology_detail() -> topology::TopologyDetail {
    topology::detail()
}

/// Apply the current configuration immediately (used by the UI's Save & apply button).
pub fn apply_now() {
    let c = get();
    let procs = running_processes();
    let on_battery = power::on_battery();
    let desired = c.manual || (!on_battery && any_running(&c.processes, &procs));
    if let Ok(unparked) = power::unparked_now() {
        if unparked != desired {
            if let Some(t) = needed(unparked, desired || power::has_backup(), desired) {
                let _ = power::set_unpark(t);
            }
        }
    }
    reconcile_scheduling(&c, &procs, on_battery);
}

/// Snapshot of the automatic scheduling policy for the UI comparison view.
#[derive(Serialize, Clone)]
pub struct PolicyState {
    pub scheduler_enabled: bool,
    pub guard: bool,
    pub on_battery: bool,
    pub game_running: bool,
    pub running_games: Vec<String>,
    pub active: bool,
    pub unparked: bool,
    pub game_sets: Vec<u32>,
    pub bg_sets: Vec<u32>,
    pub mode: String,
    pub has_game_policy: bool,
}

pub fn policy_state() -> PolicyState {
    let c = get();
    let procs = running_processes();
    let on_battery = power::on_battery();
    let topo = TOPO.get_or_init(topology::discover);
    let auto_plan = topology::plan(topo, !c.bg_processes.is_empty(), c.avoid_core0);
    let game_sets = if c.custom_sets.is_empty() {
        auto_plan.game_sets.clone()
    } else {
        let valid: Vec<u32> = c
            .custom_sets
            .iter()
            .copied()
            .filter(|id| topo.sets.iter().any(|s| s.id == *id))
            .collect();
        if valid.is_empty() { auto_plan.game_sets.clone() } else { Some(valid) }
    };
    let running_games: Vec<String> = c
        .processes
        .iter()
        .filter(|name| procs.iter().any(|(_, n)| n == *name))
        .cloned()
        .collect();
    let game_running = !running_games.is_empty();
    PolicyState {
        scheduler_enabled: c.scheduler_enabled,
        guard: c.guard,
        game_running,
        running_games,
        on_battery,
        active: c.guard && c.scheduler_enabled && game_running && !on_battery,
        unparked: power::unparked_now().unwrap_or(false),
        game_sets: game_sets.clone().unwrap_or_default(),
        bg_sets: auto_plan.bg_sets.unwrap_or_default(),
        mode: if c.custom_sets.is_empty() { "auto".into() } else { "custom".into() },
        has_game_policy: game_sets.is_some(),
    }
}

/// Manual switch from the UI or tray; remembered so the guard keeps enforcing it.
pub fn set_manual(on: bool) -> Result<Status, String> {
    let st = power::set_unpark(on)?;
    set(Config { manual: on, ..get() })?;
    Ok(st)
}

fn running_processes() -> Vec<(u32, String)> {
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return Vec::new();
        };
        let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut out = Vec::new();
        let mut ok = Process32FirstW(snap, &mut e).is_ok();
        while ok {
            let n = String::from_utf16_lossy(&e.szExeFile).trim_end_matches('\0').to_lowercase();
            out.push((e.th32ProcessID, n));
            ok = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
        out
    }
}

fn any_running(names: &[String], procs: &[(u32, String)]) -> bool {
    !names.is_empty() && procs.iter().any(|(_, n)| names.contains(n))
}

fn target_for(
    pid: u32,
    procs: &[(u32, String)],
    c: &Config,
    plan: &topology::Plan,
) -> Option<Vec<u32>> {
    let name = procs.iter().find(|(p, _)| *p == pid).map(|(_, n)| n.as_str())?;
    if c.processes.iter().any(|g| g == name) {
        return plan.game_sets.clone();
    }
    if c.bg_processes.iter().any(|b| b == name) {
        return plan.bg_sets.clone();
    }
    None
}

fn forget_key(pid: u32) {
    if let Ok(mut g) = KEY_THREADS.lock() {
        g.remove(&pid);
    }
}

/// Keep the same key threads for as long as they live; re-pick otherwise.
fn stable_key_threads(pid: u32, count: usize) -> Vec<u32> {
    if let Ok(mut g) = KEY_THREADS.lock() {
        if let Some(v) = g.get(&pid) {
            if v.len() == count && v.iter().all(|t| affinity::thread_exists(pid, *t)) {
                return v.clone();
            }
        }
        let v = affinity::pick_key_threads(pid, count);
        g.insert(pid, v.clone());
        v
    } else {
        Vec::new()
    }
}

fn reconcile_scheduling(c: &Config, procs: &[(u32, String)], on_battery: bool) {
    if !c.scheduler_enabled || !c.guard || on_battery {
        affinity::restore_all();
        if let Ok(mut g) = KEY_THREADS.lock() {
            g.clear();
        }
        return;
    }
    let topo = TOPO.get_or_init(topology::discover);
    let auto_plan = topology::plan(topo, !c.bg_processes.is_empty(), c.avoid_core0);
    let game_sets = if c.custom_sets.is_empty() {
        auto_plan.game_sets.clone()
    } else {
        let valid: Vec<u32> = c
            .custom_sets
            .iter()
            .copied()
            .filter(|id| topo.sets.iter().any(|s| s.id == *id))
            .collect();
        if valid.is_empty() { auto_plan.game_sets.clone() } else { Some(valid) }
    };
    let plan = topology::Plan { game_sets, ..auto_plan };
    let key_slots: Vec<i16> = c.key_cores.iter().copied().filter(|k| *k >= 0).collect();
    let live: Vec<u32> = procs.iter().map(|(pid, _)| *pid).collect();
    let is_game = |name: &str| c.processes.iter().any(|g| g == name);

    if !key_slots.is_empty() {
        // A changed slot count or a dead chosen thread requires a clean re-apply.
        for (pid, name) in procs {
            if !is_game(name) {
                continue;
            }
            let reset = match KEY_THREADS.lock() {
                Ok(g) => match g.get(pid) {
                    Some(v) => {
                        v.len() != key_slots.len() || !v.iter().all(|t| affinity::thread_exists(*pid, *t))
                    }
                    None => false,
                },
                Err(_) => false,
            };
            if reset {
                affinity::restore(*pid);
                forget_key(*pid);
            }
        }
    } else {
        // Key-thread binding was turned off: undo any leftovers once.
        let stale: Vec<u32> = match KEY_THREADS.lock() {
            Ok(g) => g.keys().copied().collect(),
            Err(_) => Vec::new(),
        };
        for pid in stale {
            affinity::restore(pid);
            forget_key(pid);
        }
    }

    for pid in &live {
        let name = procs.iter().find(|(p, _)| p == pid).map(|(_, n)| n.as_str()).unwrap_or("");
        let keep_for_keys = is_game(name) && !key_slots.is_empty() && plan.game_sets.is_none();
        if let Some(target) = target_for(*pid, procs, c, &plan) {
            affinity::apply(*pid, &target);
        } else if affinity::is_managed(*pid) && !keep_for_keys {
            affinity::restore(*pid);
            forget_key(*pid);
        }
    }

    // Thread-level key binding for running whitelisted game processes.
    if !key_slots.is_empty() {
        for (pid, name) in procs {
            if !is_game(name) {
                continue;
            }
            let tids = stable_key_threads(*pid, key_slots.len());
            let mut targets = Vec::new();
            for (i, core) in key_slots.iter().enumerate() {
                if let Some(tid) = tids.get(i) {
                    let sets: Vec<u32> = topo
                        .sets
                        .iter()
                        .filter(|s| s.core_index as i16 == *core)
                        .map(|s| s.id)
                        .collect();
                    if !sets.is_empty() {
                        targets.push((*tid, sets));
                    }
                }
            }
            affinity::apply_key_threads(*pid, &targets);
        }
    }
    // A dead process needs no restore (kernel already cleared its sets); drop bookkeeping.
    for pid in affinity::managed_pids() {
        if !live.contains(&pid) {
            affinity::forget(pid);
            forget_key(pid);
        }
    }
}

/// Pure decision: Some(target) when the state must change.
fn needed(unparked: bool, has_backup: bool, desired: bool) -> Option<bool> {
    // never "restore" without a backup: that would be touching a plan we never changed
    (unparked != desired && (desired || has_backup)).then_some(desired)
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let mut n = 0u32;
        loop {
            std::thread::sleep(Duration::from_secs(5));
            n += 1;
            // idle in the tray: hand the heap pages back to Windows once a minute
            if n % 12 == 0 && app.get_webview_window("main").is_none() {
                crate::cpu::trim();
            }
            let c = get();
            if !c.guard {
                affinity::restore_all();
                continue;
            }
            let Ok(unparked) = power::unparked_now() else { continue };
            let procs = running_processes();
            let on_battery = power::on_battery();
            let desired = c.manual || (!on_battery && any_running(&c.processes, &procs));
            if unparked != desired {
                if let Some(t) = needed(unparked, desired || power::has_backup(), desired) {
                    // unpark first: a parked core must be awake before threads are bound to it
                    if let Ok(s) = power::set_unpark(t) {
                        let _ = app.emit("status", s);
                    }
                }
            }
            reconcile_scheduling(&c, &procs, on_battery);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::needed;
    #[test]
    fn old_config_keeps_running_in_background() {
        let c: super::Config = serde_json::from_str(r#"{"manual":false,"guard":true,"processes":[]}"#).unwrap();
        assert!(c.background);
        assert!(!c.scheduler_enabled);
        assert!(c.bg_processes.is_empty());
        assert!(!c.avoid_core0);
        assert_eq!(c.key_cores, [-1, -1, -1]);
    }

    #[test]
    fn decisions() {
        assert_eq!(needed(false, false, true), Some(true)); // unpark
        assert_eq!(needed(true, true, false), Some(false)); // restore
        assert_eq!(needed(true, false, false), None); // no backup: leave alone
        assert_eq!(needed(true, true, true), None);
        assert_eq!(needed(false, true, false), None);
    }
}
