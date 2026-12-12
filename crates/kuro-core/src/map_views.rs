//! 3-tier cached map label anchors and unified Mexico/Foreign location inspector payloads (`T-11`, `T-12`).

use crate::lut::{faction_color_rgb, faction_key, faction_trait_key};
use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::{MapStaticData, MexicoInsetBounds};
use kuro_types::{LocationId, MapLabelView, NationId, SelectedLocationView, StateId, TerrainId};

/// Curated 26 major sovereign nations shown at Tier 0 on the 3D Globe overview.
const MAJOR_WORLD_ISO_A3: &[&str] = &[
    "USA", "CAN", "BRA", "ARG", "COL", "PER", "GBR", "FRA", "ESP", "DEU", "ITA", "POL", "UKR",
    "RUS", "TUR", "EGY", "NGA", "ZAF", "SAU", "IRN", "IND", "CHN", "JPN", "IDN", "AUS", "ATA",
];

/// Builds 3-tier cached map label anchors (recomputed ONLY when `labels_version` changes, Vic3 DD #76):
/// - Tier 1: 8 Mexican Regional Blocs (always emitted; geographic coordinates converted from Mexico inset bounds)
/// - Tier 0: 26 curated major sovereign nations on the 3D Globe (when `world_overlay` is attached)
/// - Tier 2: 32 Mexican State capitals for deep close-up zoom (when `world_overlay` is attached)
pub fn build_map_labels(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> Vec<MapLabelView> {
    let inset_bounds = map
        .world_overlay
        .as_ref()
        .map_or_else(MexicoInsetBounds::default, |ov| ov.mexico_inset);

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

    let extra_cap = if map.world_overlay.is_some() {
        MAJOR_WORLD_ISO_A3.len() + (map.state_count as usize)
    } else {
        0
    };
    let mut labels = Vec::with_capacity(nation_count + extra_cap);

    // Tier 1: Mexican Regional Blocs.
    for n in 0..nation_count {
        if counts[n] == 0 {
            continue;
        }
        let nation = NationId(n as u16);
        let u_bp = (sum_u[n] / u64::from(counts[n])) as u32;
        let v_bp = (sum_v[n] / u64::from(counts[n])) as u32;
        let (lon_x100, lat_x100) = mexico_uv_bp_to_lon_lat_x100(u_bp, v_bp, inset_bounds);
        labels.push(MapLabelView {
            nation_id: nation,
            text_key: faction_key(catalog, nation),
            u_bp,
            v_bp,
            lon_x100,
            lat_x100,
            tier: 1,
            color_rgb: faction_color_rgb(catalog, nation),
            location_count: counts[n],
        });
    }

    if let Some(overlay) = &map.world_overlay {
        // Tier 0: Curated major world sovereign nations for 3D Globe overview.
        for country in &overlay.countries {
            if !MAJOR_WORLD_ISO_A3.contains(&country.iso_a3.as_str()) {
                continue;
            }
            let (u_bp, v_bp) =
                world_lon_lat_to_uv_bp(country.centroid_lon_x100, country.centroid_lat_x100);
            labels.push(MapLabelView {
                nation_id: NationId(country.id),
                text_key: country.key.clone(),
                u_bp,
                v_bp,
                lon_x100: country.centroid_lon_x100,
                lat_x100: country.centroid_lat_x100,
                tier: 0,
                color_rgb: country.color_rgb,
                location_count: world_area_label_weight(country.area_px),
            });
        }

        // Tier 2: All 32 Mexican States anchored on precomputed state centroids with Central Valley separation.
        for s in 0..(map.state_count as usize) {
            let text_key = map
                .state_keys
                .get(s)
                .cloned()
                .unwrap_or_else(|| format!("state_{s}"));
            let base_u = map.state_centroid_u_bp.get(s).copied().unwrap_or(5_000);
            let base_v = map.state_centroid_v_bp.get(s).copied().unwrap_or(5_000);
            let (du, dv) = central_valley_state_nudge_bp(&text_key);
            let u_bp = (base_u as i32 + du).clamp(0, 10_000) as u32;
            let v_bp = (base_v as i32 + dv).clamp(0, 10_000) as u32;
            let (lon_x100, lat_x100) = mexico_uv_bp_to_lon_lat_x100(u_bp, v_bp, inset_bounds);
            let owner = world.states.owner.get(s).copied().unwrap_or(NationId(0));
            labels.push(MapLabelView {
                nation_id: owner,
                text_key,
                u_bp,
                v_bp,
                lon_x100,
                lat_x100,
                tier: 2,
                color_rgb: faction_color_rgb(catalog, owner),
                location_count: 1,
            });
        }
    }

    labels
}

/// Builds the Inspector view payload for the currently selected location (`0..83` Mexico or `84..279` Foreign).
pub fn build_selected_location_view(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    loc: LocationId,
) -> Option<SelectedLocationView> {
    let idx = loc.0 as usize;
    if idx < world.locations.len() {
        let state_id = world.locations.state_id[idx];
        let s_idx = (state_id.0 as usize).min(world.states.len().saturating_sub(1));
        let owner_nation = world.locations.owner[idx];
        let terrain_id = map.loc_terrain.get(idx).copied().unwrap_or(TerrainId(0));
        let (terrain_key, defense_bonus_bp, _) = lookup_terrain(catalog, terrain_id);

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

        return Some(SelectedLocationView {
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
            is_foreign: false,
            iso_a3: "MEX".to_string(),
            continent_key: "continent_north_america".to_string(),
        });
    }

    let country = map.world_country(loc)?;
    let terrain_id = TerrainId(country.terrain_id);
    let (terrain_key, defense_bonus_bp, impassable) = lookup_terrain(catalog, terrain_id);
    let (control_bp, supply_bp) = if impassable { (0, 0) } else { (10_000, 10_000) };

    Some(SelectedLocationView {
        location_id: loc,
        location_key: country.key.clone(),
        state_id: StateId(0),
        state_key: country.continent_key.clone(),
        terrain_id,
        terrain_key,
        defense_bonus_bp,
        is_state_capital: false,
        impassable,
        owner_nation: NationId(country.id),
        owner_key: country.key.clone(),
        owner_trait_key: "ui_diplomatic_tier_simple".to_string(),
        owner_color_rgb: country.color_rgb,
        control_bp,
        supply_bp,
        is_foreign: true,
        iso_a3: country.iso_a3.clone(),
        continent_key: country.continent_key.clone(),
    })
}

fn lookup_terrain(catalog: &DataCatalog, terrain_id: TerrainId) -> (String, i32, bool) {
    catalog
        .terrains
        .iter()
        .find(|t| t.id == terrain_id)
        .map_or_else(
            || ("terrain_plains".to_string(), 0, false),
            |t| {
                (
                    format!("terrain_{}", t.key),
                    t.defense_bonus_bp,
                    t.impassable,
                )
            },
        )
}

/// Deterministic UV basis-point separation nudge for dense Central Valley / Bajio Tier-2 labels (`R2-07`).
#[inline]
pub(crate) const fn central_valley_state_nudge_bp(state_key: &str) -> (i32, i32) {
    match state_key.as_bytes() {
        b"state_edomex" => (-110, -110),
        b"state_morelos" => (0, 140),
        b"state_tlaxcala" => (70, -190),
        b"state_queretaro" => (40, -90),
        b"state_guanajuato" => (-70, 0),
        _ => (0, 0),
    }
}

#[inline]
pub(crate) fn mexico_uv_bp_to_lon_lat_x100(
    u_bp: u32,
    v_bp: u32,
    bounds: MexicoInsetBounds,
) -> (i32, i32) {
    let lon_span = i64::from(bounds.lon_max_x100) - i64::from(bounds.lon_min_x100);
    let lat_span = i64::from(bounds.lat_max_x100) - i64::from(bounds.lat_min_x100);
    let lon = i64::from(bounds.lon_min_x100) + (i64::from(u_bp) * lon_span) / 10_000;
    let lat = i64::from(bounds.lat_max_x100) - (i64::from(v_bp) * lat_span) / 10_000;
    (lon as i32, lat as i32)
}

#[inline]
pub(crate) fn world_lon_lat_to_uv_bp(lon_x100: i32, lat_x100: i32) -> (u32, u32) {
    let u = (((i64::from(lon_x100) + 18_000) * 10_000) / 36_000).clamp(0, 10_000) as u32;
    let v = (((9_000 - i64::from(lat_x100)) * 10_000) / 18_000).clamp(0, 10_000) as u32;
    (u, v)
}

#[inline]
pub(crate) const fn world_area_label_weight(area_px: u32) -> u32 {
    if area_px >= 200_000 {
        22
    } else if area_px >= 100_000 {
        18
    } else if area_px >= 30_000 {
        14
    } else if area_px >= 10_000 {
        10
    } else {
        6
    }
}
