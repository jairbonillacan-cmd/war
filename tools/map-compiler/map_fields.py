"""Derived raster fields for the Mexico map compiler: elevation heightmap and border SDF."""

from __future__ import annotations

import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter

from map_inputs import NO_LOCATION_ID

# Impassable ridge relief: a per-ridge gaussian dome instead of a hard step on the carved mask,
# so ridges span many quads of the 256x166 render mesh instead of forming 2-quad spikes.
IMPASSABLE_PEAK = 0.18
IMPASSABLE_SIGMA_PX = 8.0


def build_heightmap(state_raster: np.ndarray, loc_raster: np.ndarray, cfg: dict) -> np.ndarray:
    """Builds a smooth, realistic 16-bit Mexican elevation heightmap (0=ocean, 1..65535=land)."""
    h, w = state_raster.shape
    scale = w / 1024.0
    land = state_raster != 255
    coast_dist = distance_transform_edt(land)

    # Coordinate grid in lon/lat
    u = np.linspace(0.0, 1.0, w, dtype=np.float64)
    v = np.linspace(0.0, 1.0, h, dtype=np.float64)
    lon = cfg["lon_min"] + u[None, :] * (cfg["lon_max"] - cfg["lon_min"])
    lat = cfg["lat_max"] - v[:, None] * (cfg["lat_max"] - cfg["lat_min"])

    def ridge_dist_sq(x1, y1, x2, y2):
        px = lon - x1
        py = lat - y1
        dx = x2 - x1
        dy = y2 - y1
        t = np.clip((px * dx + py * dy) / (dx * dx + dy * dy + 1e-9), 0.0, 1.0)
        cx = x1 + t * dx
        cy = y1 + t * dy
        return (lon - cx) ** 2 + (lat - cy) ** 2

    elev = np.zeros((h, w), dtype=np.float64)
    # Gentle coastal rise from sea level
    elev += np.clip(coast_dist / (12.0 * scale), 0.0, 1.0) * 0.14

    # Major Mexican topographic features (normalized ~0.0..1.0):
    # 1. Sierra Madre Occidental (Chihuahua/Sonora -> Durango -> Nayarit)
    elev += 0.56 * np.exp(-ridge_dist_sq(-108.4, 30.2, -105.0, 21.8) / (0.85 ** 2))
    # 2. Sierra Madre Oriental (Coahuila/Nuevo Leon -> SLP -> Hidalgo/Puebla)
    elev += 0.48 * np.exp(-ridge_dist_sq(-100.8, 26.2, -97.9, 19.6) / (0.72 ** 2))
    # 3. Trans-Mexican Volcanic Belt (Colima -> Michoacan -> CDMX -> Pico de Orizaba)
    elev += 0.62 * np.exp(-ridge_dist_sq(-103.7, 19.4, -97.1, 19.0) / (0.70 ** 2))
    # 4. Central Altiplano Plateau (Zacatecas / Durango / Guanajuato / CDMX)
    elev += 0.30 * np.exp(
        -(((lon + 101.6) / 3.4) ** 2 + ((lat - 22.0) / 3.3) ** 2)
    )
    # 5. Sierra Madre del Sur (Guerrero -> Oaxaca)
    elev += 0.50 * np.exp(-ridge_dist_sq(-101.4, 18.0, -96.0, 16.5) / (0.70 ** 2))
    # 6. Chiapas Highlands
    elev += 0.42 * np.exp(-ridge_dist_sq(-93.2, 16.9, -91.8, 15.5) / (0.55 ** 2))
    # 7. Baja California Peninsular Ranges (Sierra de San Pedro Martir / Sierra de la Giganta)
    elev += 0.36 * np.exp(-ridge_dist_sq(-115.6, 31.3, -110.4, 24.4) / (0.45 ** 2))

    # Smooth gaussian dome over each carved impassable ridge (ocean NO_LOCATION_ID excluded)
    impass_base = len(cfg["locations"])
    impass_mask = (loc_raster >= impass_base) & (loc_raster != NO_LOCATION_ID)
    for imp_id in np.unique(loc_raster[impass_mask]).tolist():
        dome = gaussian_filter(
            (loc_raster == imp_id).astype(np.float64), sigma=IMPASSABLE_SIGMA_PX * scale
        )
        max_dome = float(np.max(dome))
        if max_dome > 0.0:
            elev += IMPASSABLE_PEAK * (dome / max_dome)

    # Deterministic multi-octave smooth noise for organic 3D topography
    rng = np.random.default_rng(19002100)
    n1 = gaussian_filter(rng.standard_normal((h, w)), sigma=14.0 * scale)
    n2 = gaussian_filter(rng.standard_normal((h, w)), sigma=5.0 * scale)
    n3 = gaussian_filter(rng.standard_normal((h, w)), sigma=2.0 * scale)
    noise = (
        (n1 / (np.std(n1) + 1e-6)) * 0.042
        + (n2 / (np.std(n2) + 1e-6)) * 0.020
        + (n3 / (np.std(n3) + 1e-6)) * 0.010
    )
    elev = np.clip(elev + noise, 0.02, 1.0)

    # Smooth taper right at shoreline so 3D coastlines meet ocean water cleanly without cliffs
    shore_taper = np.clip(coast_dist / (4.5 * scale), 0.0, 1.0)
    elev = elev * shore_taper
    elev = gaussian_filter(elev, sigma=1.1 * scale)
    elev[~land] = 0.0

    # Normalize land peaks to full 16-bit dynamic range
    max_e = float(np.max(elev))
    if max_e > 0.0:
        elev = elev / max_e
    height_u16 = np.clip(np.round(elev * 65535.0), 0, 65535).astype(np.uint16)
    height_u16[~land] = 0
    return height_u16


def build_borders_sdf(loc_raster: np.ndarray, state_raster: np.ndarray) -> np.ndarray:
    """Computes single-crossing dual-corner 3-channel SDF (`R=loc, G=state, B=signed coast`).

    Each output texel `(y, x)` sits at inter-pixel corner `(x + 1, y + 1)` of `loc_raster`
    (sampled at `uv - 0.5 / tex_size` with linear filtering), eliminating 2-texel zero floors.
    `R` and `G` encode strictly interior land-to-land borders so exterior frontiers never double-draw.
    """
    h, w = loc_raster.shape
    land = state_raster != 255

    # Pad bottom/right by repeating edge row/col (ocean border) for 2x2 corner neighborhoods.
    l00 = loc_raster
    l10 = np.concatenate([loc_raster[:, 1:], loc_raster[:, -1:]], axis=1)
    l01 = np.concatenate([loc_raster[1:, :], loc_raster[-1:, :]], axis=0)
    l11 = np.concatenate([l01[:, 1:], l01[:, -1:]], axis=1)

    s00 = state_raster
    s10 = np.concatenate([state_raster[:, 1:], state_raster[:, -1:]], axis=1)
    s01 = np.concatenate([state_raster[1:, :], state_raster[-1:, :]], axis=0)
    s11 = np.concatenate([s01[:, 1:], s01[:, -1:]], axis=1)

    m00 = land
    m10 = np.concatenate([land[:, 1:], land[:, -1:]], axis=1)
    m01 = np.concatenate([land[1:, :], land[-1:, :]], axis=0)
    m11 = np.concatenate([m01[:, 1:], m01[:, -1:]], axis=1)

    # Single-crossing land-to-land location & state corner edges (zero 2-texel flat trenches).
    loc_border = (
        ((l00 != l10) & m00 & m10)
        | ((l01 != l11) & m01 & m11)
        | ((l00 != l01) & m00 & m01)
        | ((l10 != l11) & m10 & m11)
    )
    state_border = (
        ((s00 != s10) & m00 & m10)
        | ((s01 != s11) & m01 & m11)
        | ((s00 != s01) & m00 & m01)
        | ((s10 != s11) & m10 & m11)
    )

    all_land = m00 & m10 & m01 & m11
    all_ocean = (~m00) & (~m10) & (~m01) & (~m11)

    d_loc = distance_transform_edt(~loc_border)
    d_state = distance_transform_edt(~state_border)
    d_coast_in = distance_transform_edt(all_land)
    d_coast_out = distance_transform_edt(all_ocean)
    # Exact signed coast distance: 0 (128) right at coastline corners, >128 inland, <128 ocean.
    signed_coast = d_coast_in - d_coast_out

    scale = w / 1024.0
    r_ch = np.clip(np.round((d_loc / (16.0 * scale)) * 255.0), 0, 255).astype(np.uint8)
    g_ch = np.clip(np.round((d_state / (18.0 * scale)) * 255.0), 0, 255).astype(np.uint8)
    b_ch = np.clip(
        np.round(128.0 + (signed_coast / (28.0 * scale)) * 127.0), 0, 255
    ).astype(np.uint8)
    return np.stack([r_ch, g_ch, b_ch], axis=-1)
