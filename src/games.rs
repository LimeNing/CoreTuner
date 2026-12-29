//! Automatic installed-game scan (Steam / Epic / common library folders)
//! and a native "pick exe" file dialog. Read-only scanning; no system changes.
use serde::Serialize;
use std::collections::HashSet;
use std::ffi::c_void;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use windows::core::{w, Interface, BOOL, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HWND, LPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

#[derive(Clone, Debug, Serialize)]
pub struct GameCandidate {
    pub name: String,
    pub exe: String,
    pub path: String,
    pub source: String,
    pub size: u64,
}

/// Scan installed games from Steam libraries, Epic manifests and a few common folders.
pub fn scan() -> Vec<GameCandidate> {
    // The three sources read independent directories. Run them side by side so a slow
    // library cannot stall the others; each keeps its own dedupe set and results are
    // merged in source-priority order afterwards.
    let (steam, epic, common) = std::thread::scope(|s| {
        let steam = s.spawn(|| {
            let mut out = Vec::new();
            let mut seen = HashSet::new();
            scan_steam(&mut out, &mut seen);
            out
        });
        let epic = s.spawn(|| {
            let mut out = Vec::new();
            let mut seen = HashSet::new();
            scan_epic(&mut out, &mut seen);
            out
        });
        let common = s.spawn(|| {
            let mut out = Vec::new();
            let mut seen = HashSet::new();
            scan_common_roots(&mut out, &mut seen);
            out
        });
        (
            steam.join().unwrap_or_default(),
            epic.join().unwrap_or_default(),
            common.join().unwrap_or_default(),
        )
    });
    merge_candidates([steam, epic, common])
}

/// Merge scan lists in priority order, deduplicate by exe, sort by name and cap the result.
fn merge_candidates(lists: impl IntoIterator<Item = Vec<GameCandidate>>) -> Vec<GameCandidate> {
    let mut out: Vec<GameCandidate> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for list in lists {
        for g in list {
            if seen.insert(g.exe.clone()) {
                out.push(g);
            }
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out.truncate(200);
    out
}

fn push_game(out: &mut Vec<GameCandidate>, seen: &mut HashSet<String>, name: String, exe: String, path: PathBuf, source: &str, size: u64) {
    let key = exe.to_lowercase();
    if key.is_empty() || !seen.insert(key.clone()) {
        return;
    }
    out.push(GameCandidate {
        name: if name.trim().is_empty() { exe.clone() } else { name.trim().to_string() },
        exe: key,
        path: path.to_string_lossy().to_string(),
        source: source.to_string(),
        size,
    });
}

fn reg_str(key: HKEY, sub: windows::core::PCWSTR, val: windows::core::PCWSTR) -> Option<String> {
    unsafe {
        let mut size = 0u32;
        let r = RegGetValueW(key, sub, val, RRF_RT_REG_SZ, None, None, Some(&mut size as *mut u32));
        if r != ERROR_SUCCESS || size == 0 {
            return None;
        }
        let mut buf = vec![0u16; (size as usize) / 2 + 2];
        let r = RegGetValueW(key, sub, val, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut c_void), Some(&mut size as *mut u32));
        if r != ERROR_SUCCESS {
            return None;
        }
        let s = String::from_utf16_lossy(&buf);
        let s = s.trim_end_matches('\0').to_string();
        if s.is_empty() { None } else { Some(s) }
    }
}

/// All tokens inside double quotes on one line (VDF-style).
fn quoted_tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let cs: Vec<char> = line.chars().collect();
    let mut i = 0usize;
    while i < cs.len() {
        if cs[i] == '"' {
            let mut val = String::new();
            i += 1;
            while i < cs.len() && cs[i] != '"' {
                if cs[i] == '\\' && i + 1 < cs.len() {
                    i += 1;
                    val.push(cs[i]);
                } else {
                    val.push(cs[i]);
                }
                i += 1;
            }
            out.push(val);
        }
        i += 1;
    }
    out
}

fn steam_library_paths(root: &Path) -> Vec<PathBuf> {
    let mut libs = vec![root.to_path_buf()];
    let vdf = root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(text) = std::fs::read_to_string(vdf) {
        for line in text.lines() {
            let t = quoted_tokens(line);
            if t.len() < 2 {
                continue;
            }
            let is_path_key = t[0] == "path";
            let is_numeric_key = !t[0].is_empty() && t[0].chars().all(|c| c.is_ascii_digit());
            if (is_path_key || is_numeric_key) && (t[1].contains(':') || t[1].starts_with('/')) {
                let p = PathBuf::from(&t[1]);
                // Network libraries are skipped: an offline share would stall the scan.
                if p.to_string_lossy().starts_with(r"\\") {
                    continue;
                }
                if !libs.iter().any(|x| x == &p) {
                    libs.push(p);
                }
            }
        }
    }
    libs
}

fn scan_steam(out: &mut Vec<GameCandidate>, seen: &mut HashSet<String>) {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(sp) = reg_str(HKEY_CURRENT_USER, w!("Software\\Valve\\Steam"), w!("SteamPath")) {
        roots.push(PathBuf::from(sp.replace('/', "\\")));
    }
    for env in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(pf) = std::env::var(env) {
            if !pf.is_empty() {
                roots.push(PathBuf::from(pf).join("Steam"));
            }
        }
    }
    roots.sort();
    roots.dedup();
    for root in roots {
        if !root.join("steamapps").is_dir() {
            continue;
        }
        for lib in steam_library_paths(&root) {
            let steamapps = lib.join("steamapps");
            if !steamapps.is_dir() {
                continue;
            }
            let mut covered: HashSet<String> = HashSet::new();
            if let Ok(rd) = std::fs::read_dir(&steamapps) {
                for e in rd.flatten() {
                    let fname = e.file_name().to_string_lossy().to_string();
                    let lname = fname.to_lowercase();
                    if !(lname.starts_with("appmanifest_") && lname.ends_with(".acf")) {
                        continue;
                    }
                    let Ok(text) = std::fs::read_to_string(e.path()) else { continue };
                    let mut gname = String::new();
                    let mut installdir = String::new();
                    for line in text.lines() {
                        let t = quoted_tokens(line);
                        if t.len() >= 2 {
                            match t[0].as_str() {
                                "name" => gname = t[1].clone(),
                                "installdir" => installdir = t[1].clone(),
                                _ => {}
                            }
                        }
                    }
                    if installdir.is_empty() {
                        continue;
                    }
                    let dir = steamapps.join("common").join(&installdir);
                    if !dir.is_dir() {
                        continue;
                    }
                    covered.insert(installdir.to_lowercase());
                    if let Some((exe, path, size)) = find_best_exe(&dir) {
                        push_game(out, seen, gname, exe, path, "steam", size);
                    }
                }
            }
            // Unknown games in common/ that had no manifest.
            let common = steamapps.join("common");
            if let Ok(rd) = std::fs::read_dir(&common) {
                for e in rd.flatten() {
                    if !e.path().is_dir() {
                        continue;
                    }
                    let dname = e.file_name().to_string_lossy().to_string();
                    if covered.contains(&dname.to_lowercase()) {
                        continue;
                    }
                    if let Some((exe, path, size)) = find_best_exe(&e.path()) {
                        push_game(out, seen, dname, exe, path, "steam", size);
                    }
                }
            }
        }
    }
}

fn scan_epic(out: &mut Vec<GameCandidate>, seen: &mut HashSet<String>) {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(pd) = std::env::var("PROGRAMDATA") {
        dirs.push(PathBuf::from(pd).join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests"));
    }
    for dir in dirs {
        if !dir.is_dir() {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let fname = e.file_name().to_string_lossy().to_lowercase();
            if !fname.ends_with(".item") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(e.path()) else { continue };
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
            let gname = v.get("DisplayName").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let install = v.get("InstallLocation").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let launch = v.get("LaunchExecutable").and_then(|x| x.as_str()).unwrap_or("").to_string();
            if install.is_empty() {
                continue;
            }
            if install.starts_with(r"\\") {
                continue;
            }
            let dir_path = PathBuf::from(&install);
            if !dir_path.is_dir() {
                continue;
            }
            let mut chosen: Option<(String, PathBuf, u64)> = None;
            if !launch.is_empty() {
                let lp = PathBuf::from(&launch);
                let full = if lp.is_absolute() { lp } else { dir_path.join(&lp) };
                if full.is_file() {
                    if let Some(exe) = full.file_name().map(|s| s.to_string_lossy().to_string()) {
                        if exe.to_lowercase().ends_with(".exe") {
                            let size = std::fs::metadata(&full).map(|m| m.len()).unwrap_or(0);
                            chosen = Some((exe, full, size));
                        }
                    }
                }
            }
            if chosen.is_none() {
                chosen = find_best_exe(&dir_path);
            }
            if let Some((exe, path, size)) = chosen {
                push_game(out, seen, gname, exe, path, "epic", size);
            }
        }
    }
}

fn scan_common_roots(out: &mut Vec<GameCandidate>, seen: &mut HashSet<String>) {
    let mut roots: Vec<PathBuf> = Vec::new();
    for env in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(pf) = std::env::var(env) {
            if pf.is_empty() {
                continue;
            }
            let p = PathBuf::from(&pf);
            roots.push(p.join("Steam").join("steamapps").join("common"));
            roots.push(p.join("Epic Games"));
        }
    }
    for letter in ['C', 'D', 'E', 'F'] {
        roots.push(PathBuf::from(format!("{letter}:\\Games")));
        roots.push(PathBuf::from(format!("{letter}:\\XboxGames")));
        roots.push(PathBuf::from(format!("{letter}:\\SteamLibrary\\steamapps\\common")));
    }
    for root in roots {
        if !root.is_dir() {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&root) else { continue };
        for e in rd.flatten() {
            if !e.path().is_dir() {
                continue;
            }
            let dname = e.file_name().to_string_lossy().to_string();
            let l = dname.to_lowercase();
            if l == "launcher" || l == "epic games launcher" || l.starts_with('.') {
                continue;
            }
            if let Some((exe, path, size)) = find_best_exe(&e.path()) {
                push_game(out, seen, dname, exe, path, "folder", size);
            }
        }
    }
}

fn skip_dir(n: &str) -> bool {
    const KEYS: [&str; 14] = [
        "redist", "redistributable", "_commonredist", "support", "easyanticheat", "battleye",
        "vcredist", "directx", "dotnet", "installer", "uninstall", "crashreport", "engine", "thirdparty",
    ];
    KEYS.iter().any(|k| n.contains(k))
}

fn skip_exe(n: &str) -> bool {
    const KEYS: [&str; 30] = [
        "unins", "crashhandler", "crashreport", "crashreporter", "vcredist", "redist", "dxsetup", "setup",
        "installer", "eac_", "easyanticheat", "battleye", "minidump", "stackwalk", "modmanager",
        "modding", "tweaks", "vconsole", "obs64", "obs32", "obs-", "unitycrashhandler", "cef", "helper",
        "diagnostic", "offsets", "desktop-win", "win10-win11", "whql", "geforce",
    ];
    KEYS.iter().any(|k| n.contains(k))
}

/// Walk a game directory (bounded depth) and pick its largest plausible executable.
fn find_best_exe(dir: &Path) -> Option<(String, PathBuf, u64)> {
    let mut best: Option<(PathBuf, u64)> = None;
    walk_exe(dir, 0, &mut best);
    best.and_then(|(p, sz)| {
        let name = p.file_name()?.to_string_lossy().to_string();
        Some((name, p, sz))
    })
}

fn walk_exe(dir: &Path, depth: u32, best: &mut Option<(PathBuf, u64)>) {
    if depth > 4 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let lname = e.file_name().to_string_lossy().to_lowercase();
        let Ok(ft) = e.file_type() else { continue };
        // Never follow symlinks/junctions (cycles or escapes) or hidden folders.
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            if lname.starts_with('.') || skip_dir(&lname) {
                continue;
            }
            walk_exe(&e.path(), depth + 1, best);
        } else if ft.is_file() && lname.ends_with(".exe") {
            if skip_exe(&lname) {
                continue;
            }
            let size = e.metadata().map(|m| m.len()).unwrap_or(0);
            if size < 20_000 {
                continue;
            }
            if best.as_ref().map(|(_, s)| size > *s).unwrap_or(true) {
                *best = Some((e.path(), size));
            }
        }
    }
}

// ---- Native "pick exe" dialog (comdlg32, no extra crate) ----

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: *mut c_void,
    h_instance: *mut c_void,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: *const c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

const OFN_EXPLORER: u32 = 0x00080000;
const OFN_FILEMUSTEXIST: u32 = 0x00001000;
const OFN_PATHMUSTEXIST: u32 = 0x00000800;
const OFN_NOCHANGEDIR: u32 = 0x00000008;

/// Show the native Windows open dialog filtered to executables; None on cancel.
pub fn pick_exe() -> Option<String> {
    let filter_src = "Executable Files (*.exe)\0*.exe\0All Files (*.*)\0*.*\0\0";
    let filter: Vec<u16> = filter_src.encode_utf16().collect();
    let title: Vec<u16> = "Select game executable\0".encode_utf16().collect();
    let mut file_buf = vec![0u16; 32768];
    let mut ofn = OpenFileNameW {
        l_struct_size: size_of::<OpenFileNameW>() as u32,
        hwnd_owner: std::ptr::null_mut(),
        h_instance: std::ptr::null_mut(),
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title.as_ptr(),
        flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        l_cust_data: 0,
        lpfn_hook: std::ptr::null(),
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };
    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        return None;
    }
    let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    let path = String::from_utf16_lossy(&file_buf[..len]);
    if path.is_empty() { None } else { Some(path) }
}

/// CLI helper: `--scan` prints what the in-app scan would find.
pub fn cli_report() -> String {
    let list = scan();
    if list.is_empty() {
        return "no games found".to_string();
    }
    let mut s = String::new();
    for g in &list {
        s.push_str(&format!("[{}] {} | {} | {}\n", g.source, g.name, g.exe, g.path));
    }
    s
}

const BG_SYSTEM: [&str; 45] = [
    "system", "registry", "memcompression", "smss.exe", "csrss.exe", "wininit.exe", "services.exe",
    "lsass.exe", "winlogon.exe", "svchost.exe", "dwm.exe", "conhost.exe", "fontdrvhost.exe",
    "spoolsv.exe", "taskhostw.exe", "runtimebroker.exe", "searchhost.exe", "startmenuexperiencehost.exe",
    "shellexperiencehost.exe", "applicationframehost.exe", "textinputhost.exe", "ctfmon.exe",
    "explorer.exe", "msedgewebview2.exe", "dllhost.exe", "sihost.exe", "smartscreen.exe",
    "securityhealthsystray.exe", "securityhealthservice.exe", "taskmgr.exe", "coretuner.exe", "coreflow.exe",
    "wmiprvse.exe", "wudfhost.exe", "searchindexer.exe", "searchui.exe", "searchapp.exe",
    "lockapp.exe", "backgroundtaskhost.exe", "systemsettings.exe", "compattelrunner.exe",
    "useroauthprompt.exe", "sppsvc.exe", "mssense.exe", "msmpeng.exe",
];

fn is_system_proc(n: &str) -> bool {
    BG_SYSTEM.contains(&n) || n.contains("defender") || n.contains("nissrv") || n.contains("wscsvc")
}

unsafe extern "system" fn collect_window_exe(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let set = &mut *(lparam.0 as *mut HashSet<String>);
    // Only top-level windows that are visible and carry a title count as user applications.
    if IsWindowVisible(hwnd).as_bool() && GetWindowTextLengthW(hwnd) > 0 {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid as *mut u32));
        if pid != 0 {
            if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                let mut buf = [0u16; 520];
                let mut len = buf.len() as u32;
                if QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok() {
                    let path = String::from_utf16_lossy(&buf[..len as usize]);
                    if let Some(exe) = path.rsplit('\\').next() {
                        let e = exe.to_lowercase();
                        if e.ends_with(".exe") && !is_system_proc(&e) {
                            set.insert(e);
                        }
                    }
                }
                let _ = CloseHandle(h);
            }
        }
    }
    BOOL(1)
}

/// Scan currently running user applications (visible top-level windows) as background-winner candidates.
pub fn scan_background() -> Vec<GameCandidate> {
    let mut exes: HashSet<String> = HashSet::new();
    unsafe {
        let _ = EnumWindows(Some(collect_window_exe), LPARAM(&mut exes as *mut HashSet<String> as isize));
    }
    let mut out: Vec<GameCandidate> = exes
        .into_iter()
        .map(|name| GameCandidate { name: name.clone(), exe: name, path: String::new(), source: "running".into(), size: 0 })
        .collect();
    out.sort_by(|a, b| a.exe.cmp(&b.exe));
    out.truncate(80);
    out
}

/// CLI helper: `--scan-bg` prints the running user processes the scan would offer.
pub fn cli_bg_report() -> String {
    let list = scan_background();
    if list.is_empty() { return "no background processes found".to_string(); }
    let mut s = String::new();
    for g in &list {
        s.push_str(&format!("[running] {}\n", g.exe));
    }
    s
}

// ---- Local application index (fuzzy / pinyin search) ----

#[derive(Clone, Debug, Serialize)]
pub struct LocalApp {
    pub name: String,
    pub exe: String,
    pub path: String,
    pub source: String,
    /// Lowercase, separator-free full pinyin of the display name.
    pub pinyin: String,
    /// First letters of each pinyin syllable.
    pub initials: String,
}

struct ComGuard(bool);

impl ComGuard {
    fn new() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self(hr.0 >= 0)
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize(); }
        }
    }
}

fn pinyin_of(name: &str) -> (String, String) {
    use pinyin::ToPinyin;
    let mut full = String::new();
    let mut initials = String::new();
    for (ch, py) in name.chars().zip(name.to_pinyin()) {
        if let Some(py) = py {
            full.push_str(py.plain());
            initials.push_str(py.first_letter());
        } else if ch.is_ascii_alphanumeric() {
            let c = ch.to_ascii_lowercase();
            full.push(c);
            initials.push(c);
        }
    }
    (full, initials)
}

fn resolve_lnk(path: &Path) -> Option<PathBuf> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        file.Load(PCWSTR(wide.as_ptr()), STGM_READ).ok()?;
        let mut buf = [0u16; 1024];
        link.GetPath(&mut buf, std::ptr::null_mut(), 0).ok()?;
        let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        if len == 0 {
            return None;
        }
        let s = String::from_utf16_lossy(&buf[..len]);
        if s.trim().is_empty() { None } else { Some(PathBuf::from(s)) }
    }
}

fn push_local(out: &mut Vec<LocalApp>, seen: &mut HashSet<String>, name: String, path: PathBuf, source: &str) {
    let Some(file_name) = path.file_name() else { return };
    let exe = file_name.to_string_lossy().to_lowercase();
    if !exe.ends_with(".exe") || skip_exe(&exe) || BG_SYSTEM.contains(&exe.as_str()) {
        return;
    }
    if !path.is_file() || !seen.insert(exe.clone()) {
        return;
    }
    let name = if name.trim().is_empty() { exe.clone() } else { name.trim().to_string() };
    let (pinyin, initials) = pinyin_of(&name);
    out.push(LocalApp {
        name,
        exe,
        path: path.to_string_lossy().to_string(),
        source: source.to_string(),
        pinyin,
        initials,
    });
}

fn walk_local_files(dir: &Path, depth: u32, links: &mut Vec<PathBuf>, loose: &mut Vec<PathBuf>) {
    if depth > 4 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if ft.is_dir() {
            if name.starts_with('.') || skip_dir(&name.to_lowercase()) {
                continue;
            }
            walk_local_files(&e.path(), depth + 1, links, loose);
        } else if ft.is_file() {
            let lower = name.to_lowercase();
            if lower.ends_with(".lnk") {
                links.push(e.path());
            } else if lower.ends_with(".exe") && depth <= 2 {
                loose.push(e.path());
            }
        }
    }
}

/// Scan local programs (Start Menu / Desktop shortcuts, loose desktop exes and
/// per-user Programs). Read-only; returned to the UI for fuzzy search.
pub fn scan_local_apps() -> Vec<LocalApp> {
    let _com = ComGuard::new();
    let mut out: Vec<LocalApp> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(p).join("Microsoft").join("Windows").join("Start Menu").join("Programs"));
    }
    if let Ok(p) = std::env::var("ProgramData") {
        roots.push(PathBuf::from(p).join("Microsoft").join("Windows").join("Start Menu").join("Programs"));
    }
    if let Ok(p) = std::env::var("USERPROFILE") {
        roots.push(PathBuf::from(&p).join("Desktop"));
    }
    if let Ok(p) = std::env::var("PUBLIC") {
        roots.push(PathBuf::from(&p).join("Desktop"));
    }
    let mut links = Vec::new();
    let mut loose = Vec::new();
    for root in &roots {
        if root.is_dir() {
            walk_local_files(root, 0, &mut links, &mut loose);
        }
    }
    for lnk in links {
        let Some(target) = resolve_lnk(&lnk) else { continue };
        let name = lnk.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        push_local(&mut out, &mut seen, name, target, "local");
    }
    for exe in loose {
        let name = exe.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        push_local(&mut out, &mut seen, name, exe, "local");
    }
    if let Ok(p) = std::env::var("LOCALAPPDATA") {
        let programs = PathBuf::from(p).join("Programs");
        if let Ok(rd) = std::fs::read_dir(&programs) {
            for e in rd.flatten() {
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    let name = e.file_name().to_string_lossy().to_string();
                    if let Some((_, path, _)) = find_best_exe(&e.path()) {
                        push_local(&mut out, &mut seen, name, path, "local");
                    }
                }
            }
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out.truncate(600);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinyin_index_handles_chinese_names() {
        let (full, initials) = pinyin_of("完美世界竞技平台");
        assert!(full.starts_with("wanmeishijie"), "full={full}");
        assert!(initials.starts_with("wmsj"), "initials={initials}");
        assert!(pinyin_of("DeepSeek Harness").0.contains("deepseek"));
    }

    fn cand(name: &str, exe: &str, source: &str) -> GameCandidate {
        GameCandidate {
            name: name.to_string(),
            exe: exe.to_string(),
            path: format!("C:\\Games\\{name}"),
            source: source.to_string(),
            size: 1,
        }
    }

    #[test]
    fn merge_keeps_source_priority_dedupes_and_sorts() {
        let steam = vec![cand("Zeta", "zeta.exe", "steam")];
        let epic = vec![
            cand("Alpha", "alpha.exe", "epic"),
            cand("Zeta (Epic)", "zeta.exe", "epic"),
        ];
        let folder = vec![cand("Beta", "beta.exe", "folder")];
        let merged = merge_candidates([steam, epic, folder]);
        let names: Vec<&str> = merged.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, vec!["Alpha", "Beta", "Zeta"]);
        assert_eq!(merged.iter().find(|g| g.exe == "zeta.exe").unwrap().source, "steam");
    }

    #[test]
    fn merge_caps_at_two_hundred() {
        let many: Vec<GameCandidate> = (0..250)
            .map(|i| cand(&format!("Game {i:03}"), &format!("game{i}.exe"), "folder"))
            .collect();
        assert_eq!(merge_candidates([many]).len(), 200);
    }
}
