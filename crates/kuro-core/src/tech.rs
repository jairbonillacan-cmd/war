//! 10-Node Tech Tree (3x3 + Repeatable `2100+` Horizon Frontier) & Corps Recruitment (`T-17`).
//!
//! Architecture invariants (ADR-002, ADR-006, ADR-013):
//! - Zero floats, zero `HashMap`, zero per-tick heap allocations (sleeping when `active_tech == None`).
//! - Split Borrow View (`TechView<'a>`) enforces clean module boundaries.

use crate::corps::{CorpsTable, MAX_BRIGADES, MIN_BRIGADES};
use crate::tables::MAX_BP;
use crate::weapons::WeaponsTable;
use kuro_data::{DataCatalog, TechNodeDef};
use kuro_types::{CorpsId, LocationId, NationId, NationTechView, TechNodeState, TechNodeView};
use serde::{Deserialize, Serialize};

/// Cost to recruit a new Operational Corps (Money + Manpower).
pub const RECRUIT_CORPS_MONEY_COST: i64 = 150;
pub const RECRUIT_CORPS_MANPOWER_COST: i64 = 8_000;

/// Per-nation research state (`completed_mask` bitset + repeatable `2100+` `frontier_level`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TechTable {
    pub completed_mask: Vec<u16>,
    pub frontier_level: Vec<u16>,
    pub active_tech: Vec<Option<u8>>,
    /// Accumulated research work in `days * 10_000` basis points.
    pub progress_bp: Vec<u32>,
    /// Research speed modifier in bp (`10_000 = 1.0x`, Central Highlands = `12_000`).
    pub research_speed_bp: Vec<u16>,
}

impl TechTable {
    pub fn new_for_nations(nation_count: usize) -> Self {
        Self {
            completed_mask: vec![0; nation_count],
            frontier_level: vec![0; nation_count],
            active_tech: vec![None; nation_count],
            progress_bp: vec![0; nation_count],
            research_speed_bp: vec![MAX_BP; nation_count],
        }
    }

    #[inline]
    pub fn is_completed(&self, nation: NationId, tech_id: u8) -> bool {
        let bit = 1u16.checked_shl(u32::from(tech_id)).unwrap_or(0);
        self.completed_mask
            .get(nation.0 as usize)
            .is_some_and(|&m| (m & bit) != 0)
    }

    #[inline]
    pub fn has_any_active(&self) -> bool {
        self.active_tech.iter().any(Option::is_some)
    }
}

/// Checks whether a tech node's prerequisites are satisfied for `nation`.
pub fn is_tech_unlocked(
    tech: &TechTable,
    nation: NationId,
    node: &TechNodeDef,
    catalog: &DataCatalog,
) -> bool {
    if !node.repeatable && tech.is_completed(nation, node.id) {
        return false;
    }
    if let Some(pr) = node.prereq {
        if !tech.is_completed(nation, pr) {
            return false;
        }
    }
    if node.requires_any_tier3 {
        let any_t3 = catalog
            .tech_nodes
            .iter()
            .any(|n| !n.repeatable && n.tier == 2 && tech.is_completed(nation, n.id));
        if !any_t3 {
            return false;
        }
    }
    true
}

/// Starts researching `tech_id` for `nation` if prerequisites are satisfied.
pub fn start_research(
    tech: &mut TechTable,
    catalog: &DataCatalog,
    nation: NationId,
    tech_id: u8,
) -> Result<(), String> {
    let n = nation.0 as usize;
    if n >= tech.active_tech.len() {
        return Err(format!("invalid nation {}", nation.0));
    }
    let node = catalog
        .tech_nodes
        .get(usize::from(tech_id))
        .ok_or_else(|| format!("unknown tech_id {tech_id}"))?;
    if !is_tech_unlocked(tech, nation, node, catalog) {
        return Err(format!(
            "tech '{}' prerequisites not met or already completed",
            node.key
        ));
    }
    if tech.active_tech[n] != Some(tech_id) {
        tech.active_tech[n] = Some(tech_id);
        tech.progress_bp[n] = 0;
    }
    Ok(())
}

/// Disjoint Split Borrow View for daily technology research progression (`ADR-013`).
pub struct TechView<'a> {
    pub tech: &'a mut TechTable,
    pub weapons: &'a mut WeaponsTable,
    pub nation_mil_output_bp: &'a mut [u16],
    pub nation_supply_range_bp: &'a mut [u16],
    pub supply_dirty_nations: &'a mut [bool],
}

/// Advances active national research by 1 deterministic day with ZERO heap allocations.
/// Returns `(tech_dirty, production_dirty)`.
pub fn step_tech_research(view: &mut TechView<'_>, catalog: &DataCatalog) -> (bool, bool) {
    if catalog.tech_nodes.is_empty() || !view.tech.has_any_active() {
        return (false, false);
    }
    let mut tech_dirty = false;
    let mut prod_dirty = false;

    for n in 0..view.tech.active_tech.len() {
        let Some(tid) = view.tech.active_tech[n] else {
            continue;
        };
        let Some(node) = catalog.tech_nodes.get(usize::from(tid)) else {
            view.tech.active_tech[n] = None;
            continue;
        };
        let speed = u32::from(view.tech.research_speed_bp[n].max(1_000));
        view.tech.progress_bp[n] = view.tech.progress_bp[n].saturating_add(speed);
        tech_dirty = true;

        let target_bp = u32::from(node.cost_days.max(1)).saturating_mul(10_000);
        if view.tech.progress_bp[n] >= target_bp {
            view.tech.progress_bp[n] = 0;
            view.tech.active_tech[n] = None;
            if node.repeatable {
                view.tech.frontier_level[n] = view.tech.frontier_level[n].saturating_add(1);
            } else if let Some(bit) = 1u16.checked_shl(u32::from(tid)) {
                view.tech.completed_mask[n] |= bit;
            }

            if let Some(fam) = node.unlock_family_gen {
                if let Some(models) = view.weapons.models.get_mut(n) {
                    let f = fam as usize;
                    models[f].generation = models[f].generation.saturating_add(1).min(10);
                    prod_dirty = true;
                }
            }
            if node.mil_output_bonus_bp > 0 {
                if let Some(m) = view.nation_mil_output_bp.get_mut(n) {
                    *m = m.saturating_add(node.mil_output_bonus_bp).min(30_000);
                    prod_dirty = true;
                }
            }
            if node.supply_range_bonus_bp > 0 {
                if let Some(s) = view.nation_supply_range_bp.get_mut(n) {
                    *s = s.saturating_add(node.supply_range_bonus_bp).min(20_000);
                }
                if let Some(d) = view.supply_dirty_nations.get_mut(n) {
                    *d = true;
                }
            }
            if node.research_speed_bonus_bp > 0 {
                view.tech.research_speed_bp[n] = view.tech.research_speed_bp[n]
                    .saturating_add(node.research_speed_bonus_bp)
                    .min(25_000);
            }
        }
    }
    (tech_dirty, prod_dirty)
}

/// Recruits a new Operational Corps (`3..=5` brigades) at a friendly controlled playable location.
#[allow(clippy::too_many_arguments)]
pub fn recruit_corps(
    corps: &mut CorpsTable,
    loc_controller: &[NationId],
    loc_impassable: &[bool],
    nation_money: &mut [i64],
    nation_manpower: &mut [i64],
    weapon_stockpile: &mut [[[i32; 3]; 3]],
    nation: NationId,
    location: LocationId,
    brigades: [u8; 3],
) -> Result<CorpsId, String> {
    let n = nation.0 as usize;
    let li = location.0 as usize;
    if n >= nation_money.len() || li >= loc_controller.len() {
        return Err("nation or location out of bounds".to_string());
    }
    if loc_impassable[li] || loc_controller[li] != nation {
        return Err(format!(
            "location {} not controlled or impassable",
            location.0
        ));
    }
    let total_b = brigades[0]
        .saturating_add(brigades[1])
        .saturating_add(brigades[2]);
    if !(MIN_BRIGADES..=MAX_BRIGADES).contains(&total_b) {
        return Err(format!("brigade count {total_b} must be within 3..=5"));
    }
    if nation_money[n] < RECRUIT_CORPS_MONEY_COST {
        return Err("insufficient money to recruit Corps".to_string());
    }
    if nation_manpower[n] < RECRUIT_CORPS_MANPOWER_COST {
        return Err("insufficient manpower to recruit Corps".to_string());
    }

    nation_money[n] = nation_money[n].saturating_sub(RECRUIT_CORPS_MONEY_COST);
    nation_manpower[n] = nation_manpower[n].saturating_sub(RECRUIT_CORPS_MANPOWER_COST);
    // Pull available initial equipment O(1) from flat stockpile (up to 40 units per brigade).
    if let Some(stock) = weapon_stockpile.get_mut(n) {
        for fam in 0..3 {
            let mut rem = i32::from(brigades[fam]) * 40;
            for bucket in &mut stock[fam] {
                if rem <= 0 {
                    break;
                }
                let take = (*bucket).min(rem);
                *bucket -= take;
                rem -= take;
            }
        }
    }
    corps
        .spawn(nation, location, brigades, 0)
        .ok_or_else(|| "failed to spawn Corps".to_string())
}

/// Builds presentation view of a nation's 10-node Tech Tree (`FrameSnapshot::player_tech`).
pub fn build_nation_tech_view(
    nation: NationId,
    tech: &TechTable,
    catalog: &DataCatalog,
) -> NationTechView {
    let n = nation.0 as usize;
    let active = tech.active_tech.get(n).copied().flatten();
    let speed = tech.research_speed_bp.get(n).copied().unwrap_or(MAX_BP);
    let frontier = tech.frontier_level.get(n).copied().unwrap_or(0);
    let cur_prog = tech.progress_bp.get(n).copied().unwrap_or(0);

    let mut nodes = Vec::with_capacity(catalog.tech_nodes.len());
    for def in &catalog.tech_nodes {
        let is_active = active == Some(def.id);
        let completed = !def.repeatable && tech.is_completed(nation, def.id);
        let state = if completed {
            TechNodeState::Completed
        } else if is_active {
            TechNodeState::Researching
        } else if is_tech_unlocked(tech, nation, def, catalog) {
            TechNodeState::Available
        } else {
            TechNodeState::Locked
        };
        let target_bp = u32::from(def.cost_days.max(1)).saturating_mul(10_000);
        let (progress_bp, days_remaining) = if completed {
            (MAX_BP, 0)
        } else if is_active {
            let pct = ((u64::from(cur_prog) * 10_000) / u64::from(target_bp)).min(10_000) as u16;
            let rem_bp = target_bp.saturating_sub(cur_prog);
            let spd = u32::from(speed.max(1_000));
            let rem_days = rem_bp.div_ceil(spd).min(u32::from(u16::MAX)) as u16;
            (pct, rem_days)
        } else {
            (0, def.cost_days)
        };
        let completed_level = if def.repeatable {
            frontier
        } else {
            u16::from(completed)
        };
        nodes.push(TechNodeView {
            id: def.id,
            key: def.key.clone(),
            effect_key: def.effect_key.clone(),
            branch: def.branch,
            tier: def.tier,
            repeatable: def.repeatable,
            state,
            progress_bp,
            cost_days: def.cost_days,
            days_remaining,
            completed_level,
        });
    }

    NationTechView {
        active_tech_id: active,
        research_speed_bp: speed,
        frontier_level: frontier,
        nodes,
    }
}
