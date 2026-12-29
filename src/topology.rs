//! Read-only CPU topology discovery and scheduling plan.
//! Uses raw Win32 ABI declarations so it does not depend on a specific
//! windows-crate struct field layout. No system state is modified here.

use serde::Serialize;
use std::ffi::c_void;
use std::sync::OnceLock;

const RELATION_CACHE: u32 = 2;

#[link(name = "kernel32")]
extern "system" {
    fn GetSystemCpuSetInformation(
        information: *mut c_void,
        information_length: u32,
        returned_length: *mut u32,
        process: *mut c_void,
        flags: u32,
    ) -> i32;
    fn GetLogicalProcessorInformationEx(
        relationship_type: u32,
        buffer: *mut c_void,
        returned_length: *mut u32,
    ) -> i32;
    fn GetLastError() -> u32;
}

const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

fn read_u8(b: &[u8], off: usize) -> Option<u8> {
    b.get(off).copied()
}
fn read_u16(b: &[u8], off: usize) -> Option<u16> {
    let s = b.get(off..off + 2)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}
fn read_u32(b: &[u8], off: usize) -> Option<u32> {
    let s = b.get(off..off + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn read_u64(b: &[u8], off: usize) -> Option<u64> {
    let s = b.get(off..off + 8)?;
    Some(u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

#[derive(Clone, Debug, Serialize)]
pub struct CpuSet {
    /// CPU Set Id used by SetThreadSelectedCpuSets / SetProcessDefaultCpuSets
    pub id: u32,
    pub group: u16,
    pub logical: u8,
    pub core_index: u8,
    pub l3_index: u8,
    pub efficiency_class: u8,
    pub parked: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct L3Group {
    pub size_mib: u32,
    /// CPU Set Ids whose (group, logical bit) belongs to this L3 instance
    pub sets: Vec<u32>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TopologyKind {
    /// Multiple L3 domains with a clearly larger one (X3D-style V-Cache CCD).
    AsymmetricL3,
    /// Multiple similar L3 domains: plain dual/multi-CCD, multi-socket Xeon E5, Threadripper.
    MultiL3,
    /// Multiple efficiency-class tiers: Intel P/E/LPE (incl. Core Ultra), hybrid AMD.
    TieredCores,
    /// One large L3 domain (single-CCD X3D-style).
    LargeL3Single,
    /// Uniform single-L3 topology (e.g. i5-1135G7, i5-12400).
    Uniform,
    Unknown,
}

#[derive(Clone, Debug, Serialize)]
pub struct Topology {
    pub groups: u16,
    pub logical_count: usize,
    pub sets: Vec<CpuSet>,
    pub l3_groups: Vec<L3Group>,
    pub efficiency_classes: Vec<u8>,
    pub kind: TopologyKind,
}

static TOPOLOGY: OnceLock<Topology> = OnceLock::new();

/// Hardware topology is static for the lifetime of the process; discover once.
pub fn cached() -> &'static Topology {
    TOPOLOGY.get_or_init(discover)
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct Plan {
    /// CPU Set Ids for whitelisted game processes; None means do not intervene
    pub game_sets: Option<Vec<u32>>,
    /// CPU Set Ids for whitelisted background processes
    pub bg_sets: Option<Vec<u32>>,
    pub reason: String,
}

fn cpu_set_information() -> Option<Vec<u8>> {
    unsafe {
        let mut len = 0u32;
        let _ = GetSystemCpuSetInformation(std::ptr::null_mut(), 0, &mut len, std::ptr::null_mut(), 0);
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        let ok = GetSystemCpuSetInformation(buf.as_mut_ptr().cast(), len, &mut len, std::ptr::null_mut(), 0);
        if ok == 0 && GetLastError() != ERROR_INSUFFICIENT_BUFFER {
            return None;
        }
        if ok == 0 {
            buf = vec![0u8; len as usize];
            if GetSystemCpuSetInformation(buf.as_mut_ptr().cast(), len, &mut len, std::ptr::null_mut(), 0) == 0 {
                return None;
            }
        }
        buf.truncate(len as usize);
        Some(buf)
    }
}

fn cache_information() -> Option<Vec<u8>> {
    unsafe {
        let mut len = 0u32;
        let _ = GetLogicalProcessorInformationEx(RELATION_CACHE, std::ptr::null_mut(), &mut len);
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        let ok = GetLogicalProcessorInformationEx(RELATION_CACHE, buf.as_mut_ptr().cast(), &mut len);
        if ok == 0 && GetLastError() != ERROR_INSUFFICIENT_BUFFER {
            return None;
        }
        if ok == 0 {
            buf = vec![0u8; len as usize];
            if GetLogicalProcessorInformationEx(RELATION_CACHE, buf.as_mut_ptr().cast(), &mut len) == 0 {
                return None;
            }
        }
        buf.truncate(len as usize);
        Some(buf)
    }
}

/// Microsoft SYSTEM_CPU_SET_INFORMATION layout (x64):
///   Size:0 u32, Type:4 u32, CpuSet.Id:8 u32, Group:12 u16,
///   LogicalProcessorIndex:14 u8, CoreIndex:15 u8, LastLevelCacheIndex:16 u8,
///   NumaNodeIndex:17 u8, EfficiencyClass:18 u8, AllFlags:19 u8
fn parse_sets(buf: &[u8]) -> Vec<CpuSet> {
    let mut out = Vec::new();
    let mut off = 0usize;
    while off + 32 <= buf.len() {
        let rec_size = read_u32(buf, off).unwrap_or(0) as usize;
        if rec_size < 32 || off + rec_size > buf.len() {
            break;
        }
        let flags = read_u8(buf, off + 19).unwrap_or(0);
        out.push(CpuSet {
            id: read_u32(buf, off + 8).unwrap_or(0),
            group: read_u16(buf, off + 12).unwrap_or(0),
            logical: read_u8(buf, off + 14).unwrap_or(0),
            core_index: read_u8(buf, off + 15).unwrap_or(0),
            l3_index: read_u8(buf, off + 16).unwrap_or(0),
            efficiency_class: read_u8(buf, off + 18).unwrap_or(0),
            parked: (flags & 1) != 0,
        });
        off += rec_size;
    }
    out
}

/// Microsoft SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX (CACHE) layout (x64):
///   Relationship:0 u32, Size:4 u32, Level:8 u8, Associativity:9 u8,
///   LineSize:10 u16, CacheSize:12 u32, Type:16 u32.
///   Newer Windows (record size 56): GroupCount u16 at 38, GROUP_AFFINITY[] at 40.
///   Older Windows (record size 40): single GROUP_AFFINITY at 24.
fn parse_l3(buf: &[u8], sets: &[CpuSet]) -> Vec<L3Group> {
    let mut out: Vec<L3Group> = Vec::new();
    let mut off = 0usize;
    while off + 24 <= buf.len() {
        let rel = read_u32(buf, off).unwrap_or(0);
        let rec_size = read_u32(buf, off + 4).unwrap_or(0) as usize;
        if rec_size < 24 || off + rec_size > buf.len() {
            break;
        }
        let level = read_u8(buf, off + 8).unwrap_or(0);
        let size_bytes = read_u32(buf, off + 12).unwrap_or(0);
        if rel == RELATION_CACHE && level == 3 && size_bytes > 0 {
            let mut members = Vec::new();
            let count_at_38 = read_u16(buf, off + 38).map(|c| c as usize);
            let new_layout = rec_size >= 56
                && count_at_38.is_some_and(|c| c >= 1 && 40 + c * 16 <= rec_size);
            let mut apply_group = |base: usize| {
                if base + 16 <= off + rec_size {
                    if let (Some(mask), Some(group)) = (read_u64(buf, base), read_u16(buf, base + 8)) {
                        for s in sets {
                            if s.group == group && (mask & (1u64 << s.logical)) != 0 {
                                members.push(s.id);
                            }
                        }
                    }
                }
            };
            if new_layout {
                for g in 0..count_at_38.unwrap_or(0) {
                    apply_group(off + 40 + g * 16);
                }
            } else {
                apply_group(off + 24);
            }
            if !members.is_empty() {
                members.sort_unstable();
                members.dedup();
                out.push(L3Group {
                    size_mib: size_bytes / (1024 * 1024),
                    sets: members,
                });
            }
        }
        off += rec_size;
    }
    // Coalesce duplicate records describing the same L3 instance
    out.sort_by(|a, b| a.sets.cmp(&b.sets));
    let mut merged: Vec<L3Group> = Vec::new();
    for g in out {
        if let Some(last) = merged.last_mut() {
            if last.sets == g.sets {
                last.size_mib = last.size_mib.max(g.size_mib);
                continue;
            }
        }
        merged.push(g);
    }
    merged
}

pub fn discover() -> Topology {
    let sets = cpu_set_information().as_deref().map(parse_sets).unwrap_or_default();
    let l3_groups = match cache_information() {
        Some(buf) => parse_l3(&buf, &sets),
        None => Vec::new(),
    };
    let mut efficiency_classes: Vec<u8> = sets.iter().map(|s| s.efficiency_class).collect();
    efficiency_classes.sort_unstable();
    efficiency_classes.dedup();
    let groups = sets.iter().map(|s| s.group).max().map(|g| g + 1).unwrap_or(1);

    let mut sizes: Vec<u32> = l3_groups.iter().map(|g| g.size_mib).collect();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    let max_l3 = sizes.first().copied().unwrap_or(0);
    let second_l3 = sizes.get(1).copied().unwrap_or(0);

    // Order matters: a large-L3 hybrid (e.g. X3D + V-Cache) is handled first, then
    // tiered efficiency cores (P/E/LPE), then multi-L3 / large-L3 / uniform fallbacks.
    let kind = if l3_groups.len() >= 2 && max_l3 >= 64 && max_l3 >= second_l3.saturating_mul(2) {
        TopologyKind::AsymmetricL3
    } else if efficiency_classes.len() >= 2 {
        TopologyKind::TieredCores
    } else if l3_groups.len() >= 2 {
        TopologyKind::MultiL3
    } else if max_l3 >= 64 {
        TopologyKind::LargeL3Single
    } else if sets.len() >= 2 {
        TopologyKind::Uniform
    } else {
        TopologyKind::Unknown
    };

    Topology {
        logical_count: sets.len(),
        groups,
        sets,
        l3_groups,
        efficiency_classes,
        kind,
    }
}

/// Decide whether to intervene at all, based only on discovered topology.
/// `bg_enabled` must be explicitly opted in by the user.
pub fn plan(t: &Topology, bg_enabled: bool, avoid_core0: bool) -> Plan {
    match t.kind {
        TopologyKind::AsymmetricL3 => {
            if let Some(big) = t.l3_groups.iter().max_by_key(|g| g.size_mib) {
                let game = big.sets.clone();
                let bg = if bg_enabled {
                    let mut other = Vec::new();
                    for g in &t.l3_groups {
                        if g.size_mib < big.size_mib {
                            other.extend_from_slice(&g.sets);
                        }
                    }
                    (!other.is_empty()).then_some(other)
                } else {
                    None
                };
                return Plan {
                    game_sets: Some(game),
                    bg_sets: bg,
                    reason: "asymmetric-l3: bind game to the large-L3 domain; background to other L3 domains".into(),
                };
            }
            Plan::default()
        }
        TopologyKind::TieredCores => {
            // Higher EfficiencyClass = faster / less power-efficient cores.
            // Bind the game to the fastest class (P-cores) and background to
            // every slower class (E-cores, LPE-cores). `avoid_core0` keeps the
            // lowest physical core (both SMT siblings) free for OS interrupts.
            let max_eff = t.efficiency_classes.iter().copied().max().unwrap_or(0);
            let first_core = avoid_core0
                .then(|| t.sets.iter().map(|s| (s.group, s.core_index)).min())
                .flatten();
            let keep = |s: &&CpuSet| first_core.is_none_or(|fc| (s.group, s.core_index) != fc);
            let game: Vec<u32> = t
                .sets
                .iter()
                .filter(|s| s.efficiency_class == max_eff && keep(s))
                .map(|s| s.id)
                .collect();
            let bg: Vec<u32> = t
                .sets
                .iter()
                .filter(|s| s.efficiency_class < max_eff && keep(s))
                .map(|s| s.id)
                .collect();
            Plan {
                game_sets: (!game.is_empty()).then_some(game),
                bg_sets: (bg_enabled && !bg.is_empty()).then_some(bg),
                reason: "tiered-cores: game on performance cores; optional background on efficiency cores".into(),
            }
        }
        TopologyKind::MultiL3 | TopologyKind::LargeL3Single | TopologyKind::Uniform => {
            let mut game = None;
            if avoid_core0 {
                let first_core = t.sets.iter().map(|s| (s.group, s.core_index)).min();
                if let Some((g, c)) = first_core {
                    let keep: Vec<u32> = t
                        .sets
                        .iter()
                        .filter(|s| (s.group, s.core_index) != (g, c))
                        .map(|s| s.id)
                        .collect();
                    if !keep.is_empty() {
                        game = Some(keep);
                    }
                }
            }
            Plan {
                game_sets: game,
                bg_sets: None,
                reason: match t.kind {
                    TopologyKind::MultiL3 => "multi-l3-domains: no hard binding by default",
                    TopologyKind::LargeL3Single => "single-large-l3: no hard binding needed (one L3 domain)",
                    _ => "uniform topology: no hard binding by default",
                }.into(),
            }
        }
        TopologyKind::Unknown => Plan::default(),
    }
}

pub fn report() -> String {
    let t = cached();
    let p = plan(t, false, false);
    let mut s = format!(
        "logical={} groups={} kind={:?} l3_groups={} eff_classes={:?}\n",
        t.logical_count,
        t.groups,
        t.kind,
        t.l3_groups.len(),
        t.efficiency_classes
    );
    for (i, g) in t.l3_groups.iter().enumerate() {
        s.push_str(&format!("  L3[{}] {} MiB sets={:?}\n", i, g.size_mib, g.sets));
    }
    s.push_str(&format!("plan={} game_sets={:?}\n", p.reason, p.game_sets));
    s
}

/// Structured form for the UI core-binding editor.
#[derive(Clone, Debug, Serialize)]
pub struct TopologyDetail {
    pub logical_count: usize,
    pub groups: u16,
    pub kind: TopologyKind,
    pub l3_groups: Vec<L3Group>,
    pub sets: Vec<CpuSet>,
    /// Core set the automatic policy would give to whitelisted game processes
    pub auto_game_sets: Vec<u32>,
    /// Core set available for background isolation under the automatic policy
    pub auto_bg_sets: Vec<u32>,
    pub reason: String,
}

pub fn detail(bg_enabled: bool, avoid_core0: bool) -> TopologyDetail {
    let t = cached();
    let p = plan(t, bg_enabled, avoid_core0);
    TopologyDetail {
        logical_count: t.logical_count,
        groups: t.groups,
        kind: t.kind.clone(),
        l3_groups: t.l3_groups.clone(),
        sets: t.sets.clone(),
        auto_game_sets: p.game_sets.unwrap_or_default(),
        auto_bg_sets: p.bg_sets.unwrap_or_default(),
        reason: p.reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(id: u32, core: u8, eff: u8) -> CpuSet {
        CpuSet { id, group: 0, logical: core, core_index: core, l3_index: 0, efficiency_class: eff, parked: false }
    }

    fn topo(kind: TopologyKind, sets: Vec<CpuSet>, l3_groups: Vec<L3Group>, eff: Vec<u8>) -> Topology {
        Topology { groups: 1, logical_count: sets.len(), sets, l3_groups, efficiency_classes: eff, kind }
    }

    #[test]
    fn x3d_binds_game_to_large_l3_ccd() {
        let sets = (0..8).map(|i| set(i, i as u8, 0)).collect::<Vec<_>>();
        let t = topo(
            TopologyKind::AsymmetricL3,
            sets,
            vec![L3Group { size_mib: 96, sets: vec![0, 1, 2, 3] }, L3Group { size_mib: 32, sets: vec![4, 5, 6, 7] }],
            vec![0],
        );
        let p = plan(&t, true, false);
        assert_eq!(p.game_sets, Some(vec![0, 1, 2, 3]));
        assert_eq!(p.bg_sets, Some(vec![4, 5, 6, 7]));
        assert_eq!(plan(&t, false, false).bg_sets, None);
    }

    #[test]
    fn hybrid_binds_game_to_p_cores_and_bg_to_e_cores() {
        // Higher EfficiencyClass = P-cores (1); lower class = E-cores (0).
        let sets = vec![set(0, 0, 1), set(1, 1, 1), set(2, 2, 1), set(3, 3, 1), set(4, 4, 0), set(5, 5, 0)];
        let t = topo(TopologyKind::TieredCores, sets, vec![], vec![0, 1]);
        let p = plan(&t, true, false);
        assert_eq!(p.game_sets, Some(vec![0, 1, 2, 3]));
        assert_eq!(p.bg_sets, Some(vec![4, 5]));
        assert_eq!(plan(&t, false, false).game_sets, Some(vec![0, 1, 2, 3]));
        assert_eq!(plan(&t, false, false).bg_sets, None);
        // avoid_core0 removes both SMT siblings of physical core 0 from both sets.
        let avoided = plan(&t, true, true);
        assert_eq!(avoided.game_sets, Some(vec![1, 2, 3]));
        assert_eq!(avoided.bg_sets, Some(vec![4, 5]));
    }

    #[test]
    fn uniform_topology_off_by_default_and_avoids_only_core_zero_when_asked() {
        let sets = vec![set(0, 0, 0), set(1, 0, 0), set(2, 1, 0), set(3, 1, 0)];
        let t = topo(TopologyKind::Uniform, sets, vec![L3Group { size_mib: 32, sets: vec![0, 1, 2, 3] }], vec![0]);
        assert_eq!(plan(&t, false, false).game_sets, None);
        let p = plan(&t, false, true);
        // both SMT siblings of physical core 0 (core_index 0) must be excluded together
        assert_eq!(p.game_sets, Some(vec![2, 3]));
    }

    #[test]
    fn discover_is_panic_free() {
        let t = discover();
        let _ = plan(&t, true, true);
        let _ = report();
        let _ = cached();
        let _ = detail(true, false);
    }

    #[test]
    fn core_ultra_three_tiers_send_e_and_lpe_to_background() {
        let sets = vec![
            set(0, 0, 2), set(1, 1, 2), set(2, 2, 1), set(3, 3, 1), set(4, 4, 0), set(5, 5, 0),
        ];
        let t = topo(TopologyKind::TieredCores, sets, vec![], vec![0, 1, 2]);
        let p = plan(&t, true, false);
        assert_eq!(p.game_sets, Some(vec![0, 1]));
        assert_eq!(p.bg_sets, Some(vec![2, 3, 4, 5]));
    }

    #[test]
    fn single_large_l3_does_not_bind_game() {
        let sets = vec![set(0, 0, 0), set(1, 1, 0), set(2, 2, 0), set(3, 3, 0)];
        let t = topo(
            TopologyKind::LargeL3Single,
            sets,
            vec![L3Group { size_mib: 96, sets: vec![0, 1, 2, 3] }],
            vec![0],
        );
        assert_eq!(plan(&t, false, false).game_sets, None);
        assert_eq!(plan(&t, true, false).bg_sets, None);
    }

    #[test]
    fn multi_l3_equal_domains_off_unless_avoid_core0() {
        let sets: Vec<CpuSet> = (0..8).map(|i| set(i as u32, i as u8, 0)).collect();
        let t = topo(
            TopologyKind::MultiL3,
            sets,
            vec![
                L3Group { size_mib: 32, sets: vec![0, 1, 2, 3] },
                L3Group { size_mib: 32, sets: vec![4, 5, 6, 7] },
            ],
            vec![0],
        );
        assert_eq!(plan(&t, false, false).game_sets, None);
        let p = plan(&t, false, true);
        assert_eq!(p.game_sets, Some(vec![1, 2, 3, 4, 5, 6, 7]));
    }
}
