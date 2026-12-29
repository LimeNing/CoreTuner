//! Desired state = manual switch OR any listed process running.
//! While the guard is on, a background loop re-applies it if Windows (or an OEM tool) reverts it.
//! When scheduler_enabled is on, the same loop also reconciles topology-aware CPU Sets
//! AFTER unpark has been applied.
use crate::power::{self, Status};
use crate::{affinity, store, topology};
use serde::{Deserialize, Serialize};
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
    /// Full executable paths for whitelisted games, keyed by exe name (built-in launcher)
    #[serde(default)]
    pub game_paths: std::collections::BTreeMap<String, String>,
    /// Opt-in: record screen update frames per second for the dashboard chart
    #[serde(default)]
    pub record_fps: bool,
    /// Opt-in: record CPU utilization and scheduler state for the dashboard chart
    #[serde(default)]
    pub record_sched: bool,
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
            game_paths: Default::default(),
            record_fps: false,
            record_sched: false,
        }
    }
}

static CFG: Mutex<Option<Config>> = Mutex::new(None);
static KEY_THREADS: Mutex<std::collections::BTreeMap<u32, Vec<u32>>> =
    Mutex::new(std::collections::BTreeMap::new());

pub fn get() -> Config {
    let mut g = CFG.lock().unwrap();
    g.get_or_insert_with(|| {
        std::fs::read_to_string(store::data_path("config.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    })
    .clone()
}

pub fn set(mut c: Config) -> Result<Config, String> {
    c.processes = normalize(&c.processes);
    c.bg_processes = normalize(&c.bg_processes);
    // Keep saved launcher paths only for games still on the whitelist.
    let procs = c.processes.clone();
    let paths = std::mem::take(&mut c.game_paths);
    c.game_paths = paths
        .into_iter()
        .map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_string()))
        .filter(|(k, v)| !k.is_empty() && !v.is_empty() && procs.iter().any(|p| p == k))
        .collect();
    c.custom_sets.sort_unstable();
    c.custom_sets.dedup();
    for k in &mut c.key_cores {
        if *k < 0 || *k > 512 {
            *k = -1;
        }
    }
    store::write_json(&store::data_path("config.json"), &c)?;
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
    clear_key_threads();
}

pub fn topology_report() -> String {
    topology::report()
}

pub fn topology_detail() -> topology::TopologyDetail {
    let c = get();
    topology::detail(!c.bg_processes.is_empty(), c.avoid_core0)
}

/// Resolve the effective game binding plan: explicit custom CPU sets (filtered
/// to real sets) override the topology-derived auto plan.
fn active_plan(c: &Config, topo: &topology::Topology) -> topology::Plan {
    let auto = topology::plan(topo, !c.bg_processes.is_empty(), c.avoid_core0);
    if c.custom_sets.is_empty() {
        return auto;
    }
    let valid: Vec<u32> = c
        .custom_sets
        .iter()
        .copied()
        .filter(|id| topo.sets.iter().any(|s| s.id == *id))
        .collect();
    if valid.is_empty() {
        auto
    } else {
        topology::Plan { game_sets: Some(valid), ..auto }
    }
}

/// A process scan is only needed when some configured rule can match a process.
fn needs_process_scan(c: &Config) -> bool {
    !c.processes.is_empty() || (c.scheduler_enabled && !c.bg_processes.is_empty())
}

/// Apply the current configuration immediately (used by the UI's Save & apply button).
pub fn apply_now() {
    let c = get();
    let procs = if needs_process_scan(&c) { running_processes() } else { Vec::new() };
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
    let procs = if c.processes.is_empty() { Vec::new() } else { running_processes() };
    let on_battery = power::on_battery();
    let plan = active_plan(&c, topology::cached());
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
        game_sets: plan.game_sets.clone().unwrap_or_default(),
        bg_sets: plan.bg_sets.unwrap_or_default(),
        mode: if c.custom_sets.is_empty() { "auto".into() } else { "custom".into() },
        has_game_policy: plan.game_sets.is_some(),
    }
}

/// Manual switch from the UI or tray; remembered so the guard keeps enforcing it.
pub fn set_manual(on: bool) -> Result<Status, String> {
    let st = power::set_unpark(on)?;
    set(Config { manual: on, ..get() })?;
    Ok(st)
}

/// Validate and resolve the executable for a whitelisted game.
fn resolve_game_path(c: &Config, exe: &str, path: Option<&str>) -> Result<std::path::PathBuf, String> {
    let exe = exe.trim().to_lowercase();
    if !c.processes.iter().any(|p| p == &exe) {
        return Err("This game is not in the game whitelist".into());
    }
    let chosen = path
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .or_else(|| c.game_paths.get(&exe).cloned())
        .ok_or_else(|| "No path is known for this game. Scan games or choose its exe file first.".to_string())?;
    let exe_path = std::path::PathBuf::from(&chosen);
    let fname = exe_path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    if fname != exe || !fname.ends_with(".exe") {
        return Err("The saved path does not match this game".into());
    }
    if !exe_path.is_file() {
        return Err("The game executable was not found at the saved path".into());
    }
    Ok(exe_path)
}

/// Launch a whitelisted game from its saved/scanned path, detached from CoreTuner.
/// The path must point at an existing .exe whose file name matches the whitelisted name.
pub fn launch_game(exe: &str, path: Option<&str>) -> Result<(), String> {
    let c = get();
    let exe_path = resolve_game_path(&c, exe, path)?;
    let mut cmd = std::process::Command::new(&exe_path);
    if let Some(dir) = exe_path.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn().map(|_| ()).map_err(|e| format!("Could not start the game: {e}"))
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

fn target_for(name: &str, c: &Config, plan: &topology::Plan) -> Option<Vec<u32>> {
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

fn clear_key_threads() {
    if let Ok(mut g) = KEY_THREADS.lock() {
        g.clear();
    }
}

/// Keep the same key threads for as long as they live; re-pick otherwise.
fn stable_key_threads(pid: u32, count: usize) -> Vec<u32> {
    if let Ok(mut g) = KEY_THREADS.lock() {
        if let Some(v) = g.get(&pid) {
            if v.len() == count {
                let live = affinity::thread_ids(pid);
                if v.iter().all(|t| live.contains(t)) {
                    return v.clone();
                }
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
    if !c.scheduler_enabled || !c.guard || on_battery || (c.processes.is_empty() && c.bg_processes.is_empty()) {
        affinity::restore_all();
        clear_key_threads();
        return;
    }
    let topo = topology::cached();
    let plan = active_plan(c, topo);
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
                        v.len() != key_slots.len() || {
                            let live_tids = affinity::thread_ids(*pid);
                            !v.iter().all(|t| live_tids.contains(t))
                        }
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

    // Resolve per-thread key bindings once per reconcile pass. Applying the
    // process-wide target must skip these threads, otherwise every 5 s tick
    // would briefly flip them to the process target and back again.
    let mut key_targets: std::collections::BTreeMap<u32, Vec<(u32, Vec<u32>)>> =
        std::collections::BTreeMap::new();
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
            if !targets.is_empty() {
                key_targets.insert(*pid, targets);
            }
        }
    }

    for (pid, name) in procs {
        let keep_for_keys = is_game(name) && !key_slots.is_empty() && plan.game_sets.is_none();
        if let Some(target) = target_for(name, c, &plan) {
            let skip: Vec<u32> = key_targets
                .get(pid)
                .map(|t| t.iter().map(|(tid, _)| *tid).collect())
                .unwrap_or_default();
            affinity::apply_excluding(*pid, &target, &skip);
        } else if affinity::is_managed(*pid) && !keep_for_keys {
            affinity::restore(*pid);
            forget_key(*pid);
        }
    }

    // Thread-level key binding for running whitelisted game processes.
    for (pid, targets) in &key_targets {
        affinity::apply_key_threads(*pid, targets);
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
                clear_key_threads();
                continue;
            }
            let Ok(unparked) = power::unparked_now() else { continue };
            let procs = if needs_process_scan(&c) { running_processes() } else { Vec::new() };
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
    use super::{active_plan, needed, Config};
    use crate::topology::{CpuSet, L3Group, Topology, TopologyKind};

    fn uniform_topo() -> Topology {
        let sets = (0..4u32)
            .map(|i| CpuSet {
                id: i,
                group: 0,
                logical: i as u8,
                core_index: i as u8,
                l3_index: 0,
                efficiency_class: 0,
                parked: false,
            })
            .collect::<Vec<_>>();
        Topology {
            groups: 1,
            logical_count: sets.len(),
            sets,
            l3_groups: vec![L3Group { size_mib: 32, sets: vec![0, 1, 2, 3] }],
            efficiency_classes: vec![0],
            kind: TopologyKind::Uniform,
        }
    }

    #[test]
    fn old_config_keeps_running_in_background() {
        let c: super::Config = serde_json::from_str(r#"{"manual":false,"guard":true,"processes":[]}"#).unwrap();
        assert!(c.background);
        assert!(!c.scheduler_enabled);
        assert!(c.bg_processes.is_empty());
        assert!(!c.avoid_core0);
        assert_eq!(c.key_cores, [-1, -1, -1]);
        assert!(c.game_paths.is_empty());
        assert!(!c.record_fps);
        assert!(!c.record_sched);
    }

    #[test]
    fn launch_path_resolution_validates_whitelist_and_name() {
        use super::{resolve_game_path, Config};
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("launch-test-{}", std::process::id()));
        let exe = dir.join("dummy.exe");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&exe, b"not a real exe").unwrap();
        let mut c = Config::default();
        assert!(resolve_game_path(&c, "dummy.exe", Some(&exe.to_string_lossy())).is_err());
        c.processes = vec!["dummy.exe".into()];
        assert!(resolve_game_path(&c, "dummy.exe", None).unwrap_err().contains("No path is known"));
        assert!(resolve_game_path(&c, "dummy.exe", Some("C:\\nowhere\\other.exe")).is_err());
        assert_eq!(resolve_game_path(&c, "dummy.exe", Some(&exe.to_string_lossy())).unwrap(), exe);
        c.game_paths.insert("dummy.exe".into(), exe.to_string_lossy().to_string());
        assert!(resolve_game_path(&c, "dummy.exe", None).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn decisions() {
        assert_eq!(needed(false, false, true), Some(true)); // unpark
        assert_eq!(needed(true, true, false), Some(false)); // restore
        assert_eq!(needed(true, false, false), None); // no backup: leave alone
        assert_eq!(needed(true, true, true), None);
        assert_eq!(needed(false, true, false), None);
    }

    #[test]
    fn custom_sets_override_auto_only_when_they_exist() {
        let topo = uniform_topo();
        let mut c = Config::default();
        assert_eq!(active_plan(&c, &topo).game_sets, None);
        c.custom_sets = vec![1, 99];
        assert_eq!(active_plan(&c, &topo).game_sets, Some(vec![1]));
        c.custom_sets = vec![99];
        assert_eq!(active_plan(&c, &topo).game_sets, None);
        c.custom_sets.clear();
        c.avoid_core0 = true;
        assert_eq!(active_plan(&c, &topo).game_sets, Some(vec![1, 2, 3]));
    }
}
