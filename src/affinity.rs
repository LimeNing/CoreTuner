//! Per-thread CPU Set application with original-state save and rollback.
//! Uses CPU Sets (not 64-bit affinity masks), so it works across Processor Groups.
//! Only operates on explicitly whitelisted user processes; failures are ignored.

use std::collections::{BTreeMap, HashMap};
use std::ffi::c_void;
use std::sync::Mutex;

const TH32CS_SNAPTHREAD: u32 = 0x0000_0004;

#[repr(C)]
#[derive(Default)]
struct ThreadEntry32 {
    dw_size: u32,
    cnt_usage: u32,
    th32_thread_id: u32,
    th32_owner_process_id: u32,
    tp_base_pri: i32,
    tp_delta_pri: i32,
    dw_flags: u32,
}

#[repr(C)]
#[derive(Default)]
struct FileTime {
    lo: u32,
    hi: u32,
}

impl FileTime {
    fn ticks(&self) -> u64 {
        ((self.hi as u64) << 32) | self.lo as u64
    }
}

const PROCESS_SET_INFORMATION: u32 = 0x0200;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const THREAD_SET_LIMITED_INFORMATION: u32 = 0x0800;
const THREAD_QUERY_LIMITED_INFORMATION: u32 = 0x0400;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(desired_access: u32, inherit_handle: i32, process_id: u32) -> *mut c_void;
    fn OpenThread(desired_access: u32, inherit_handle: i32, thread_id: u32) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn GetThreadTimes(
        thread: *mut c_void,
        creation: *mut FileTime,
        exit: *mut FileTime,
        kernel: *mut FileTime,
        user: *mut FileTime,
    ) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, process_id: u32) -> *mut c_void;
    fn Thread32First(snapshot: *mut c_void, entry: *mut ThreadEntry32) -> i32;
    fn Thread32Next(snapshot: *mut c_void, entry: *mut ThreadEntry32) -> i32;
    fn SetProcessDefaultCpuSets(
        process: *mut c_void,
        cpu_set_ids: *const u32,
        cpu_set_ids_length: u32,
    ) -> i32;
    fn GetProcessDefaultCpuSets(
        process: *mut c_void,
        cpu_set_ids: *mut u32,
        cpu_set_ids_length: u32,
        returned_length: *mut u32,
    ) -> i32;
    fn SetThreadSelectedCpuSets(
        thread: *mut c_void,
        cpu_set_ids: *const u32,
        cpu_set_ids_length: u32,
    ) -> i32;
    fn GetThreadSelectedCpuSets(
        thread: *mut c_void,
        cpu_set_ids: *mut u32,
        cpu_set_ids_length: u32,
        returned_length: *mut u32,
    ) -> i32;
    fn GetLastError() -> u32;
}

#[derive(Clone)]
struct Saved {
    default_sets: Option<Vec<u32>>,
    threads: HashMap<u32, Option<Vec<u32>>>,
}

static SAVED: Mutex<BTreeMap<u32, Saved>> = Mutex::new(BTreeMap::new());

fn saved_map() -> std::sync::MutexGuard<'static, BTreeMap<u32, Saved>> {
    SAVED.lock().unwrap()
}

unsafe fn get_sets(
    get_fn: unsafe extern "system" fn(*mut c_void, *mut u32, u32, *mut u32) -> i32,
    handle: *mut c_void,
) -> Option<Vec<u32>> {
    let mut len = 0u32;
    let _ = get_fn(handle, std::ptr::null_mut(), 0, &mut len);
    if len == 0 {
        return None;
    }
    let mut buf = vec![0u32; len as usize];
    let ok = get_fn(handle, buf.as_mut_ptr(), len, &mut len);
    if ok == 0 && GetLastError() != ERROR_INSUFFICIENT_BUFFER {
        return None;
    }
    buf.truncate(len as usize);
    buf.sort_unstable();
    buf.dedup();
    Some(buf)
}

fn sorted(mut v: Vec<u32>) -> Vec<u32> {
    v.sort_unstable();
    v.dedup();
    v
}

pub fn thread_ids(pid: u32) -> Vec<u32> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap.is_null() {
            return Vec::new();
        }
        let mut e = ThreadEntry32 {
            dw_size: std::mem::size_of::<ThreadEntry32>() as u32,
            ..Default::default()
        };
        let mut out = Vec::new();
        let mut ok = Thread32First(snap, &mut e) != 0;
        while ok {
            if e.th32_owner_process_id == pid {
                out.push(e.th32_thread_id);
            }
            ok = Thread32Next(snap, &mut e) != 0;
        }
        let _ = CloseHandle(snap);
        out
    }
}

/// Bind a process to `target`, leaving the threads in `skip` untouched (used
/// for key threads that get their own per-core binding). Their original state
/// is still snapshotted on the first apply so restore stays faithful.
pub fn apply_excluding(pid: u32, target: &[u32], skip: &[u32]) {
    let target = sorted(target.to_vec());
    if target.is_empty() {
        return;
    }
    unsafe {
        let hp = OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if hp.is_null() {
            return;
        }
        let mut map = saved_map();
        let first = !map.contains_key(&pid);
        let entry = map.entry(pid).or_insert_with(|| Saved {
            default_sets: get_sets(GetProcessDefaultCpuSets, hp),
            threads: HashMap::new(),
        });

        // Existing threads first: SetProcessDefaultCpuSets does not migrate them.
        for tid in thread_ids(pid) {
            let skipped = skip.contains(&tid);
            if skipped && !first {
                continue;
            }
            let ht = OpenThread(
                THREAD_SET_LIMITED_INFORMATION | THREAD_QUERY_LIMITED_INFORMATION,
                0,
                tid,
            );
            if ht.is_null() {
                continue;
            }
            let cur = get_sets(GetThreadSelectedCpuSets, ht);
            // Snapshot only threads that existed before our first apply. Threads
            // created later inherit the modified process default and are cleared
            // on restore instead of being saved as "original".
            if first && !entry.threads.contains_key(&tid) {
                entry.threads.insert(tid, cur.clone());
            }
            if skipped || cur.as_deref() == Some(target.as_slice()) {
                let _ = CloseHandle(ht);
                continue;
            }
            let _ = SetThreadSelectedCpuSets(ht, target.as_ptr(), target.len() as u32);
            let _ = CloseHandle(ht);
        }

        // Then the process default, so threads created later inherit the target.
        let cur_default = get_sets(GetProcessDefaultCpuSets, hp);
        if cur_default.as_deref() != Some(target.as_slice()) {
            let _ = SetProcessDefaultCpuSets(hp, target.as_ptr(), target.len() as u32);
        }
        let _ = CloseHandle(hp);
    }
}

pub fn restore(pid: u32) {
    let Some(saved) = saved_map().remove(&pid) else { return };
    unsafe {
        let hp = OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if !hp.is_null() {
            for tid in thread_ids(pid) {
                let ht = OpenThread(THREAD_SET_LIMITED_INFORMATION, 0, tid);
                if ht.is_null() {
                    continue;
                }
                match saved.threads.get(&tid).and_then(|o| o.as_ref()) {
                    Some(orig) => {
                        let _ = SetThreadSelectedCpuSets(ht, orig.as_ptr(), orig.len() as u32);
                    }
                    None => {
                        // Clear explicit selection so the thread follows the process default again
                        let _ = SetThreadSelectedCpuSets(ht, std::ptr::null(), 0);
                    }
                }
                let _ = CloseHandle(ht);
            }
            if let Some(orig) = &saved.default_sets {
                let _ = SetProcessDefaultCpuSets(hp, orig.as_ptr(), orig.len() as u32);
            } else {
                let _ = SetProcessDefaultCpuSets(hp, std::ptr::null(), 0);
            }
            let _ = CloseHandle(hp);
        }
    }
}

pub fn restore_all() {
    let keys: Vec<u32> = saved_map().keys().copied().collect();
    for pid in keys {
        restore(pid);
    }
}

pub fn is_managed(pid: u32) -> bool {
    saved_map().contains_key(&pid)
}

pub fn managed_pids() -> Vec<u32> {
    saved_map().keys().copied().collect()
}

/// Drop bookkeeping for a process that has already exited (kernel cleared its sets).
pub fn forget(pid: u32) {
    saved_map().remove(&pid);
}

/// Cumulative CPU time (100 ns ticks) per thread of `pid`, largest first.
pub fn thread_cpu_times(pid: u32) -> Vec<(u32, u64)> {
    let mut out = Vec::new();
    unsafe {
        for tid in thread_ids(pid) {
            let ht = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, tid);
            if ht.is_null() {
                continue;
            }
            let (mut c, mut e, mut k, mut u) = (
                FileTime::default(),
                FileTime::default(),
                FileTime::default(),
                FileTime::default(),
            );
            if GetThreadTimes(ht, &mut c, &mut e, &mut k, &mut u) != 0 {
                out.push((tid, k.ticks().saturating_add(u.ticks())));
            }
            let _ = CloseHandle(ht);
        }
    }
    out.sort_by_key(|x| std::cmp::Reverse(x.1));
    out
}

/// Pick the busiest `count` threads (by cumulative CPU time).
pub fn pick_key_threads(pid: u32, count: usize) -> Vec<u32> {
    if count == 0 {
        return Vec::new();
    }
    thread_cpu_times(pid).into_iter().take(count).map(|(t, _)| t).collect()
}

/// Bind individual threads (tid -> CPU Set Ids) and remember their original sets.
/// Reuses the per-process saved table so restore(pid) also undoes these bindings.
pub fn apply_key_threads(pid: u32, targets: &[(u32, Vec<u32>)]) -> usize {
    if targets.is_empty() {
        return 0;
    }
    unsafe {
        let hp = OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if hp.is_null() {
            return 0;
        }
        let mut map = saved_map();
        let first = !map.contains_key(&pid);
        let entry = map.entry(pid).or_insert_with(|| Saved {
            default_sets: get_sets(GetProcessDefaultCpuSets, hp),
            threads: HashMap::new(),
        });
        if first {
            // Key-thread binding can be the first operation touching this process:
            // snapshot every existing thread now so restore can undo it faithfully.
            for tid in thread_ids(pid) {
                if entry.threads.contains_key(&tid) {
                    continue;
                }
                let ht = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, tid);
                if ht.is_null() {
                    continue;
                }
                entry.threads.insert(tid, get_sets(GetThreadSelectedCpuSets, ht));
                let _ = CloseHandle(ht);
            }
        }
        let mut applied = 0;
        for (tid, set) in targets {
            if set.is_empty() {
                continue;
            }
            let target = sorted(set.clone());
            let ht = OpenThread(
                THREAD_SET_LIMITED_INFORMATION | THREAD_QUERY_LIMITED_INFORMATION,
                0,
                *tid,
            );
            if ht.is_null() {
                continue;
            }
            let cur = get_sets(GetThreadSelectedCpuSets, ht);
            if cur.as_deref() == Some(target.as_slice()) {
                let _ = CloseHandle(ht);
                continue;
            }
            if SetThreadSelectedCpuSets(ht, target.as_ptr(), target.len() as u32) != 0 {
                applied += 1;
            }
            let _ = CloseHandle(ht);
        }
        let _ = CloseHandle(hp);
        applied
    }
}
