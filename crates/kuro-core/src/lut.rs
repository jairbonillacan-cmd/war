//! GPU 3-row Color LUT builder and palette lookup helpers (`T-11`, `T-12`).

pub use crate::map_views::{build_map_labels, build_selected_location_view};

use crate::WorldState;
use kuro_data::{DataCatalog, ScenarioFactionDef};
use kuro_map::{MapStaticData, BIT_IMPASSABLE};
use kuro_types::{LocationId, MapMode, NationId, TerrainId};

/// Neutral muted slate used for foreign nations in Map Mode 3 (Supply) so Mexico's active supply pops.
const FOREIGN_SUPPLY_SLATE_RGB: [u8; 3] = [66, 78, 94];

/// Muted polar ice tint used for foreign impassable polar nations (e.g. Antarctica) in Map Mode 2 (Terrain).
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
    let row_bytes = total_n * 4;
    let mut lut = vec![0u8; row_bytes * 3];
    let (row0, rest) = lut.split_at_mut(row_bytes);
    let (row1, row2) = rest.split_at_mut(row_bytes);
    let r0_px = row0.as_chunks_mut::<4>().0;
    let r1_px = row1.as_chunks_mut::<4>().0;
    let r2_px = row2.as_chunks_mut::<4>().0;

    let selected_state =
        selected_loc.and_then(|loc| world.locations.state_id.get(loc.0 as usize).copied());
    let factions: &[ScenarioFactionDef] = catalog
        .scenarios
        .first()
        .map_or(&[][..], |s| s.factions.as_slice());
    let node_flags = map.graph.node_flags.as_slice();
    let loc_owner = world.locations.owner.as_slice();
    let loc_controller = world.locations.controller.as_slice();
    let loc_state = world.locations.state_id.as_slice();
    let loc_supply = world.locations.supply_bp.as_slice();
    let loc_terrain = map.loc_terrain.as_slice();

    for i in 0..mex_n {
        let loc_id = LocationId(i as u32);
        let impassable = node_flags
            .get(i)
            .is_some_and(|&flags| (flags & BIT_IMPASSABLE) != 0);
        let owner = loc_owner[i];
        let controller = loc_controller[i];

        let mut primary_rgb = match map_mode {
            MapMode::Political => faction_color_from_slice(factions, owner),
            MapMode::Terrain => {
                terrain_color_rgb(loc_terrain.get(i).copied().unwrap_or(TerrainId(0)))
            }
            MapMode::Supply => {
                if impassable {
                    [72, 76, 86]
                } else {
                    supply_color_rgb(loc_supply[i])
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
            faction_color_from_slice(factions, controller)
        } else {
            primary_rgb
        };

        r0_px[i] = [primary_rgb[0], primary_rgb[1], primary_rgb[2], 255];
        r1_px[i] = [
            ctrl_rgb[0],
            ctrl_rgb[1],
            ctrl_rgb[2],
            if show_occupation { 255 } else { 0 },
        ];

        let is_selected = selected_loc == Some(loc_id);
        let is_hovered = hovered_loc == Some(loc_id);
        let same_state =
            selected_state.is_some() && !is_selected && Some(loc_state[i]) == selected_state;
        if is_selected || is_hovered || same_state || impassable {
            r2_px[i] = [
                if is_selected { 255 } else { 0 },
                if is_hovered { 255 } else { 0 },
                if same_state { 255 } else { 0 },
                if impassable { 255 } else { 0 },
            ];
        }
    }

    if !countries.is_empty() {
        let foreign_r0 = &mut r0_px[mex_n..total_n];
        let foreign_r1 = &mut r1_px[mex_n..total_n];
        let foreign_r2 = &mut r2_px[mex_n..total_n];

        match map_mode {
            MapMode::Political => {
                for (c_idx, country) in countries.iter().enumerate() {
                    let rgb = country.color_rgb;
                    foreign_r0[c_idx] = [rgb[0], rgb[1], rgb[2], 255];
                    foreign_r1[c_idx] = [rgb[0], rgb[1], rgb[2], 0];
                }
            }
            MapMode::Terrain => {
                let impassable_mask = build_impassable_terrain_bitset(catalog);
                for (c_idx, country) in countries.iter().enumerate() {
                    let tid = country.terrain_id;
                    let is_impassable =
                        (impassable_mask[(tid >> 6) as usize] & (1u64 << (tid & 63))) != 0;
                    let rgb = if is_impassable {
                        ANTARCTICA_TERRAIN_ICE_RGB
                    } else {
                        terrain_color_rgb(TerrainId(tid))
                    };
                    foreign_r0[c_idx] = [rgb[0], rgb[1], rgb[2], 255];
                    foreign_r1[c_idx] = [rgb[0], rgb[1], rgb[2], 0];
                }
            }
            MapMode::Supply => {
                let r0_val = [
                    FOREIGN_SUPPLY_SLATE_RGB[0],
                    FOREIGN_SUPPLY_SLATE_RGB[1],
                    FOREIGN_SUPPLY_SLATE_RGB[2],
                    255,
                ];
                let r1_val = [
                    FOREIGN_SUPPLY_SLATE_RGB[0],
                    FOREIGN_SUPPLY_SLATE_RGB[1],
                    FOREIGN_SUPPLY_SLATE_RGB[2],
                    0,
                ];
                foreign_r0.fill(r0_val);
                foreign_r1.fill(r1_val);
            }
        }

        // Keep Row 2 A = 0 for foreign polar ice so Sierra Madre ridge hachures do not spiral into the South Pole.
        if let Some(sel) = selected_loc {
            if let Some(c_idx) = foreign_col_index(countries, mex_n, sel) {
                foreign_r2[c_idx][0] = 255;
            }
        }
        if let Some(hov) = hovered_loc {
            if let Some(c_idx) = foreign_col_index(countries, mex_n, hov) {
                foreign_r2[c_idx][1] = 255;
            }
        }
    }

    lut
}

#[inline]
fn foreign_col_index(
    countries: &[kuro_map::WorldCountryMeta],
    mex_n: usize,
    loc: LocationId,
) -> Option<usize> {
    let raw = loc.0 as usize;
    if let Some(rel) = raw.checked_sub(mex_n) {
        if let Some(c) = countries.get(rel) {
            if u32::from(c.id) == loc.0 {
                return Some(rel);
            }
        }
    }
    countries.iter().position(|c| u32::from(c.id) == loc.0)
}

#[inline]
fn build_impassable_terrain_bitset(catalog: &DataCatalog) -> [u64; 4] {
    let mut mask = [0u64; 4];
    for t in &catalog.terrains {
        if t.impassable {
            let id = t.id.0;
            mask[(id >> 6) as usize] |= 1u64 << (id & 63);
        }
    }
    mask
}

#[inline]
fn find_faction(catalog: &DataCatalog, nation: NationId) -> Option<&ScenarioFactionDef> {
    let factions = catalog.scenarios.first()?.factions.as_slice();
    find_faction_in_slice(factions, nation)
}

#[inline]
fn find_faction_in_slice(
    factions: &[ScenarioFactionDef],
    nation: NationId,
) -> Option<&ScenarioFactionDef> {
    if let Some(f) = factions.get(nation.0 as usize) {
        if f.nation_id == nation {
            return Some(f);
        }
    }
    factions.iter().find(|f| f.nation_id == nation)
}

#[inline]
fn faction_color_from_slice(factions: &[ScenarioFactionDef], nation: NationId) -> [u8; 3] {
    if let Some(f) = find_faction_in_slice(factions, nation) {
        return f.color_rgb;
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

pub fn faction_color_rgb(catalog: &DataCatalog, nation: NationId) -> [u8; 3] {
    let factions = catalog
        .scenarios
        .first()
        .map_or(&[][..], |s| s.factions.as_slice());
    faction_color_from_slice(factions, nation)
}

pub(crate) fn faction_key(catalog: &DataCatalog, nation: NationId) -> String {
    if let Some(f) = find_faction(catalog, nation) {
        return f.key.clone();
    }
    format!("bloc_{}", nation.0)
}

pub(crate) fn faction_trait_key(catalog: &DataCatalog, nation: NationId) -> String {
    if let Some(f) = find_faction(catalog, nation) {
        return f.trait_key.clone();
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

/// CVD-safe Brand Kit supply ramp (`design/brand-kit/tokens.json` `map_modes.supply.stops`).
const fn supply_color_rgb(supply_bp: u16) -> [u8; 3] {
    if supply_bp >= 9_200 {
        [59, 142, 196] // #3B8EC4 Optimal Hub / Rail Steel-Blue
    } else if supply_bp >= 7_500 {
        [61, 184, 122] // #3DB87A Adequate Emerald
    } else if supply_bp >= 5_000 {
        [224, 163, 54] // #E0A336 Strained Bright Amber
    } else if supply_bp >= 2_500 {
        [209, 96, 46] // #D1602E Severe Deficit Rust Orange
    } else {
        [184, 50, 46] // #B8322E Encircled / Starving Dark Crimson
    }
}
