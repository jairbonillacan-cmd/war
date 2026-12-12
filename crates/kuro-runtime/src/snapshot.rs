//! Cached `FrameSnapshot` builder avoiding redundant LUT, label, console, and BLAKE3 work.

use kuro_core::{
    build_color_lut_rgba8, build_map_labels, build_selected_location_view, ConsoleLog,
    SimSessionState, WorldState,
};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{FrameSnapshot, MapLabelView};
use std::sync::Arc;

/// Worker-local cache eliminating per-snapshot LUT allocations, label rebuilds,
/// console clones, and BLAKE3 hashing unless their version counters changed.
pub(crate) struct SnapshotCache {
    lut_version: u64,
    map_lut: Arc<Vec<u8>>,
    labels_version: u64,
    map_labels: Arc<Vec<MapLabelView>>,
    console_version: u64,
    console_lines: Arc<Vec<String>>,
    checksum_short: String,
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
        date_text: world.date.to_string(),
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
        ping_nonce: session.ping_nonce,
        console_lines: Arc::clone(&cache.console_lines),
    }
}
