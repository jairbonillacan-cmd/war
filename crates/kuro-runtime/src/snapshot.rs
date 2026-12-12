//! Cached `FrameSnapshot` builder avoiding redundant LUT, label, corps, battle, console, and BLAKE3 work.

use crate::saves_runtime::player_bloc_key_for;
use kuro_core::{
    build_battle_and_alert_views, build_color_lut_rgba8, build_combat_forecast, build_corps_views,
    build_frontline_segments, build_map_labels, build_nation_country_view,
    build_nation_diplomacy_view, build_nation_events_view, build_nation_production_view,
    build_nation_tech_view, build_selected_location_view, build_supply_overlay, ConsoleLog,
    SimSessionState, WorldState,
};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{
    ActiveBattleView, CorpsId, CorpsSnapshotView, FrameSnapshot, FrontlineSegmentView,
    MapLabelView, NationCountryView, NationDiplomacyView, NationEventsView, NationId,
    NationProductionView, NationTechView, RailSegmentView, SimDate, SupplyHubView,
    TacticalAlertView,
};
use std::fmt::Write;
use std::sync::Arc;

/// Worker-local cache eliminating per-snapshot allocations unless version counters change.
pub(crate) struct SnapshotCache {
    date: SimDate,
    date_text: String,
    lut_version: u64,
    map_lut: Arc<Vec<u8>>,
    labels_version: u64,
    map_labels: Arc<Vec<MapLabelView>>,
    corps_version: u64,
    corps: Arc<Vec<CorpsSnapshotView>>,
    selected_corps: Arc<Vec<CorpsId>>,
    battles_version: u64,
    battles: Arc<Vec<ActiveBattleView>>,
    alerts: Arc<Vec<TacticalAlertView>>,
    wars: Arc<Vec<[u16; 2]>>,
    frontline_segments: Arc<Vec<FrontlineSegmentView>>,
    rail_segments: Arc<Vec<RailSegmentView>>,
    supply_hubs: Arc<Vec<SupplyHubView>>,
    production_version: u64,
    player_production: Arc<NationProductionView>,
    tech_version: u64,
    player_tech: Arc<NationTechView>,
    country_version: u64,
    player_country: Arc<NationCountryView>,
    diplomacy_version: u64,
    player_diplomacy: Arc<NationDiplomacyView>,
    events_version: u64,
    player_events: Arc<NationEventsView>,
    console_version: u64,
    console_lines: Arc<Vec<String>>,
    player_nation: NationId,
    player_bloc_key: Arc<String>,
    last_save_notice: Arc<String>,
    checksum_short: String,
}

fn format_date_exact(date: SimDate) -> String {
    let mut s = String::with_capacity(10);
    let _ = write!(&mut s, "{date}");
    s
}

fn collect_wars(world: &WorldState) -> Vec<[u16; 2]> {
    world.wars.iter().map(|&(a, b)| [a.0, b.0]).collect()
}

impl SnapshotCache {
    pub(crate) fn new(
        world: &WorldState,
        map: &MapStaticData,
        catalog: &DataCatalog,
        session: &SimSessionState,
        console: &ConsoleLog,
    ) -> Self {
        let (battles, alerts) = build_battle_and_alert_views(
            &world.combat,
            &world.corps,
            &world.locations.supply_bp,
            &world.locations.fort_level,
            map,
            catalog,
        );
        let frontline_segments = build_frontline_segments(
            &world.locations.controller,
            &world.locations.impassable,
            &world.wars,
            map,
        );
        let (rail_segments, supply_hubs) = build_supply_overlay(
            &world.locations.controller,
            &world.locations.impassable,
            &world.locations.supply_bp,
            &world.nations.capital_location,
            &world.wars,
            map,
        );
        let pn = session.player_nation;
        let player_production = build_nation_production_view(
            pn,
            &world.states.owner,
            &world.states.mil_factories,
            &world.nations.mil_output_bp,
            &world.weapons,
            &world.weapon_stockpile,
            catalog,
        );
        let player_tech = build_nation_tech_view(pn, &world.tech, catalog);
        let player_country = build_nation_country_view(world, map, catalog, pn);
        let player_diplomacy = build_nation_diplomacy_view(world, map, catalog, pn);
        let player_events = build_nation_events_view(world, map, catalog);
        Self {
            date: world.date,
            date_text: format_date_exact(world.date),
            lut_version: session.lut_version,
            map_lut: Arc::new(build_color_lut_rgba8(
                world,
                map,
                catalog,
                session.map_mode,
                session.selected_location,
                session.hovered_location,
            )),
            labels_version: session.labels_version,
            map_labels: Arc::new(build_map_labels(world, map, catalog)),
            corps_version: session.corps_version,
            corps: Arc::new(build_corps_views(
                &world.corps,
                &world.locations.supply_bp,
                map,
                catalog,
            )),
            selected_corps: Arc::new(session.selected_corps.clone()),
            battles_version: session.battles_version,
            battles: Arc::new(battles),
            alerts: Arc::new(alerts),
            wars: Arc::new(collect_wars(world)),
            frontline_segments: Arc::new(frontline_segments),
            rail_segments: Arc::new(rail_segments),
            supply_hubs: Arc::new(supply_hubs),
            production_version: session.production_version,
            player_production: Arc::new(player_production),
            tech_version: session.tech_version,
            player_tech: Arc::new(player_tech),
            country_version: session.country_version,
            player_country: Arc::new(player_country),
            diplomacy_version: session.diplomacy_version,
            player_diplomacy: Arc::new(player_diplomacy),
            events_version: session.events_version,
            player_events: Arc::new(player_events),
            console_version: console.version(),
            console_lines: Arc::new(console.to_vec()),
            player_nation: pn,
            player_bloc_key: Arc::new(player_bloc_key_for(catalog, pn)),
            last_save_notice: Arc::new(session.last_save_notice.clone()),
            checksum_short: world.compute_checksum_short_hex(),
        }
    }

    pub(crate) fn refresh_checksum(&mut self, world: &WorldState) -> &str {
        self.checksum_short = world.compute_checksum_short_hex();
        &self.checksum_short
    }
}

pub(crate) fn build_snapshot(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    session: &SimSessionState,
    console: &ConsoleLog,
    cache: &mut SnapshotCache,
) -> FrameSnapshot {
    if cache.date != world.date {
        cache.date = world.date;
        cache.date_text.clear();
        let _ = write!(&mut cache.date_text, "{}", world.date);
    }
    if cache.lut_version != session.lut_version {
        cache.map_lut = Arc::new(build_color_lut_rgba8(
            world,
            map,
            catalog,
            session.map_mode,
            session.selected_location,
            session.hovered_location,
        ));
        let (rails, hubs) = build_supply_overlay(
            &world.locations.controller,
            &world.locations.impassable,
            &world.locations.supply_bp,
            &world.nations.capital_location,
            &world.wars,
            map,
        );
        cache.rail_segments = Arc::new(rails);
        cache.supply_hubs = Arc::new(hubs);
        cache.frontline_segments = Arc::new(build_frontline_segments(
            &world.locations.controller,
            &world.locations.impassable,
            &world.wars,
            map,
        ));
        cache.lut_version = session.lut_version;
    }
    if cache.labels_version != session.labels_version {
        cache.map_labels = Arc::new(build_map_labels(world, map, catalog));
        cache.labels_version = session.labels_version;
    }
    if cache.corps_version != session.corps_version {
        cache.corps = Arc::new(build_corps_views(
            &world.corps,
            &world.locations.supply_bp,
            map,
            catalog,
        ));
        cache.selected_corps = Arc::new(session.selected_corps.clone());
        cache.corps_version = session.corps_version;
    }
    if cache.battles_version != session.battles_version {
        let (battles, alerts) = build_battle_and_alert_views(
            &world.combat,
            &world.corps,
            &world.locations.supply_bp,
            &world.locations.fort_level,
            map,
            catalog,
        );
        cache.battles = Arc::new(battles);
        cache.alerts = Arc::new(alerts);
        cache.wars = Arc::new(collect_wars(world));
        cache.battles_version = session.battles_version;
    }
    let pn = session.player_nation;
    if cache.production_version != session.production_version {
        cache.player_production = Arc::new(build_nation_production_view(
            pn,
            &world.states.owner,
            &world.states.mil_factories,
            &world.nations.mil_output_bp,
            &world.weapons,
            &world.weapon_stockpile,
            catalog,
        ));
        cache.production_version = session.production_version;
    }
    if cache.tech_version != session.tech_version {
        cache.player_tech = Arc::new(build_nation_tech_view(pn, &world.tech, catalog));
        cache.tech_version = session.tech_version;
    }
    if cache.country_version != session.country_version {
        cache.player_country = Arc::new(build_nation_country_view(world, map, catalog, pn));
        cache.country_version = session.country_version;
    }
    if cache.diplomacy_version != session.diplomacy_version {
        cache.player_diplomacy = Arc::new(build_nation_diplomacy_view(world, map, catalog, pn));
        cache.diplomacy_version = session.diplomacy_version;
    }
    if cache.events_version != session.events_version {
        cache.player_events = Arc::new(build_nation_events_view(world, map, catalog));
        cache.events_version = session.events_version;
    }
    if cache.console_version != console.version() {
        cache.console_lines = Arc::new(console.to_vec());
        cache.console_version = console.version();
    }
    if cache.player_nation != pn {
        cache.player_nation = pn;
        cache.player_bloc_key = Arc::new(player_bloc_key_for(catalog, pn));
    }
    if cache.last_save_notice.as_str() != session.last_save_notice.as_str() {
        cache.last_save_notice = Arc::new(session.last_save_notice.clone());
    }

    let selected_location_view = session
        .selected_location
        .and_then(|loc| build_selected_location_view(world, map, catalog, loc));

    let combat_forecast =
        if !session.selected_corps.is_empty() && session.hovered_location.is_some() {
            build_combat_forecast(
                &world.corps,
                &world.wars,
                &world.locations.controller,
                &world.locations.supply_bp,
                &world.locations.fort_level,
                &world.locations.impassable,
                &session.selected_corps,
                session.hovered_location,
                map,
                catalog,
            )
        } else {
            None
        };

    FrameSnapshot {
        snapshot_version: session.snapshot_version,
        location_count: map.total_location_count() as u32,
        date: world.date,
        date_text: cache.date_text.clone(),
        tick_count: world.tick_count,
        paused: session.paused,
        speed: session.speed,
        observe_mode: session.observe_mode,
        player_nation: pn,
        player_bloc_key: Arc::clone(&cache.player_bloc_key),
        last_save_notice: Arc::clone(&cache.last_save_notice),
        map_mode: session.map_mode,
        last_tick_us: session.last_tick_us,
        checksum_short: cache.checksum_short.clone(),
        lut_version: session.lut_version,
        map_lut: Arc::clone(&cache.map_lut),
        labels_version: session.labels_version,
        map_labels: Arc::clone(&cache.map_labels),
        player_money: world.nation_money(pn),
        player_material: world.nation_material(pn),
        player_manpower: world.nation_manpower(pn),
        player_stability: world.nation_stability_pct(pn),
        player_political_power: world.nation_political_power(pn),
        active_tab: session.active_tab,
        hovered_location: session.hovered_location,
        selected_location: session.selected_location,
        selected_state: session.selected_state,
        selected_location_view,
        corps_version: session.corps_version,
        corps: Arc::clone(&cache.corps),
        selected_corps: Arc::clone(&cache.selected_corps),
        battles_version: session.battles_version,
        battles: Arc::clone(&cache.battles),
        alerts: Arc::clone(&cache.alerts),
        combat_forecast,
        wars: Arc::clone(&cache.wars),
        frontline_segments: Arc::clone(&cache.frontline_segments),
        rail_segments: Arc::clone(&cache.rail_segments),
        supply_hubs: Arc::clone(&cache.supply_hubs),
        production_version: session.production_version,
        player_production: Arc::clone(&cache.player_production),
        tech_version: session.tech_version,
        player_tech: Arc::clone(&cache.player_tech),
        country_version: session.country_version,
        player_country: Arc::clone(&cache.player_country),
        diplomacy_version: session.diplomacy_version,
        player_diplomacy: Arc::clone(&cache.player_diplomacy),
        events_version: session.events_version,
        player_events: Arc::clone(&cache.player_events),
        ping_nonce: session.ping_nonce,
        console_lines: Arc::clone(&cache.console_lines),
    }
}
