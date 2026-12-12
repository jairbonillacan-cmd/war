//! GPU 3-row Color LUT builder and palette lookup helpers (`T-11`, `T-12`).

pub use crate::map_views::{build_map_labels, build_selected_location_view};

use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{LocationId, MapMode, NationId, TerrainId};

/// Neutral muted slate used for foreign nations in Map Mode 3 (Supply) so Mexico's active supply pops.
const FOREIGN_SUPPLY_SLATE_RGB: [u8; 3] = [66, 78, 94];

/// Muted polar ice tint used for Antarctica (`terrain_id == 6`) in Map Mode 2 (Terrain).
const ANTARCTICA_TERRAIN_ICE_RGB: [u8; 3] = [204, 214, 224];

/// Builds the unified 3-row RGBA8 `Color LUT` (`total_n x 3`) following Imperator/Intel indirection (ADR-004):
/// - Columns `0..mexico_count`: high-detail Mexican locations (84)
/// - Columns `mexico_count..total_n`: foreign Simple World nations (196 -> 280 total when `world_overlay` loaded)
/// - Row 0: Primary color (Political / Terrain / Supply), `A = 255`
/// - Row 1: Military occupation stripe color — `A = 255` ONLY for Mexican `Political && !impassable && controller != owner`;
///   otherwise `A = 0` and `RGB = Row 0 RGB` (foreign countries are never occupation-striped)
/// - Row 2: Highlight mask (`R` = selected, `G` = hovered, `B` = same State as selected, `A` = impassable mask; binary `0`/`255`)
pub fn build_color_lut_rgba8(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    map_mode: MapMode,
    selected_loc: Option<LocationId>,
    hovered_loc: Option<LocationId>,
) -> Vec<u8> {
    let mex_n = world.locations.len();
    let countries = map
        .world_overlay
        .as_ref()
        .map_or(&[][..], |ov| ov.countries.as_slice());
    let total_n = mex_n.saturating_add(countries.len());
    let mut lut = vec![0u8; total_n * 3 * 4];
    let selected_state =
        selected_loc.and_then(|loc| world.locations.state_id.get(loc.0 as usize).copied());

    for i in 0..mex_n {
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

        let show_occupation = map_mode == MapMode::Political && !impassable && controller != owner;
        let ctrl_rgb = if show_occupation {
            faction_color_rgb(catalog, controller)
        } else {
            primary_rgb
        };

        let is_selected = selected_loc == Some(loc_id);
        let is_hovered = hovered_loc == Some(loc_id);
        let same_state = selected_state.is_some()
            && !is_selected
            && world.locations.state_id.get(i).copied() == selected_state;

        write_lut_column(
            &mut lut,
            total_n,
            i,
            primary_rgb,
            ctrl_rgb,
            show_occupation,
            is_selected,
            is_hovered,
            same_state,
            impassable,
        );
    }

    for (c_idx, country) in countries.iter().enumerate() {
        let col = mex_n + c_idx;
        let loc_id = LocationId(u32::from(country.id));
        let is_impassable = country.terrain_id == 6;

        let primary_rgb = match map_mode {
            MapMode::Political => country.color_rgb,
            MapMode::Terrain => {
                if is_impassable {
                    ANTARCTICA_TERRAIN_ICE_RGB
                } else {
                    terrain_color_rgb(TerrainId(country.terrain_id))
                }
            }
            MapMode::Supply => FOREIGN_SUPPLY_SLATE_RGB,
        };

        write_lut_column(
            &mut lut,
            total_n,
            col,
            primary_rgb,
            primary_rgb,
            false,
            selected_loc == Some(loc_id),
            hovered_loc == Some(loc_id),
            false,
            is_impassable,
        );
    }

    lut
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn write_lut_column(
    lut: &mut [u8],
    total_n: usize,
    col: usize,
    row0_rgb: [u8; 3],
    row1_rgb: [u8; 3],
    row1_occupied: bool,
    is_selected: bool,
    is_hovered: bool,
    same_state: bool,
    impassable: bool,
) {
    let p0 = col * 4;
    lut[p0] = row0_rgb[0];
    lut[p0 + 1] = row0_rgb[1];
    lut[p0 + 2] = row0_rgb[2];
    lut[p0 + 3] = 255;

    let p1 = (total_n + col) * 4;
    lut[p1] = row1_rgb[0];
    lut[p1 + 1] = row1_rgb[1];
    lut[p1 + 2] = row1_rgb[2];
    lut[p1 + 3] = if row1_occupied { 255 } else { 0 };

    let p2 = (2 * total_n + col) * 4;
    lut[p2] = if is_selected { 255 } else { 0 };
    lut[p2 + 1] = if is_hovered { 255 } else { 0 };
    lut[p2 + 2] = if same_state { 255 } else { 0 };
    lut[p2 + 3] = if impassable { 255 } else { 0 };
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

pub(crate) fn faction_key(catalog: &DataCatalog, nation: NationId) -> String {
    if let Some(scen) = catalog.scenarios.first() {
        if let Some(f) = scen.factions.iter().find(|f| f.nation_id == nation) {
            return f.key.clone();
        }
    }
    format!("bloc_{}", nation.0)
}

pub(crate) fn faction_trait_key(catalog: &DataCatalog, nation: NationId) -> String {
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
