//! Runtime `.kurosave` integration and 8-Bloc Scenario Dossier builder (`T-22`, ADR-010).

use arc_swap::ArcSwap;
use kuro_core::{ConsoleLog, SimSessionState, WorldState};
use kuro_data::DataCatalog;
use kuro_map::{MapStaticData, MexicoInsetBounds};
use kuro_save::{
    build_save_preview, list_saves_in_dir, load_world_from_path, save_world_atomic, slot_path,
};
use kuro_types::{
    LocationId, NationId, SavePreviewView, ScenarioBlocView, SimSpeed, StateId, UiTab,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Resolves the live player saves directory (`<repo>/saves`, gitignored) without panicking.
pub(crate) fn default_saves_dir() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        let direct = cwd.join("saves");
        if cwd.join("data").is_dir() {
            return direct;
        }
        if let Some(parent) = cwd.parent() {
            if parent.join("data").is_dir() {
                return parent.join("saves");
            }
        }
    }
    PathBuf::from("saves")
}

/// Resolves the bloc key (`"northeast"`, `"central_highlands"`, ...) for any playable `NationId`.
pub(crate) fn player_bloc_key_for(catalog: &DataCatalog, nation: NationId) -> String {
    catalog
        .scenarios
        .first()
        .and_then(|sc| sc.factions.iter().find(|f| f.nation_id == nation))
        .map_or_else(|| "bloc_northeast".to_string(), |f| f.key.clone())
}

/// Lists all valid `.kurosave` previews in `dir` mapped to stable ABI [`SavePreviewView`]s.
pub(crate) fn list_save_views(dir: &Path) -> Vec<SavePreviewView> {
    list_saves_in_dir(dir)
        .into_iter()
        .map(|p| SavePreviewView {
            slot_name: p.slot_name,
            player_nation: p.player_nation,
            player_bloc_key: p.player_bloc_key,
            sim_date: p.sim_date,
            tick_count: p.tick_count,
            checksum_short: p.checksum_short,
            saved_unix_secs: p.saved_unix_secs,
            file_size_bytes: p.file_size_bytes,
        })
        .collect()
}

/// Applies `SetUiFocus` bounds normalization cleanly, returning whether presentation state changed.
pub(crate) fn apply_ui_focus(
    map: &MapStaticData,
    session: &mut SimSessionState,
    tab: UiTab,
    selected_location: Option<LocationId>,
    selected_state: Option<StateId>,
) -> bool {
    let total_locs = map.total_location_count();
    let mex_locs = map.location_count as usize;
    let state_count = map.state_count as usize;
    let normalized_loc = selected_location.filter(|loc| (loc.0 as usize) < total_locs);
    let resolved_state = match normalized_loc {
        Some(loc) if (loc.0 as usize) < mex_locs => selected_state
            .filter(|st| (st.0 as usize) < state_count)
            .or_else(|| map.loc_state.get(loc.0 as usize).copied()),
        Some(_) => None,
        None => selected_state.filter(|st| (st.0 as usize) < state_count),
    };
    let prev = (
        session.active_tab,
        session.selected_location,
        session.selected_state,
    );
    let next = (tab, normalized_loc, resolved_state);
    if prev == next {
        return false;
    }
    let sel_changed = session.selected_location != normalized_loc;
    session.active_tab = tab;
    session.selected_location = normalized_loc;
    session.selected_state = resolved_state;
    if sel_changed {
        session.lut_version = session.lut_version.saturating_add(1);
    }
    true
}

/// Hot-reloads `.ron` catalogs atomically via `ArcSwap` preserving previous catalog on parse error.
pub(crate) fn exec_reload_data(
    data_root: Option<&Path>,
    data_catalog: &mut Arc<DataCatalog>,
    catalog_slot: &Arc<ArcSwap<DataCatalog>>,
    world: &mut WorldState,
    session: &mut SimSessionState,
    console: &mut ConsoleLog,
) {
    let prev_gen = data_catalog.reload_generation;
    let reload_result = match data_root {
        Some(dir) => DataCatalog::try_load_reloaded_from(dir, prev_gen),
        None => DataCatalog::try_load_reloaded(prev_gen),
    };
    match reload_result {
        Ok(catalog) => {
            let next = Arc::new(catalog);
            let gen = next.reload_generation;
            catalog_slot.store(Arc::clone(&next));
            *data_catalog = next;
            world.mark_all_modifiers_dirty();
            session.lut_version = session.lut_version.saturating_add(1);
            session.labels_version = session.labels_version.saturating_add(1);
            console.push(format!("[kuro] data reloaded (gen {gen})"));
        }
        Err(err) => {
            console.push(format!("[kuro][error] data reload failed: {err}"));
        }
    }
}

/// Resets `world` and `session` cleanly for a fresh 8-Bloc campaign (`T-22`).
pub(crate) fn exec_new_campaign(
    map: &MapStaticData,
    catalog: &DataCatalog,
    player_nation: NationId,
    observe_mode: bool,
    world: &mut WorldState,
    session: &mut SimSessionState,
    console: &mut ConsoleLog,
) {
    *world = WorldState::new_from_scenario(map, catalog);
    let max_n = world.nations.len().saturating_sub(1) as u16;
    session.player_nation = NationId(player_nation.0.min(max_n));
    session.observe_mode = observe_mode;
    session.paused = true;
    session.speed = SimSpeed::Paused;
    session.selected_location = None;
    session.selected_state = None;
    session.selected_corps.clear();
    session.last_save_notice.clear();
    session.bump_all_versions();
    console.push(format!(
        "[kuro] new campaign started (nation={}, observe={})",
        session.player_nation.0, observe_mode
    ));
}

/// Executes an atomic `.kurosave` write for the current live world and records telemetry.
pub(crate) fn exec_save_game(
    saves_dir: Option<&Path>,
    slot_name: &str,
    world: &WorldState,
    catalog: &DataCatalog,
    session: &mut SimSessionState,
    console: &mut ConsoleLog,
) {
    let dir = saves_dir
        .map(Path::to_path_buf)
        .unwrap_or_else(default_saves_dir);
    let bloc_key = player_bloc_key_for(catalog, session.player_nation);
    let path = match slot_path(&dir, slot_name) {
        Ok(p) => p,
        Err(err) => {
            session.last_save_notice = format!("Save failed: {err}");
            console.push(format!("[kuro][error] save rejected: {err}"));
            return;
        }
    };
    let clean_slot = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(slot_name);
    let preview = build_save_preview(world, clean_slot, session.player_nation, &bloc_key);
    match save_world_atomic(&path, world, preview) {
        Ok(rep) => {
            session.last_save_notice = format!("Saved {clean_slot} ({} ms)", rep.elapsed_ms);
            console.push(format!(
                "[kuro] saved '{}' ({} KB in {} ms, chk={})",
                clean_slot,
                (rep.bytes_written / 1024).max(1),
                rep.elapsed_ms,
                rep.preview.checksum_short
            ));
        }
        Err(err) => {
            session.last_save_notice = format!("Save error: {err}");
            console.push(format!("[kuro][error] save failed: {err}"));
        }
    }
}

/// Loads a `.kurosave` slot, replacing `world` and restoring `player_nation` paused cleanly.
pub(crate) fn exec_load_game(
    saves_dir: Option<&Path>,
    slot_name: &str,
    world: &mut WorldState,
    session: &mut SimSessionState,
    console: &mut ConsoleLog,
) -> bool {
    let dir = saves_dir
        .map(Path::to_path_buf)
        .unwrap_or_else(default_saves_dir);
    let path = match slot_path(&dir, slot_name) {
        Ok(p) => p,
        Err(err) => {
            session.last_save_notice = format!("Load failed: {err}");
            console.push(format!("[kuro][error] load rejected: {err}"));
            return false;
        }
    };
    match load_world_from_path(&path) {
        Ok((preview, loaded_world)) => {
            let max_nation = loaded_world.nations.len().saturating_sub(1) as u16;
            *world = loaded_world;
            session.player_nation = NationId(preview.player_nation.min(max_nation));
            session.paused = true;
            session.speed = SimSpeed::Paused;
            session.selected_corps.clear();
            session.selected_location = None;
            session.selected_state = None;
            session.bump_all_versions();
            session.last_save_notice = format!("Loaded {}", preview.sim_date);
            console.push(format!(
                "[kuro] loaded '{}' ({}, chk={})",
                preview.slot_name, preview.sim_date, preview.checksum_short
            ));
            true
        }
        Err(err) => {
            session.last_save_notice = format!("Load error: {err}");
            console.push(format!("[kuro][error] load failed: {err}"));
            false
        }
    }
}

/// Runs the automatic annual `.kurosave` snapshot (`autosave.kurosave`) on Jan 1 when enabled.
pub(crate) fn maybe_annual_autosave(
    saves_dir: Option<&Path>,
    world: &WorldState,
    catalog: &DataCatalog,
    session: &mut SimSessionState,
    console: &mut ConsoleLog,
) {
    let Some(dir) = saves_dir else {
        return;
    };
    if world.tick_count > 0 && world.date.is_first_of_year() {
        exec_save_game(Some(dir), "autosave", world, catalog, session, console);
    }
}

/// Builds the 8 Mexican Regional Bloc Dossier summaries directly from `DataCatalog` + `MapStaticData`
/// so the Scenario Selection UI never hardcodes bloc stats, colors, or coordinates.
pub(crate) fn build_scenario_blocs(
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> Vec<ScenarioBlocView> {
    let Some(sc) = catalog.scenarios.first() else {
        return Vec::new();
    };
    let baseline = WorldState::new_from_scenario(map, catalog);
    let inset = map
        .world_overlay
        .as_ref()
        .map_or_else(MexicoInsetBounds::default, |ov| ov.mexico_inset);

    let mut out = Vec::with_capacity(sc.factions.len());
    for fac in &sc.factions {
        let nid = fac.nation_id;
        let mut state_count = 0u16;
        let mut population = 0i64;
        let mut mil_factories = 0u16;
        for s in 0..baseline.states.len() {
            if baseline.states.owner[s] == nid {
                state_count = state_count.saturating_add(1);
                population = population.saturating_add(baseline.states.population[s]);
                mil_factories = mil_factories.saturating_add(baseline.states.mil_factories[s]);
            }
        }
        let mut location_count = 0u16;
        for l in 0..baseline.locations.len() {
            if !baseline.locations.impassable[l] && baseline.locations.owner[l] == nid {
                location_count = location_count.saturating_add(1);
            }
        }
        let cap_loc = baseline
            .nations
            .capital_location
            .get(nid.0 as usize)
            .copied()
            .unwrap_or_default();
        let ci = cap_loc.0 as usize;
        let cap_key = map
            .loc_keys
            .get(ci)
            .cloned()
            .unwrap_or_else(|| format!("loc_{}", cap_loc.0));
        let u_bp = map.loc_centroid_u_bp.get(ci).copied().unwrap_or(5_000);
        let v_bp = map.loc_centroid_v_bp.get(ci).copied().unwrap_or(5_000);
        let lon_span = i64::from(inset.lon_max_x100) - i64::from(inset.lon_min_x100);
        let lat_span = i64::from(inset.lat_max_x100) - i64::from(inset.lat_min_x100);
        let lon_x100 = inset.lon_min_x100 + ((i64::from(u_bp) * lon_span) / 10_000) as i32;
        let lat_x100 = inset.lat_max_x100 - ((i64::from(v_bp) * lat_span) / 10_000) as i32;

        out.push(ScenarioBlocView {
            nation_id: nid.0,
            key: fac.key.clone(),
            trait_key: fac.trait_key.clone(),
            capital_loc: cap_loc.0,
            capital_key: cap_key,
            color_rgb: fac.color_rgb,
            state_count,
            location_count,
            population,
            mil_factories,
            starting_money: fac.starting_money,
            lon_x100,
            lat_x100,
        });
    }
    out
}
