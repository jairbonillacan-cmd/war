//! GPU 3-row Color LUT builder, cached map label centroids, and location inspector payloads (`T-11`, `T-12`).

use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{LocationId, MapLabelView, MapMode, NationId, SelectedLocationView, TerrainId};

/// Builds the 3-row RGBA8 `Color LUT` (`N x 3`) following Imperator/Intel indirection (ADR-004):
/// - Row 0: Primary color (Political 8 Blocs / Terrain Biomes / Supply gradient)
/// - Row 1: Secondary military controller color (occupation stripes)
/// - Row 2: Highlight mask (`R` = selected, `G` = hovered, `B` = same State as selected, `A` = impassable mask)
pub fn build_color_lut_rgba8(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    map_mode: MapMode,
    selected_loc: Option<LocationId>,
    hovered_loc: Option<LocationId>,
) -> Vec<u8> {
    let n = world.locations.len();
    let mut lut = vec![0u8; n * 3 * 4];
    let selected_state =
        selected_loc.and_then(|loc| world.locations.state_id.get(loc.0 as usize).copied());

    for i in 0..n {
        let loc_id = LocationId(i as u32);
        let impassable = map.graph.is_node_impassable(loc_id);
        let owner = world.locations.owner[i];
        let controller = world.locations.controller[i];
        let terrain = map.loc_terrain.get(i).copied().unwrap_or(TerrainId(0));

        let mut primary_rgb = match map_mode {
            MapMode::Political => faction_color_rgb(catalog, owner),
            MapMode::Terrain => terrain_color_rgb(terrain),
            MapMode::Supply => {
                if impassable {
                    [72, 76, 86]
                } else {
                    supply_color_rgb(world.locations.supply_bp[i])
                }
            }
        };

        // EU5 / ADR-003 rule: impassable Sierra Madre ridges inherit darkened surrounding owner color in Political mode.
        if impassable && map_mode == MapMode::Political {
            primary_rgb = [
                (u16::from(primary_rgb[0]) * 68 / 100) as u8,
                (u16::from(primary_rgb[1]) * 68 / 100) as u8,
                (u16::from(primary_rgb[2]) * 68 / 100) as u8,
            ];
        }

        let ctrl_rgb = faction_color_rgb(catalog, controller);

        let p0 = i * 4;
        lut[p0] = primary_rgb[0];
        lut[p0 + 1] = primary_rgb[1];
        lut[p0 + 2] = primary_rgb[2];
        lut[p0 + 3] = 255;

        let p1 = (n + i) * 4;
        lut[p1] = ctrl_rgb[0];
        lut[p1 + 1] = ctrl_rgb[1];
        lut[p1 + 2] = ctrl_rgb[2];
        lut[p1 + 3] = 255;

        let is_selected = selected_loc == Some(loc_id);
        let is_hovered = hovered_loc == Some(loc_id);
        let same_state = selected_state.is_some()
            && !is_selected
            && world.locations.state_id.get(i).copied() == selected_state;

        let p2 = (2 * n + i) * 4;
        lut[p2] = if is_selected { 255 } else { 0 };
        lut[p2 + 1] = if is_hovered { 255 } else { 0 };
        lut[p2 + 2] = if same_state { 160 } else { 0 };
        lut[p2 + 3] = if impassable { 255 } else { 0 };
    }
    lut
}

/// Builds cached faction map label anchors (recomputed ONLY when `labels_version` changes, Vic3 DD #76).
pub fn build_map_labels(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> Vec<MapLabelView> {
    let nation_count = world.nations.len();
    let mut sum_u = vec![0u64; nation_count];
    let mut sum_v = vec![0u64; nation_count];
    let mut counts = vec![0u32; nation_count];

    for (i, owner) in world.locations.owner.iter().enumerate() {
        let loc_id = LocationId(i as u32);
        if map.graph.is_node_impassable(loc_id) {
            continue;
        }
        let owner_idx = owner.0 as usize;
        if owner_idx >= nation_count {
            continue;
        }
        let u = map.loc_centroid_u_bp.get(i).copied().unwrap_or(5_000);
        let v = map.loc_centroid_v_bp.get(i).copied().unwrap_or(5_000);
        sum_u[owner_idx] = sum_u[owner_idx].saturating_add(u64::from(u));
        sum_v[owner_idx] = sum_v[owner_idx].saturating_add(u64::from(v));
        counts[owner_idx] = counts[owner_idx].saturating_add(1);
    }

    let mut labels = Vec::with_capacity(nation_count);
    for n in 0..nation_count {
        if counts[n] == 0 {
            continue;
        }
        let nation = NationId(n as u16);
        let u_bp = (sum_u[n] / u64::from(counts[n])) as u32;
        let v_bp = (sum_v[n] / u64::from(counts[n])) as u32;
        labels.push(MapLabelView {
            nation_id: nation,
            text_key: faction_key(catalog, nation),
            u_bp,
            v_bp,
            color_rgb: faction_color_rgb(catalog, nation),
            location_count: counts[n],
        });
    }
    labels
}

/// Builds the Inspector view payload for the currently selected location (`T-12`).
pub fn build_selected_location_view(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    loc: LocationId,
) -> Option<SelectedLocationView> {
    let idx = loc.0 as usize;
    if idx >= world.locations.len() {
        return None;
    }
    let state_id = world.locations.state_id[idx];
    let s_idx = (state_id.0 as usize).min(world.states.len().saturating_sub(1));
    let owner_nation = world.locations.owner[idx];
    let terrain_id = map.loc_terrain.get(idx).copied().unwrap_or(TerrainId(0));

    let (terrain_key, defense_bonus_bp) = catalog
        .terrains
        .iter()
        .find(|t| t.id == terrain_id)
        .map_or_else(
            || ("terrain_plains".to_string(), 0),
            |t| (format!("terrain_{}", t.key), t.defense_bonus_bp),
        );

    let location_key = map
        .loc_keys
        .get(idx)
        .cloned()
        .unwrap_or_else(|| format!("loc_{idx}"));
    let state_key = map
        .state_keys
        .get(s_idx)
        .cloned()
        .unwrap_or_else(|| format!("state_{s_idx}"));

    Some(SelectedLocationView {
        location_id: loc,
        location_key,
        state_id,
        state_key,
        terrain_id,
        terrain_key,
        defense_bonus_bp,
        is_state_capital: map.loc_is_capital.get(idx).copied().unwrap_or(false),
        impassable: map.graph.is_node_impassable(loc),
        owner_nation,
        owner_key: faction_key(catalog, owner_nation),
        owner_trait_key: faction_trait_key(catalog, owner_nation),
        owner_color_rgb: faction_color_rgb(catalog, owner_nation),
        control_bp: world.states.control_bp[s_idx],
        supply_bp: world.locations.supply_bp[idx],
    })
}

pub fn faction_color_rgb(catalog: &DataCatalog, nation: NationId) -> [u8; 3] {
    if let Some(scen) = catalog.scenarios.first() {
        if let Some(f) = scen.factions.iter().find(|f| f.nation_id == nation) {
            return f.color_rgb;
        }
    }
    match nation.0 % 8 {
        0 => [186, 74, 62],  // Northeast
        1 => [46, 125, 92],  // Central Highlands
        2 => [56, 114, 170], // Gulf and South
        3 => [198, 146, 58], // North
        4 => [138, 86, 168], // West
        5 => [72, 158, 152], // Bajio
        6 => [182, 108, 66], // Northwest
        _ => [94, 154, 78],  // Yucatan Peninsula
    }
}

fn faction_key(catalog: &DataCatalog, nation: NationId) -> String {
    if let Some(scen) = catalog.scenarios.first() {
        if let Some(f) = scen.factions.iter().find(|f| f.nation_id == nation) {
            return f.key.clone();
        }
    }
    format!("bloc_{}", nation.0)
}

fn faction_trait_key(catalog: &DataCatalog, nation: NationId) -> String {
    if let Some(scen) = catalog.scenarios.first() {
        if let Some(f) = scen.factions.iter().find(|f| f.nation_id == nation) {
            return f.trait_key.clone();
        }
    }
    format!("trait_{}", nation.0)
}

const fn terrain_color_rgb(terrain: TerrainId) -> [u8; 3] {
    match terrain.0 {
        0 => [188, 198, 132], // Plains (warm arid/grassland)
        1 => [176, 152, 108], // Hills (ochre highlands)
        2 => [78, 132, 82],   // Forest (temperate pine/oak)
        3 => [38, 106, 68],   // Jungle (tropical rainforest)
        4 => [178, 166, 158], // Urban (stone metropolis)
        5 => [132, 118, 108], // Mountain (Sierra rock)
        _ => [82, 76, 78],    // Impassable Ridge (dark granite peaks)
    }
}

const fn supply_color_rgb(supply_bp: u16) -> [u8; 3] {
    if supply_bp >= 9_200 {
        [48, 176, 98] // Abundant capital/rail supply
    } else if supply_bp >= 8_200 {
        [114, 186, 84] // Good supply
    } else if supply_bp >= 7_200 {
        [214, 178, 66] // Moderate supply
    } else if supply_bp >= 5_800 {
        [216, 122, 54] // Strained supply
    } else {
        [192, 62, 56] // Critical supply
    }
}
