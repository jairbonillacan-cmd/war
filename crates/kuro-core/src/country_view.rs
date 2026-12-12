//! Read-only Country & Laws UI view projection (`T-18`).

use crate::lut::{faction_key, faction_trait_key};
use crate::modifiers::{compute_nation_efficiencies, compute_state_monthly_outputs};
use crate::tables::MAX_BP;
use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{
    ConstructionItemView, LocationId, NationCountryView, NationId, OwnedStateView, StateId,
};

/// Builds consolidated Tab 1 Country & Laws view (`FrameSnapshot::player_country`).
/// Evaluates dirty modifier caches live via single-source formulas so Day 0 paused views and
/// immediate law switches reflect exact monthly projections without waiting for a tick.
pub fn build_nation_country_view(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    nation: NationId,
) -> NationCountryView {
    let n = nation.0 as usize;
    let country = &world.country;
    let nation_dirty = world.nation_mods.dirty.get(n).copied().unwrap_or(true);
    let (tax_eff_bp, ind_eff_bp, mp_eff_bp) = if nation_dirty {
        compute_nation_efficiencies(world.nations.stability_bp.get(n).copied().unwrap_or(7_500))
    } else {
        (
            world.nation_mods.tax_efficiency_bp[n],
            world.nation_mods.industry_efficiency_bp[n],
            world.nation_mods.manpower_recovery_bp[n],
        )
    };
    let tax_rate_bp = world.nations.tax_rate_bp.get(n).copied().unwrap_or(1_500);
    let conscription_bp = world
        .nations
        .conscription_bp
        .get(n)
        .copied()
        .unwrap_or(2_500);

    let mut states = Vec::new();
    let mut monthly_money_net = 0i64;
    let mut monthly_material_net = 0i64;
    let mut monthly_manpower_net = 0i64;
    let mut civ_sum = 0u32;

    for (s, &owner) in world.states.owner.iter().enumerate() {
        if owner != nation {
            continue;
        }
        let state_dirty = nation_dirty || world.state_mods.dirty.get(s).copied().unwrap_or(true);
        let (tax, mat, mp) = if state_dirty {
            let (_, t, m, p) = compute_state_monthly_outputs(
                world.states.population[s],
                world.states.control_bp[s],
                world.states.civ_factories[s],
                world.states.infra_level[s],
                tax_rate_bp,
                conscription_bp,
                tax_eff_bp,
                ind_eff_bp,
                mp_eff_bp,
            );
            (t, m, p)
        } else {
            (
                world.state_mods.monthly_tax_income[s],
                world.state_mods.monthly_material_output[s],
                world.state_mods.monthly_manpower_gain[s],
            )
        };
        monthly_money_net = monthly_money_net.saturating_add(tax);
        monthly_material_net = monthly_material_net.saturating_add(mat);
        monthly_manpower_net = monthly_manpower_net.saturating_add(mp);
        civ_sum = civ_sum.saturating_add(u32::from(world.states.civ_factories[s]));

        let cap = world
            .states
            .capital
            .get(s)
            .copied()
            .unwrap_or(LocationId(0));
        states.push(OwnedStateView {
            state_id: StateId(s as u16),
            state_key: map
                .state_keys
                .get(s)
                .cloned()
                .unwrap_or_else(|| format!("state_{s}")),
            capital_loc: cap,
            population: world.states.population[s],
            control_bp: world.states.control_bp[s],
            civ_factories: world.states.civ_factories[s],
            mil_factories: world.states.mil_factories[s],
            infra_level: world.states.infra_level[s],
            capital_fort_level: world
                .locations
                .fort_level
                .get(cap.0 as usize)
                .copied()
                .unwrap_or(0),
            monthly_tax: tax,
            monthly_material: mat,
        });
    }
    // Pin States with Control < 100% on top per SCREEN_BLUEPRINTS.md §6.1.
    states.sort_by(|a, b| {
        a.control_bp
            .cmp(&b.control_bp)
            .then_with(|| a.state_id.cmp(&b.state_id))
    });

    let speed_bp = u32::from(
        country
            .construction_speed_bp
            .get(n)
            .copied()
            .unwrap_or(MAX_BP)
            .max(5_000),
    );
    let civ_mult = 10_000u32
        .saturating_add(civ_sum.saturating_mul(600))
        .min(25_000);
    let daily_work = ((speed_bp * civ_mult) / 10_000).max(1_000);

    let mut queue = Vec::new();
    if let Some(q) = country.queues.get(n) {
        for item in q {
            let target = u32::from(item.cost_days.max(1)).saturating_mul(10_000);
            let prog =
                ((u64::from(item.progress_bp) * 10_000) / u64::from(target)).min(10_000) as u16;
            let rem = target.saturating_sub(item.progress_bp).div_ceil(daily_work) as u16;
            queue.push(ConstructionItemView {
                state_id: item.state_id,
                state_key: map
                    .state_keys
                    .get(item.state_id.0 as usize)
                    .cloned()
                    .unwrap_or_default(),
                building: item.building,
                progress_bp: prog,
                days_remaining: rem,
            });
        }
    }

    NationCountryView {
        nation_id: nation,
        bloc_key: faction_key(catalog, nation),
        trait_key: faction_trait_key(catalog, nation),
        tax_law: country.tax_law.get(n).copied().unwrap_or(1),
        conscription_law: country.conscription_law.get(n).copied().unwrap_or(1),
        economy_law: country.economy_law.get(n).copied().unwrap_or(1),
        construction_speed_bp: country
            .construction_speed_bp
            .get(n)
            .copied()
            .unwrap_or(MAX_BP),
        monthly_money_net,
        monthly_material_net,
        monthly_manpower_net,
        queue,
        states,
    }
}
