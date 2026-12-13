"""Real satellite SRTM/GEBCO DEM, normal map, Natural Earth rivers/lakes, and biome splat compiler."""

from __future__ import annotations

import json
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt, gaussian_filter, map_coordinates, sobel

from map_inputs import lonlat_to_px

TERRARIUM_Z = 7


def _load_terrarium_dem_meters(raw_dir: Path, cfg: dict) -> np.ndarray | None:
    """Stitches cached AWS Terrarium z=7 PNG tiles and reprojects to equirectangular (h, w) meters."""
    tile_dir = raw_dir / f"terrarium_z{TERRARIUM_Z}"
    if not tile_dir.exists():
        return None

    n = 1 << TERRARIUM_Z
    lon_min, lon_max = cfg["lon_min"], cfg["lon_max"]
    lat_min, lat_max = cfg["lat_min"], cfg["lat_max"]
    w, h = cfg["width"], cfg["height"]

    def lonlat_tile_xy(lon: float, lat: float) -> tuple[int, int]:
        tx = int(math.floor((lon + 180.0) / 360.0 * n))
        lat_r = math.radians(lat)
        ty = int(math.floor((1.0 - math.asinh(math.tan(lat_r)) / math.pi) / 2.0 * n))
        return tx, ty

    x0, y0 = lonlat_tile_xy(lon_min - 0.5, lat_max + 0.5)
    x1, y1 = lonlat_tile_xy(lon_max + 0.5, lat_min - 0.5)
    cols = x1 - x0 + 1
    rows = y1 - y0 + 1
    mosaic = np.zeros((rows * 256, cols * 256), dtype=np.float32)

    loaded = 0
    for tx in range(x0, x1 + 1):
        for ty in range(y0, y1 + 1):
            p = tile_dir / f"{tx}_{ty}.png"
            if not p.exists():
                continue
            rgb = np.array(Image.open(p).convert("RGB"), dtype=np.float32)
            elev = (rgb[:, :, 0] * 256.0 + rgb[:, :, 1] + rgb[:, :, 2] / 256.0) - 32768.0
            ry = (ty - y0) * 256
            rx = (tx - x0) * 256
            mosaic[ry : ry + 256, rx : rx + 256] = elev
            loaded += 1

    if loaded < (cols * rows) // 2:
        return None

    # Exact Web Mercator pixel coordinate for every equirectangular output pixel.
    u = np.linspace(0.0, 1.0, w, dtype=np.float64)
    v = np.linspace(0.0, 1.0, h, dtype=np.float64)
    lons = lon_min + u * (lon_max - lon_min)
    lats = lat_max - v * (lat_max - lat_min)

    fx = ((lons + 180.0) / 360.0 * n - x0) * 256.0
    lat_r = np.radians(lats)
    fy = ((1.0 - np.arcsinh(np.tan(lat_r)) / math.pi) / 2.0 * n - y0) * 256.0

    yy, xx = np.meshgrid(fy, fx, indexing="ij")
    dem = map_coordinates(mosaic, [yy, xx], order=1, mode="nearest")
    return dem.astype(np.float32)


def _rasterize_rivers_and_lakes(raw_dir: Path, cfg: dict, land: np.ndarray) -> np.ndarray:
    """Rasterizes Natural Earth 1:10m rivers & lakes at 2x supersampling for crisp anti-aliased water."""
    w, h = cfg["width"], cfg["height"]
    ss = 2
    img = Image.new("L", (w * ss, h * ss), 0)
    draw = ImageDraw.Draw(img)
    lon_min, lon_max = cfg["lon_min"], cfg["lon_max"]
    lat_min, lat_max = cfg["lat_min"], cfg["lat_max"]

    def to_ss(lon: float, lat: float) -> tuple[float, float]:
        x, y = lonlat_to_px(lon, lat, cfg)
        return x * ss, y * ss

    def in_bbox(coords: list) -> bool:
        for pt in coords:
            if (lon_min - 1.0) <= pt[0] <= (lon_max + 1.0) and (lat_min - 1.0) <= pt[1] <= (lat_max + 1.0):
                return True
        return False

    rivers_path = raw_dir / "ne_10m_rivers_lake_centerlines.geojson"
    if rivers_path.exists():
        data = json.loads(rivers_path.read_text(encoding="utf-8"))
        for feat in data.get("features", []):
            props = feat.get("properties", {})
            rank = int(props.get("scalerank", 8) or 8)
            if rank > 9:
                continue
            geom = feat.get("geometry")
            if not geom:
                continue
            lines = [geom["coordinates"]] if geom["type"] == "LineString" else (
                geom["coordinates"] if geom["type"] == "MultiLineString" else []
            )
            width_px = 5 if rank <= 4 else (4 if rank <= 6 else 3)
            for line in lines:
                if len(line) < 2 or not in_bbox(line):
                    continue
                pts = [to_ss(pt[0], pt[1]) for pt in line]
                draw.line(pts, fill=245, width=width_px, joint="curve")

    lakes_path = raw_dir / "ne_10m_lakes.geojson"
    if lakes_path.exists():
        data = json.loads(lakes_path.read_text(encoding="utf-8"))
        for feat in data.get("features", []):
            geom = feat.get("geometry")
            if not geom:
                continue
            polys = [geom["coordinates"]] if geom["type"] == "Polygon" else (
                geom["coordinates"] if geom["type"] == "MultiPolygon" else []
            )
            for poly in polys:
                outer = poly[0]
                if len(outer) < 3 or not in_bbox(outer):
                    continue
                pts = [to_ss(pt[0], pt[1]) for pt in outer]
                draw.polygon(pts, fill=255)

    down = img.resize((w, h), Image.Resampling.BILINEAR)
    arr = np.array(down, dtype=np.float32) / 255.0
    arr = gaussian_filter(arr, sigma=0.45)
    # Keep rivers strictly inland (don't bleed blue ribbons into ocean outside shoreline).
    arr[~land] = 0.0
    return np.clip(arr * 1.15, 0.0, 1.0)


def build_satellite_terrain_pack(
    raw_dir: Path,
    state_raster: np.ndarray,
    cfg: dict,
) -> tuple[np.ndarray, np.ndarray, np.ndarray] | None:
    """Compiles real satellite heightmap (uint16), tangent normal map (RGB8), and splatmap (RGBA8)."""
    dem_m = _load_terrarium_dem_meters(raw_dir, cfg)
    if dem_m is None:
        return None

    h, w = state_raster.shape
    scale = w / 1024.0
    land = state_raster != 255
    coast_dist = distance_transform_edt(land).astype(np.float32)

    # 1. Real satellite land elevation in meters, softly tapered strictly at ocean shoreline (never US/GTM border!).
    elev_land = np.maximum(dem_m, 0.0)
    elev_full_smooth = gaussian_filter(elev_land, sigma=0.55)
    # Ocean mask: pixels where real bathymetry is underwater (dem_m <= 0) so US/Guatemala land borders stay smooth!
    true_ocean = dem_m <= 0.0
    ocean_dist = distance_transform_edt(~true_ocean).astype(np.float32)
    shore_taper = np.clip(ocean_dist / (3.0 * scale), 0.0, 1.0)
    elev_smooth = elev_full_smooth * shore_taper
    elev_smooth[~land] = 0.0

    # Perceptual 16-bit heightmap curve: rich mid-elevation relief AND towering 5,600m peaks.
    max_ref_m = max(float(np.max(elev_smooth)), 5200.0)
    h_norm = np.power(np.clip(elev_smooth / max_ref_m, 0.0, 1.0), 0.78)
    h_norm[~land] = 0.0
    height_u16 = np.clip(np.round(h_norm * 65535.0), 0, 65535).astype(np.uint16)

    # 2. High-definition baked tangent-space normal map from unmasked continuous satellite meters
    #    so the USA and Guatemala land borders have ZERO artificial drop-off ridge!
    meters_per_px = 1600.0 * (2048.0 / float(w))
    relief_gain = 4.8
    elev_for_normal = elev_full_smooth * shore_taper
    gx = sobel(elev_for_normal, axis=1) / (8.0 * meters_per_px) * relief_gain
    gy = sobel(elev_for_normal, axis=0) / (8.0 * meters_per_px) * relief_gain
    coast_n_fade = np.clip((ocean_dist - 0.5) / (3.0 * scale), 0.0, 1.0)
    gx *= coast_n_fade
    gy *= coast_n_fade
    slope_raw = np.sqrt(gx * gx + gy * gy)

    nx = -gx
    ny = -gy
    nz = np.ones_like(gx, dtype=np.float32)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    nx *= inv_len
    ny *= inv_len
    nz *= inv_len
    nx[~land] = 0.0
    ny[~land] = 0.0
    nz[~land] = 1.0

    normal_rgb = np.zeros((h, w, 3), dtype=np.uint8)
    normal_rgb[:, :, 0] = np.clip(np.round((nx * 0.5 + 0.5) * 255.0), 0, 255).astype(np.uint8)
    # Godot tangent-space OpenGL/Vulkan normal Y points -V (upward on map = -gy).
    normal_rgb[:, :, 1] = np.clip(np.round((-ny * 0.5 + 0.5) * 255.0), 0, 255).astype(np.uint8)
    normal_rgb[:, :, 2] = np.clip(np.round((nz * 0.5 + 0.5) * 255.0), 0, 255).astype(np.uint8)

    # 3. Geographically grounded biome splatmap (R=arid, G=forest/jungle, B=rivers/lakes, A=bathymetry).
    u = np.linspace(0.0, 1.0, w, dtype=np.float32)
    v = np.linspace(0.0, 1.0, h, dtype=np.float32)
    lon = cfg["lon_min"] + u[None, :] * (cfg["lon_max"] - cfg["lon_min"])
    lat = cfg["lat_max"] - v[:, None] * (cfg["lat_max"] - cfg["lat_min"])

    def smoothstep(edge0: float, edge1: float, x: np.ndarray) -> np.ndarray:
        t = np.clip((x - edge0) / (edge1 - edge0), 0.0, 1.0)
        return t * t * (3.0 - 2.0 * t)

    # Deterministic organic climate variation so biome transitions look natural, never straight lines.
    rng = np.random.default_rng(19002026)
    c_noise = gaussian_filter(rng.standard_normal((h, w)).astype(np.float32), sigma=28.0 * scale)
    c_noise = c_noise / (float(np.std(c_noise)) + 1e-6)

    # Aridity: Sonoran, Chihuahuan, Baja California, Coahuila, northern Zacatecas/Durango basins.
    north_arid = smoothstep(21.0, 27.5, lat + c_noise * 0.9) * smoothstep(-97.2, -104.5, lon + c_noise * 0.7)
    baja_arid = smoothstep(-108.5, -111.5, lon) * smoothstep(22.0, 25.5, lat)
    high_alpine_damp = 1.0 - 0.65 * smoothstep(1800.0, 2700.0, elev_smooth)
    aridity = np.clip(np.maximum(north_arid, baja_arid * 0.92) * high_alpine_damp, 0.0, 1.0)

    # Forest & Tropical Canopy:
    # (a) Temperate pine-oak forests strictly on mountain slopes, hills, and high cordilleras
    #     (leaving flat fertile Bajio / Jalisco / Valley of Mexico basins open for cultivated farmland!)
    slope_smooth = gaussian_filter(slope_raw, sigma=2.2 * scale)
    slope_woodland = np.clip(smoothstep(0.11, 0.34, slope_smooth) + smoothstep(2350.0, 2950.0, elev_smooth) * 0.85, 0.0, 1.0)
    sierra_pine = (
        smoothstep(950.0, 1700.0, elev_smooth + c_noise * 180.0)
        * (1.0 - smoothstep(3450.0, 4150.0, elev_smooth))
        * slope_woodland
        * (1.0 - aridity * 0.68)
    )
    # (b) Humid tropical Gulf / South / Yucatan / Chiapas rainforests
    tropical_belt = (
        smoothstep(22.4, 17.6, lat + c_noise * 0.9)
        * smoothstep(-101.8, -94.0, lon + c_noise * 0.9)
        * (1.0 - smoothstep(1300.0, 2100.0, elev_smooth))
    )
    pacific_trop = (
        smoothstep(20.8, 16.5, lat + c_noise * 0.7)
        * smoothstep(0.10, 0.32, slope_smooth)
        * (1.0 - smoothstep(200.0, 1400.0, elev_smooth))
        * 0.78
    )
    forest = np.clip(np.maximum(sierra_pine * 0.96, np.maximum(tropical_belt * 0.90, pacific_trop)), 0.0, 1.0)
    # Rivers suppress desert aridity along fertile floodplains.
    rivers = _rasterize_rivers_and_lakes(raw_dir, cfg, land)
    river_halo = gaussian_filter(rivers, sigma=4.5 * scale)
    aridity = np.clip(aridity * (1.0 - np.clip(river_halo * 1.4, 0.0, 0.7)), 0.0, 1.0)

    # Bathymetry (real GEBCO ocean depth in negative meters -> 1.0 shallow turquoise shelf, 0.0 deep trench).
    ocean_depth_m = np.maximum(-dem_m, 0.0)
    shelf_shallow = np.exp(-ocean_depth_m / 260.0)
    # Smooth gentle shelf falloff across deep basins so Yucatán Bank & Veracruz reefs shine naturally.
    mid_shelf = np.exp(-ocean_depth_m / 1100.0) * 0.35
    bathy = np.clip(np.maximum(shelf_shallow, mid_shelf), 0.0, 1.0)
    bathy = gaussian_filter(bathy, sigma=1.4 * scale)
    bathy[land] = 1.0

    aridity[~land] = 0.0
    forest[~land] = 0.0

    splat_rgba = np.zeros((h, w, 4), dtype=np.uint8)
    splat_rgba[:, :, 0] = np.clip(np.round(aridity * 255.0), 0, 255).astype(np.uint8)
    splat_rgba[:, :, 1] = np.clip(np.round(forest * 255.0), 0, 255).astype(np.uint8)
    splat_rgba[:, :, 2] = np.clip(np.round(rivers * 255.0), 0, 255).astype(np.uint8)
    splat_rgba[:, :, 3] = np.clip(np.round(bathy * 255.0), 0, 255).astype(np.uint8)

    # Diagnostic summary for real Mexican landmarks.
    def sample_m(lo: float, la: float) -> float:
        px, py = lonlat_to_px(lo, la, cfg)
        return float(elev_smooth[int(round(py)), int(round(px))])

    print(
        f"[mexico-satellite] DEM z={TERRARIUM_Z} | max={max_ref_m:.0f}m | "
        f"Orizaba={sample_m(-97.27, 19.03):.0f}m | Popo={sample_m(-98.62, 19.02):.0f}m | "
        f"CDMX={sample_m(-99.13, 19.43):.0f}m | MTY={sample_m(-100.31, 25.69):.0f}m | "
        f"rivers_px={int(np.sum(rivers > 0.25))}"
    )
    return height_u16, normal_rgb, splat_rgba
