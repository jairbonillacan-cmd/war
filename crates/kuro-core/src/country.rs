//! Country Management: 3 One-Click Laws, 4 Buildings Construction Queue, and State Overview (`T-18`).
//!
//! Architecture invariants (ADR-002, ADR-013):
//! - Zero floats, zero `HashMap`, zero per-tick heap allocations (sleeping when all queues empty).
//! - Split Borrow View (`ConstructionView<'a>`) enforces clean module boundaries.

use crate::tables::{NationModifiers, StateModifiers, MAX_BP};
use kuro_types::{BuildingKind, LawCategory, LocationId, NationId, StateId};
use serde::{Deserialize, Serialize};

/// Political Power cost to change any National Law (`SCREEN_BLUEPRINTS.md §6.1`).
pub const LAW_CHANGE_PP_COST: i32 = 50;
pub const MAX_INFRA_LEVEL: u8 = 5;
pub const MAX_FORT_LEVEL: u8 = 3;
pub const MAX_QUEUE_LEN: usize = 8;

/// Persistent building project in a nation's FIFO Construction Queue.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConstructionOrder {
    pub state_id: StateId,
    pub building: BuildingKind,
    /// Accumulated construction work in `days * 10_000` basis points.
    pub progress_bp: u32,
    pub cost_days: u16,
}

/// Per-nation Laws & Construction Queues (`T-18`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CountryTable {
    pub tax_law: Vec<u8>,
    pub conscription_law: Vec<u8>,
    pub economy_law: Vec<u8>,
    /// Construction speed modifier in bp (`10_000 = 1.0x`, West trait = `11_500`).
    pub construction_speed_bp: Vec<u16>,
    pub queues: Vec<Vec<ConstructionOrder>>,
}

impl CountryTable {
    pub fn new_for_nations(nation_count: usize) -> Self {
        Self {
            tax_law: vec![1; nation_count],
            conscription_law: vec![1; nation_count],
            economy_law: vec![1; nation_count],
            construction_speed_bp: vec![MAX_BP; nation_count],
            queues: vec![Vec::new(); nation_count],
        }
    }

    #[inline]
    pub fn has_any_construction(&self) -> bool {
        self.queues.iter().any(|q| !q.is_empty())
    }
}

/// Returns `(money_cost, material_cost, base_days)` for one of the 4 MVP buildings.
pub const fn building_spec(building: BuildingKind) -> (i64, i64, u16) {
    match building {
        BuildingKind::CivFactory => (250, 60, 60),
        BuildingKind::MilFactory => (280, 80, 60),
        BuildingKind::Infrastructure => (160, 40, 40),
        BuildingKind::Fortification => (140, 35, 35),
    }
}

/// Applies a one-click National Law change (`50 PP` cost) and marks affected modifiers dirty.
#[allow(clippy::too_many_arguments)]
pub fn set_national_law(
    country: &mut CountryTable,
    nation_pp: &mut [i32],
    nation_tax_rate_bp: &mut [u16],
    nation_conscription_bp: &mut [u16],
    nation_stability_bp: &mut [u16],
    nation_mil_output_bp: &mut [u16],
    state_owner: &[NationId],
    nation_mods: &mut NationModifiers,
    state_mods: &mut StateModifiers,
    nation: NationId,
    category: LawCategory,
    tier: u8,
) -> Result<(), String> {
    let n = nation.0 as usize;
    let t = tier.min(2);
    if n >= country.tax_law.len() {
        return Err(format!("invalid nation {}", nation.0));
    }
    let current = match category {
        LawCategory::Taxes => country.tax_law[n],
        LawCategory::Conscription => country.conscription_law[n],
        LawCategory::Economy => country.economy_law[n],
    };
    if current == t {
        return Err("law tier already active".to_string());
    }
    if nation_pp[n] < LAW_CHANGE_PP_COST {
        return Err("insufficient political power (50 PP required)".to_string());
    }
    nation_pp[n] = nation_pp[n].saturating_sub(LAW_CHANGE_PP_COST);

    match category {
        LawCategory::Taxes => {
            country.tax_law[n] = t;
            nation_tax_rate_bp[n] = match t {
                0 => 1_000,
                1 => 1_500,
                _ => 2_200,
            };
            // Low taxes lift stability; High taxes strain stability slightly.
            if t == 0 {
                nation_stability_bp[n] = nation_stability_bp[n].saturating_add(400).min(MAX_BP);
            } else if t == 2 {
                nation_stability_bp[n] = nation_stability_bp[n].saturating_sub(400);
            }
        }
        LawCategory::Conscription => {
            country.conscription_law[n] = t;
            nation_conscription_bp[n] = match t {
                0 => 300,
                1 => 550,
                _ => 950,
            };
        }
        LawCategory::Economy => {
            let prev_econ = country.economy_law[n];
            country.economy_law[n] = t;
            let prev_mil_delta: i32 = match prev_econ {
                0 => -1_000,
                2 => 2_000,
                _ => 0,
            };
            let next_mil_delta: i32 = match t {
                0 => -1_000,
                2 => 2_000,
                _ => 0,
            };
            let cur_mil = i32::from(nation_mil_output_bp[n]) - prev_mil_delta + next_mil_delta;
            nation_mil_output_bp[n] = cur_mil.clamp(5_000, 30_000) as u16;

            let prev_con_delta: i32 = match prev_econ {
                0 => 2_000,
                2 => -1_000,
                _ => 0,
            };
            let next_con_delta: i32 = match t {
                0 => 2_000,
                2 => -1_000,
                _ => 0,
            };
            let cur_con =
                i32::from(country.construction_speed_bp[n]) - prev_con_delta + next_con_delta;
            country.construction_speed_bp[n] = cur_con.clamp(5_000, 25_000) as u16;
        }
    }

    nation_mods.dirty[n] = true;
    for (s, &owner) in state_owner.iter().enumerate() {
        if owner == nation {
            state_mods.dirty[s] = true;
        }
    }
    Ok(())
}

/// Validates and enqueues one of the 4 MVP buildings inside an owned State.
#[allow(clippy::too_many_arguments)]
pub fn queue_building(
    country: &mut CountryTable,
    nation_money: &mut [i64],
    nation_material: &mut [i64],
    state_owner: &[NationId],
    state_capital: &[LocationId],
    state_infra: &[u8],
    loc_fort_level: &[u8],
    nation: NationId,
    state_id: StateId,
    building: BuildingKind,
) -> Result<(), String> {
    let n = nation.0 as usize;
    let s = state_id.0 as usize;
    if n >= country.queues.len() || s >= state_owner.len() {
        return Err("nation or state out of bounds".to_string());
    }
    if state_owner[s] != nation {
        return Err(format!("state {} is not owned by nation {}", s, n));
    }
    if country.queues[n].len() >= MAX_QUEUE_LEN {
        return Err("construction queue is full".to_string());
    }
    if building == BuildingKind::Infrastructure && state_infra[s] >= MAX_INFRA_LEVEL {
        return Err("state infrastructure already at max level 5".to_string());
    }
    if building == BuildingKind::Fortification {
        let cap = state_capital[s].0 as usize;
        if loc_fort_level.get(cap).copied().unwrap_or(0) >= MAX_FORT_LEVEL {
            return Err("state capital fortification already at max level 3".to_string());
        }
    }

    let (money_cost, mat_cost, cost_days) = building_spec(building);
    if nation_money[n] < money_cost || nation_material[n] < mat_cost {
        return Err("insufficient money or industrial material".to_string());
    }
    nation_money[n] = nation_money[n].saturating_sub(money_cost);
    nation_material[n] = nation_material[n].saturating_sub(mat_cost);
    country.queues[n].push(ConstructionOrder {
        state_id,
        building,
        progress_bp: 0,
        cost_days,
    });
    Ok(())
}

/// Disjoint Split Borrow View for daily construction queue execution (`ADR-013`).
pub struct ConstructionView<'a> {
    pub country: &'a mut CountryTable,
    pub state_owner: &'a [NationId],
    pub state_capital: &'a [LocationId],
    pub state_civ_factories: &'a mut [u16],
    pub state_mil_factories: &'a mut [u16],
    pub state_infra_level: &'a mut [u8],
    pub state_mods_dirty: &'a mut [bool],
    pub loc_state: &'a [StateId],
    pub loc_infra_level: &'a mut [u8],
    pub loc_fort_level: &'a mut [u8],
    pub supply_dirty_nations: &'a mut [bool],
}

/// Advances the active head item of each nation's construction queue by 1 deterministic day.
/// Returns `(country_dirty, production_dirty)`.
pub fn step_construction(view: &mut ConstructionView<'_>) -> (bool, bool) {
    if !view.country.has_any_construction() {
        return (false, false);
    }
    let mut country_dirty = false;
    let mut prod_dirty = false;

    for n in 0..view.country.queues.len() {
        if view.country.queues[n].is_empty() {
            continue;
        }
        let nation = NationId(n as u16);
        let civ_sum: u32 = view
            .state_owner
            .iter()
            .enumerate()
            .filter(|&(_, &o)| o == nation)
            .map(|(s, _)| u32::from(view.state_civ_factories[s]))
            .sum();
        let speed_bp = u32::from(view.country.construction_speed_bp[n].max(5_000));
        let civ_mult_bp = 10_000u32
            .saturating_add(civ_sum.saturating_mul(600))
            .min(25_000);
        let daily_work = (speed_bp.saturating_mul(civ_mult_bp)) / 10_000;

        let order = &mut view.country.queues[n][0];
        let s = order.state_id.0 as usize;
        if s >= view.state_owner.len() || view.state_owner[s] != nation {
            view.country.queues[n].remove(0);
            country_dirty = true;
            continue;
        }
        order.progress_bp = order.progress_bp.saturating_add(daily_work);
        country_dirty = true;

        let target_bp = u32::from(order.cost_days.max(1)).saturating_mul(10_000);
        if order.progress_bp >= target_bp {
            let done = view.country.queues[n].remove(0);
            let st_idx = done.state_id.0 as usize;
            match done.building {
                BuildingKind::CivFactory => {
                    view.state_civ_factories[st_idx] =
                        view.state_civ_factories[st_idx].saturating_add(1);
                    view.state_mods_dirty[st_idx] = true;
                }
                BuildingKind::MilFactory => {
                    view.state_mil_factories[st_idx] =
                        view.state_mil_factories[st_idx].saturating_add(1);
                    prod_dirty = true;
                }
                BuildingKind::Infrastructure => {
                    view.state_infra_level[st_idx] = view.state_infra_level[st_idx]
                        .saturating_add(1)
                        .min(MAX_INFRA_LEVEL);
                    view.state_mods_dirty[st_idx] = true;
                    for (li, &sid) in view.loc_state.iter().enumerate() {
                        if sid == done.state_id {
                            view.loc_infra_level[li] = view.state_infra_level[st_idx];
                        }
                    }
                    if let Some(d) = view.supply_dirty_nations.get_mut(n) {
                        *d = true;
                    }
                }
                BuildingKind::Fortification => {
                    let cap = view.state_capital[st_idx].0 as usize;
                    if cap < view.loc_fort_level.len() {
                        view.loc_fort_level[cap] = view.loc_fort_level[cap]
                            .saturating_add(1)
                            .min(MAX_FORT_LEVEL);
                    }
                }
            }
        }
    }
    (country_dirty, prod_dirty)
}
