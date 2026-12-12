//! Daily military factory production, flat-stockpile Corps reinforcement, and view builder (`T-16`).
//!
//! Strictly float-free, zero `HashMap`, zero per-tick heap allocations (Split Borrow Views).

use crate::corps::CorpsTable;
use crate::tables::MAX_BP;
use crate::weapons::{
    compute_model_stats, total_mil_factories_for, ProductionLine, WeaponModel, WeaponsTable,
    BASE_FACTORY_WORK_BP, DAILY_EFFICIENCY_STEP_BP,
};
use kuro_data::{default_weapon_families, DataCatalog, WeaponFamilyDef};
use kuro_types::{
    BrigadeKind, NationId, NationProductionView, ProductionLineView, WeaponModelView,
};

#[inline]
fn family_def<'a>(
    catalog: &'a DataCatalog,
    defaults: &'a [WeaponFamilyDef],
    fam_idx: usize,
) -> &'a WeaponFamilyDef {
    catalog
        .weapon_families
        .get(fam_idx)
        .unwrap_or(&defaults[fam_idx.min(2)])
}

/// Disjoint Split Borrow View for daily military factory production (`ADR-013`).
pub struct ProductionView<'a> {
    pub nation_material: &'a mut [i64],
    pub nation_mil_output_bp: &'a [u16],
    pub weapons: &'a mut WeaponsTable,
    pub weapon_stockpile: &'a mut [[[i32; 3]; 3]],
}

/// Advances all active military production lines by 1 deterministic day with ZERO heap allocations.
pub fn step_military_production(view: &mut ProductionView<'_>, catalog: &DataCatalog) -> bool {
    if !view.weapons.has_any_assigned_factory() {
        return false;
    }
    let mut dirty = false;
    let defaults_arr = [(10_000i32, 1_000i32), (16_000, 1_000), (22_000, 1_000)];

    for n in 0..view.weapons.lines.len() {
        let mil_out_bp = u64::from(view.nation_mil_output_bp.get(n).copied().unwrap_or(MAX_BP));
        for fam in 0..3 {
            let line = &mut view.weapons.lines[n][fam];
            if line.assigned_factories == 0 {
                continue;
            }
            if line.efficiency_bp < MAX_BP {
                line.efficiency_bp = line
                    .efficiency_bp
                    .saturating_add(DAILY_EFFICIENCY_STEP_BP)
                    .min(MAX_BP);
                if n == 0 {
                    dirty = true;
                }
            }
            let model = &view.weapons.models[n][fam];
            let unit_cost_bp: u32 = if let Some(def) = catalog.weapon_families.get(fam) {
                compute_model_stats(model, def).2 as u32
            } else {
                let (base_cost, red_per_pt) = defaults_arr[fam];
                let mult = (10_000 - i32::from(model.mass_prod_pts) * red_per_pt).max(4_000);
                ((base_cost * mult) / 10_000).max(2_000) as u32
            };

            let has_mat = view.nation_material.get(n).copied().unwrap_or(0) > 0;
            let mat_scale: u64 = if has_mat { 10_000 } else { 2_500 };
            let work = ((((u64::from(line.assigned_factories) * BASE_FACTORY_WORK_BP)
                * u64::from(line.efficiency_bp)
                / 10_000)
                * mil_out_bp
                / 10_000)
                * mat_scale
                / 10_000)
                .min(u64::from(u32::MAX)) as u32;

            line.progress_bp = line.progress_bp.saturating_add(work);
            if line.progress_bp >= unit_cost_bp {
                let produced = (line.progress_bp / unit_cost_bp) as i32;
                line.progress_bp %= unit_cost_bp;
                if produced > 0 {
                    if let Some(stock) = view.weapon_stockpile.get_mut(n) {
                        stock[fam][0] = stock[fam][0].saturating_add(produced);
                    }
                    if let Some(mat) = view.nation_material.get_mut(n) {
                        let mat_cost = i64::from((produced + 4) / 5);
                        *mat = mat.saturating_sub(mat_cost).max(0);
                    }
                    if n == 0 {
                        dirty = true;
                    }
                }
            }
        }
    }
    dirty
}

/// Disjoint Split Borrow View for daily automatic Corps reinforcement & org recovery (`ADR-013`).
pub struct ReinforcementView<'a> {
    pub loc_supply_bp: &'a [u16],
    pub nation_manpower: &'a mut [i64],
    pub weapon_stockpile: &'a mut [[[i32; 3]; 3]],
    pub corps: &'a mut CorpsTable,
}

#[inline]
fn consume_flat_stockpile(buckets: &mut [i32; 3], need: i32) -> i32 {
    let mut rem = need;
    for slot in buckets.iter_mut() {
        if rem <= 0 {
            break;
        }
        let take = (*slot).min(rem);
        *slot -= take;
        rem -= take;
    }
    need - rem
}

/// Automatically reinforces damaged Corps from flat stockpile + manpower and recovers Org (ZERO allocs).
pub fn step_corps_reinforcement(view: &mut ReinforcementView<'_>) -> (bool, bool) {
    let mut corps_dirty = false;
    let mut prod_dirty = false;
    for c in 0..view.corps.len() {
        if view.corps.in_combat[c] {
            continue;
        }
        let need_org = view.corps.org_bp[c] < MAX_BP;
        let need_str = view.corps.strength_bp[c] < MAX_BP;
        if !need_org && !need_str {
            continue;
        }
        let loc_idx = view.corps.location[c].0 as usize;
        let sup = view.loc_supply_bp.get(loc_idx).copied().unwrap_or(MAX_BP);
        if need_org && view.corps.path[c].is_empty() {
            let org_gain = ((600u32 * u32::from(sup).max(2_000)) / 10_000) as u16;
            view.corps.org_bp[c] = view.corps.org_bp[c].saturating_add(org_gain).min(MAX_BP);
            corps_dirty = true;
        }
        if need_str && sup >= 2_500 {
            let n = view.corps.owner[c].0 as usize;
            let brigs = view.corps.brigades[c];
            let total_b = i32::from(brigs[0]) + i32::from(brigs[1]) + i32::from(brigs[2]);
            let mp_cost = i64::from(total_b) * 150;
            let has_mp = view.nation_manpower.get(n).copied().unwrap_or(0) >= mp_cost;
            if has_mp && total_b > 0 {
                let mut satisfied = 0i32;
                if let Some(stock) = view.weapon_stockpile.get_mut(n) {
                    for fam in 0..3 {
                        let req = i32::from(brigs[fam]);
                        if req > 0 {
                            satisfied += consume_flat_stockpile(&mut stock[fam], req);
                        }
                    }
                }
                if satisfied > 0 {
                    if let Some(mp) = view.nation_manpower.get_mut(n) {
                        *mp = mp.saturating_sub(mp_cost);
                    }
                    let gain = ((400 * satisfied) / total_b).max(80) as u16;
                    view.corps.strength_bp[c] =
                        view.corps.strength_bp[c].saturating_add(gain).min(MAX_BP);
                    corps_dirty = true;
                    prod_dirty = true;
                }
            }
        }
    }
    (corps_dirty, prod_dirty)
}

/// Builds presentation view for `nation`'s Weapon Designer, Production Lines, and flat stockpile.
pub fn build_nation_production_view(
    nation: NationId,
    state_owner: &[NationId],
    state_mil_factories: &[u16],
    nation_mil_output_bp: &[u16],
    weapons: &WeaponsTable,
    weapon_stockpile: &[[[i32; 3]; 3]],
    catalog: &DataCatalog,
) -> NationProductionView {
    let n = nation.0 as usize;
    let total_mil = total_mil_factories_for(state_owner, state_mil_factories, nation);
    let mil_out_bp = nation_mil_output_bp.get(n).copied().unwrap_or(MAX_BP);
    let defaults = default_weapon_families();
    let fams = [
        BrigadeKind::Infantry,
        BrigadeKind::Artillery,
        BrigadeKind::Armor,
    ];
    let mut models = Vec::with_capacity(3);
    let mut lines = Vec::with_capacity(3);
    let mut assigned = 0u16;

    for (idx, &family) in fams.iter().enumerate() {
        let def = family_def(catalog, &defaults, idx);
        let m = weapons
            .models
            .get(n)
            .map_or_else(WeaponModel::default, |arr| arr[idx].clone());
        let l = weapons
            .lines
            .get(n)
            .map_or_else(ProductionLine::default, |arr| arr[idx]);
        let s = weapon_stockpile.get(n).map_or([0; 3], |arr| arr[idx]);
        let (atk, df, cost_bp) = compute_model_stats(&m, def);
        assigned = assigned.saturating_add(l.assigned_factories);
        let daily_work = ((u64::from(l.assigned_factories) * BASE_FACTORY_WORK_BP)
            * u64::from(l.efficiency_bp)
            / 10_000)
            * u64::from(mil_out_bp)
            / 10_000;
        let daily_output_x100 = ((daily_work * 100) / u64::from(cost_bp.max(1) as u32)) as i32;

        models.push(WeaponModelView {
            family,
            generation: m.generation,
            name: m.name,
            attack_pts: m.attack_pts,
            defense_pts: m.defense_pts,
            mass_prod_pts: m.mass_prod_pts,
            max_dp: def.max_dp,
            effective_attack: atk,
            effective_defense: df,
            unit_cost_bp: cost_bp,
        });
        lines.push(ProductionLineView {
            family,
            assigned_factories: l.assigned_factories,
            efficiency_bp: l.efficiency_bp,
            daily_output_x100,
            stockpile_current: s[0],
            stockpile_prev: s[1],
            stockpile_reserve: s[2],
        });
    }

    NationProductionView {
        total_mil_factories: total_mil,
        assigned_mil_factories: assigned,
        free_mil_factories: total_mil.saturating_sub(assigned),
        mil_output_bp: mil_out_bp,
        models,
        lines,
    }
}
