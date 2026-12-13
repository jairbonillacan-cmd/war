"""Derived global raster fields: horizontally-wrapped border SDF and global heightmap."""

from __future__ import annotations

import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter

NO_LOCATION_ID = 0xFFFF
SDF_WRAP_PAD = 96

# Major real-world mountain belts: (lon1, lat1, lon2, lat2, half_width_deg, amplitude)
# Coordinates use wrapped longitude distance + cos(lat) foreshortening for spherical fidelity.
MOUNTAIN_BELTS: list[tuple[float, float, float, float, float, float]] = [
    # Andes (Colombia -> Peru -> Bolivia -> Patagonia)
    (-75.5, 8.0, -78.0, -2.5, 2.2, 0.50),
    (-78.0, -2.5, -70.5, -16.0, 2.6, 0.62),
    (-70.5, -16.0, -68.0, -24.0, 3.2, 0.66),
    (-68.0, -24.0, -71.5, -40.0, 2.2, 0.56),
    (-71.5, -40.0, -72.5, -53.5, 1.9, 0.44),
    # Rockies & Pacific Cordillera (Alaska -> Canada -> US)
    (-156.0, 67.5, -142.0, 62.0, 2.8, 0.44),
    (-138.0, 60.5, -118.0, 51.5, 3.0, 0.50),
    (-118.0, 51.5, -108.5, 42.0, 3.4, 0.52),
    (-108.5, 42.0, -106.0, 34.0, 3.6, 0.48),
    (-121.0, 46.5, -118.5, 36.0, 2.0, 0.36),
    # Sierra Madre & Central American Cordillera
    (-108.4, 30.2, -104.5, 21.0, 2.0, 0.44),
    (-100.8, 26.2, -97.6, 19.2, 1.8, 0.38),
    (-103.5, 19.3, -96.5, 16.5, 2.0, 0.42),
    (-92.5, 15.5, -82.5, 8.8, 1.6, 0.34),
    # Appalachians
    (-84.5, 34.5, -71.0, 44.5, 2.4, 0.24),
    # Pyrenees, Alps, Apennines, Carpathians, Dinaric, Scandinavia
    (-2.0, 43.0, 3.0, 42.4, 1.4, 0.34),
    (6.2, 45.2, 15.2, 47.1, 1.8, 0.52),
    (9.5, 44.3, 15.8, 39.2, 1.2, 0.26),
    (14.0, 45.5, 21.0, 40.5, 1.6, 0.30),
    (18.5, 49.2, 25.5, 45.5, 1.8, 0.30),
    (6.5, 60.5, 19.0, 69.0, 2.2, 0.34),
    # Caucasus & Anatolian Plateau
    (39.0, 43.8, 48.5, 40.8, 1.8, 0.52),
    (28.5, 38.5, 42.0, 39.5, 2.6, 0.36),
    # Zagros, Elburz & Iranian Plateau
    (44.5, 36.5, 56.5, 27.5, 2.4, 0.46),
    (49.5, 36.8, 58.0, 36.5, 1.8, 0.38),
    # Himalayas, Tibetan Plateau, Karakoram, Hindu Kush, Tian Shan, Altai
    (67.5, 35.0, 74.5, 36.5, 2.8, 0.62),
    (74.5, 35.8, 86.5, 28.2, 3.0, 0.82),
    (86.5, 28.2, 97.5, 28.5, 2.8, 0.76),
    (78.0, 35.5, 95.0, 34.5, 4.8, 0.64),
    (71.5, 41.0, 88.0, 43.0, 2.5, 0.52),
    (84.0, 49.0, 98.0, 46.5, 2.6, 0.40),
    (98.5, 32.0, 102.0, 24.5, 2.5, 0.46),
    # Urals & East Siberian Highlands
    (59.0, 52.0, 61.5, 66.5, 2.0, 0.28),
    (112.0, 55.0, 140.0, 63.0, 3.8, 0.34),
    (158.0, 53.0, 162.0, 60.5, 1.8, 0.32),
    # Atlas Mountains
    (-8.5, 31.2, 8.5, 36.2, 2.0, 0.36),
    # East African Rift, Ethiopian Highlands & Drakensberg
    (36.5, 13.5, 40.5, 6.5, 3.2, 0.48),
    (35.0, 2.5, 35.0, -10.5, 2.8, 0.36),
    (28.5, -24.5, 28.0, -31.5, 2.2, 0.30),
    # Japanese Alps, Taiwan, Sumatra/Java, New Guinea
    (136.5, 35.5, 140.5, 39.5, 1.5, 0.38),
    (120.9, 22.8, 121.5, 24.6, 0.9, 0.34),
    (96.5, 4.5, 105.5, -6.0, 1.4, 0.32),
    (135.5, -4.0, 147.0, -8.5, 1.8, 0.44),
    # Australian Great Dividing Range & New Zealand Southern Alps
    (147.5, -37.0, 151.5, -26.0, 2.2, 0.24),
    (167.5, -45.5, 173.0, -41.5, 1.3, 0.40),
    # Transantarctic Mountains
    (160.0, -73.0, -60.0, -83.0, 3.5, 0.34),
]

# Broad continental/ice plateaus: (center_lon, center_lat, rx_deg, ry_deg, amplitude)
PLATEAUS: list[tuple[float, float, float, float, float]] = [
    (88.0, 33.0, 11.0, 5.2, 0.48),    # Tibetan Plateau core
    (-109.5, 37.5, 7.0, 5.0, 0.22),   # US Intermountain / Colorado Plateau
    (-42.0, 72.5, 14.0, 7.5, 0.32),   # Greenland Ice Dome
    (75.0, -80.5, 58.0, 8.5, 0.36),   # East Antarctic Ice Dome
    (25.0, -18.0, 11.0, 9.0, 0.16),   # Southern African Plateau
    (54.0, 32.0, 7.5, 4.5, 0.20),     # Iranian Plateau
]


def wrapped_edt(mask: np.ndarray, pad: int = SDF_WRAP_PAD) -> np.ndarray:
    """Computes exact horizontally-periodic Euclidean distance transform across ±180°."""
    padded = np.concatenate([mask[:, -pad:], mask, mask[:, :pad]], axis=1)
    dist = distance_transform_edt(padded)
    return dist[:, pad : pad + mask.shape[1]]


def build_world_borders_sdf(full_ids: np.ndarray) -> np.ndarray:
    """Computes horizontally-wrapped single-crossing dual-corner 4096x2048 RGB8 border & coast SDF.

    Each output texel `(y, x)` sits at inter-pixel corner `(x + 1, y + 1)` with exact ±180° wrap
    (sampled at `world_uv - 0.5 / tex_size` with linear filtering), eliminating 2-texel zero floors:
    - R: Euclidean distance to land-to-land international borders (0 at border, 255 at >=14 px).
    - G: Unsigned Euclidean distance from coastline (0 at coast, 255 at >=24 px).
    - B: Signed coastline distance (128 at exact coast, >128 inland up to +32px, <128 ocean down to -32px).
    """
    land = full_ids != NO_LOCATION_ID

    l00 = full_ids
    l10 = np.roll(full_ids, -1, axis=1)
    l01 = np.concatenate([full_ids[1:, :], full_ids[-1:, :]], axis=0)
    l11 = np.roll(l01, -1, axis=1)

    m00 = land
    m10 = np.roll(land, -1, axis=1)
    m01 = np.concatenate([land[1:, :], land[-1:, :]], axis=0)
    m11 = np.roll(m01, -1, axis=1)

    # Single-crossing land-to-land international border corners (zero 2-texel flat trench).
    intl_border = (
        ((l00 != l10) & m00 & m10)
        | ((l01 != l11) & m01 & m11)
        | ((l00 != l01) & m00 & m01)
        | ((l10 != l11) & m10 & m11)
    )

    all_land = m00 & m10 & m01 & m11
    all_ocean = (~m00) & (~m10) & (~m01) & (~m11)

    d_intl = wrapped_edt(~intl_border)
    d_in = wrapped_edt(all_land)
    d_out = wrapped_edt(all_ocean)
    signed_coast = d_in - d_out
    d_coast = np.abs(signed_coast)

    scale = full_ids.shape[1] / 4096.0
    r_ch = np.clip(np.round((d_intl / (14.0 * scale)) * 255.0), 0, 255).astype(np.uint8)
    g_ch = np.clip(np.round((d_coast / (24.0 * scale)) * 255.0), 0, 255).astype(np.uint8)
    b_ch = np.clip(
        np.round(128.0 + (signed_coast / (32.0 * scale)) * 127.0), 0, 255
    ).astype(np.uint8)
    return np.stack([r_ch, g_ch, b_ch], axis=-1)


def _wrapped_dlon(lon: np.ndarray, ref_lon: float) -> np.ndarray:
    """Shortest signed longitude difference in [-180, 180] degrees."""
    return ((lon - ref_lon + 180.0) % 360.0) - 180.0


def build_world_heightmap(land_4k: np.ndarray) -> np.ndarray:
    """Builds a seamless horizontally-wrapped 2048x1024 8-bit subtle global heightmap."""
    h4, w4 = land_4k.shape
    h, w = h4 // 2, w4 // 2

    # 2x2 coverage downsample so thin archipelagos survive while ocean stays strictly 0
    land_cov = land_4k.reshape(h, 2, w, 2).mean(axis=(1, 3))
    land = land_cov >= 0.25

    scale = w / 2048.0
    coast_dist = wrapped_edt(land, pad=int(round(64 * scale)))

    # Pixel-center equirectangular lon/lat grid
    lon = -180.0 + ((np.arange(w, dtype=np.float64) + 0.5) / w) * 360.0
    lat = 90.0 - ((np.arange(h, dtype=np.float64) + 0.5) / h) * 180.0
    lon2d = lon[None, :]
    lat2d = lat[:, None]
    cos_lat = np.maximum(np.cos(np.deg2rad(lat2d)), 0.18)

    # Smooth continental interior dome
    elev = 0.06 + 0.22 * (1.0 - np.exp(-coast_dist / (26.0 * scale)))

    # Real-world mountain belts (wrapped longitude + spherical cos(lat) width scaling)
    for x1, y1, x2, y2, width_deg, amp in MOUNTAIN_BELTS:
        dx = ((x2 - x1 + 180.0) % 360.0) - 180.0
        dy = y2 - y1
        px = _wrapped_dlon(lon2d, x1)
        py = lat2d - y1
        seg_len_sq = dx * dx + dy * dy + 1e-9
        t = np.clip((px * dx + py * dy) / seg_len_sq, 0.0, 1.0)
        ex = (px - t * dx) * cos_lat
        ey = py - t * dy
        d2 = (ex * ex + ey * ey) / (width_deg * width_deg)
        elev += amp * np.exp(-d2)

    # Major continental plateaus & ice domes
    for cx, cy, rx, ry, amp in PLATEAUS:
        dx = _wrapped_dlon(lon2d, cx) / rx
        dy = (lat2d - cy) / ry
        elev += amp * np.exp(-(dx * dx + dy * dy))

    # Deterministic horizontally-periodic multi-octave smooth noise
    rng = np.random.default_rng(20260412)
    raw = rng.standard_normal((h, w))
    n1 = gaussian_filter(raw, sigma=18.0 * scale, mode=("nearest", "wrap"))
    n2 = gaussian_filter(rng.standard_normal((h, w)), sigma=6.5 * scale, mode=("nearest", "wrap"))
    n3 = gaussian_filter(rng.standard_normal((h, w)), sigma=2.5 * scale, mode=("nearest", "wrap"))
    noise = (
        (n1 / (float(np.std(n1)) + 1e-6)) * 0.055
        + (n2 / (float(np.std(n2)) + 1e-6)) * 0.030
        + (n3 / (float(np.std(n3)) + 1e-6)) * 0.015
    )
    elev = np.clip(elev + noise, 0.03, 1.8)

    # Soft coastal taper so shorelines meet sea level cleanly without harsh cliffs
    shore_taper = np.clip(coast_dist / (5.5 * scale), 0.0, 1.0)
    elev = elev * (0.20 + 0.80 * shore_taper)
    elev = gaussian_filter(elev, sigma=1.1 * scale, mode=("nearest", "wrap"))
    elev[~land] = 0.0

    # Gentle compression curve so mid-elevations read richly without clipping peaks
    max_e = float(np.max(elev))
    if max_e > 0.0:
        elev = np.power(elev / max_e, 0.85)
    elev_u8 = np.clip(np.round(elev * 255.0), 1, 255).astype(np.uint8)
    elev_u8[~land] = 0
    return elev_u8
