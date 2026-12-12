//! Cached `FrameSnapshot` builder avoiding redundant LUT, label, corps, console, and BLAKE3 work.

use kuro_core::{
    build_color_lut_rgba8, build_corps_views, build_map_labels, build_selected_location_view,
    ConsoleLog, SimSessionState, WorldState,
};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{CorpsId, CorpsSnapshotView, FrameSnapshot, MapLabelView, SimDate};
use std::fmt::Write;
use std::sync::Arc;

/// Worker-local cache eliminating per-snapshot LUT allocations, label/corps rebuilds,
/// console clones, date formatting, and BLAKE3 hashing unless their version counters changed.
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
    console_version: u64,
    console_lines: Arc<Vec<String>>,
    checksum_short: String,
}

fn format_date_exact(date: SimDate) -> String {
    let mut s = String::with_capacity(10);
    let _ = write!(&mut s, "{date}");
    s
}

impl SnapshotCache {
    pub(crate) fn new(
        world: &WorldState,
        map: &MapStaticData,
        catalog: &DataCatalog,
        session: &SimSessionState,
        console: &ConsoleLog,
    ) -> Self {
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
            console_version: console.version(),
            console_lines: Arc::new(console.to_vec()),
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
    if cache.console_version != console.version() {
        cache.console_lines = Arc::new(console.to_vec());
        cache.console_version = console.version();
    }

    let selected_location_view = session
        .selected_location
        .and_then(|loc| build_selected_location_view(world, map, catalog, loc));

    FrameSnapshot {
        snapshot_version: session.snapshot_version,
        location_count: map.total_location_count() as u32,
        date: world.date,
        date_text: cache.date_text.clone(),
        tick_count: world.tick_count,
        paused: session.paused,
        speed: session.speed,
        observe_mode: session.observe_mode,
        map_mode: session.map_mode,
        last_tick_us: session.last_tick_us,
        checksum_short: cache.checksum_short.clone(),
        lut_version: session.lut_version,
        map_lut: Arc::clone(&cache.map_lut),
        labels_version: session.labels_version,
        map_labels: Arc::clone(&cache.map_labels),
        player_money: world.player_money(),
        player_material: world.player_material(),
        player_manpower: world.player_manpower(),
        player_stability: world.player_stability_pct(),
        player_political_power: world.player_political_power(),
        active_tab: session.active_tab,
        hovered_location: session.hovered_location,
        selected_location: session.selected_location,
        selected_state: session.selected_state,
        selected_location_view,
        corps_version: session.corps_version,
        corps: Arc::clone(&cache.corps),
        selected_corps: Arc::clone(&cache.selected_corps),
        ping_nonce: session.ping_nonce,
        console_lines: Arc::clone(&cache.console_lines),
    }
}
