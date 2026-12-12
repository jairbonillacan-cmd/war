#!/usr/bin/env python3
"""
Mexico GIS Map Compiler for Kuro Engine (Total Horizon — Devand, T-09 / ADR-003).

Reads official 32-state Mexico GeoJSON + `data/maps/mexico/seeds.ron`, performs
Constrained Voronoi + 2 Lloyd Relaxation passes (Red Blob Games), carves 4 Sierra Madre
impassable ridges, builds a realistic Mexican 16-bit elevation heightmap, computes
3-channel Euclidean SDF borders (`borders_sdf.png`), extracts a Dual Mesh CSR adjacency
graph, verifies 100% land connectivity, and writes all binary/image/RON outputs to
`data/maps/mexico/`.
"""

from __future__ import annotations

import json
import math
import os
import re
import struct
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt, gaussian_filter

NO_LOCATION_ID = 0xFFFF
BIT_IMPASSABLE = 1 << 0
BIT_RIVER = 1 << 1
BIT_RAIL = 1 << 2

# Strategic Mexican rail trunk corridors (location key pairs)
RAIL_CORRIDORS = {
    ("loc_cdmx", "loc_texcoco"),
    ("loc_texcoco", "loc_pachuca"),
    ("loc_texcoco", "loc_tlaxcala"),
    ("loc_tlaxcala", "loc_puebla"),
    ("loc_puebla", "loc_xalapa"),
    ("loc_xalapa", "loc_veracruz"),
    ("loc_veracruz", "loc_coatzacoalcos"),
    ("loc_coatzacoalcos", "loc_villahermosa"),
    ("loc_villahermosa", "loc_cd_carmen"),
    ("loc_cd_carmen", "loc_campeche"),
    ("loc_campeche", "loc_merida"),
    ("loc_merida", "loc_valladolid"),
    ("loc_cdmx", "loc_toluca"),
    ("loc_toluca", "loc_queretaro"),
    ("loc_queretaro", "loc_guanajuato"),
    ("loc_guanajuato", "loc_leon"),
    ("loc_leon", "loc_aguascalientes"),
    ("loc_aguascalientes", "loc_zacatecas"),
    ("loc_zacatecas", "loc_fresnillo"),
    ("loc_fresnillo", "loc_torreon"),
    ("loc_torreon", "loc_gomez_palacio"),
    ("loc_gomez_palacio", "loc_parral"),
    ("loc_parral", "loc_chihuahua"),
    ("loc_chihuahua", "loc_cd_juarez"),
    ("loc_queretaro", "loc_slp"),
    ("loc_slp", "loc_matehuala"),
    ("loc_matehuala", "loc_saltillo"),
    ("loc_saltillo", "loc_monterrey"),
    ("loc_monterrey", "loc_reynosa"),
    ("loc_monterrey", "loc_sabinas_hidalgo"),
    ("loc_leon", "loc_lagos_moreno"),
    ("loc_lagos_moreno", "loc_guadalajara"),
    ("loc_guadalajara", "loc_tepic"),
    ("loc_tepic", "loc_acaponeta"),
    ("loc_acaponeta", "loc_mazatlan"),
    ("loc_mazatlan", "loc_culiacan"),
    ("loc_culiacan", "loc_los_mochis"),
    ("loc_los_mochis", "loc_cd_obregon"),
    ("loc_cd_obregon", "loc_hermosillo"),
    ("loc_hermosillo", "loc_nogales"),
    ("loc_hermosillo", "loc_san_luis_rc"),
    ("loc_san_luis_rc", "loc_mexicali"),
    ("loc_mexicali", "loc_tijuana"),
}


def parse_seeds_ron(path: Path) -> dict:
    """Minimal deterministic parser for `data/maps/mexico/seeds.ron`."""
    raw = path.read_text(encoding="utf-8")
    # Strip line comments
    clean = re.sub(r"//.*", "", raw)

    def extract_num(name: str, is_float: bool = True):
        m = re.search(rf"\b{name}\s*:\s*(-?\d+(?:\.\d+)?)", clean)
        if not m:
            raise ValueError(f"Missing scalar '{name}' in {path}")
        return float(m.group(1)) if is_float else int(m.group(1))

    def extract_array_tuples(block_name: str) -> list[dict]:
        m = re.search(rf"\b{block_name}\s*:\s*\[(.*?)\]\s*,", clean, re.S)
        if not m:
            raise ValueError(f"Missing block '{block_name}' in {path}")
        body = m.group(1)
        # Scan top-level (...) tuples respecting quoted strings (handles parentheses inside strings)
        tuples = []
        depth = 0
        in_str = False
        start = -1
        for idx, ch in enumerate(body):
            if ch == '"' and (idx == 0 or body[idx - 1] != "\\"):
                in_str = not in_str
            elif not in_str:
                if ch == "(":
                    if depth == 0:
                        start = idx + 1
                    depth += 1
                elif ch == ")":
                    depth -= 1
                    if depth == 0 and start >= 0:
                        tuples.append(body[start:idx])
                        start = -1
        items = []
        for tup in tuples:
            obj = {}
            for km in re.finditer(
                r'(\w+)\s*:\s*("([^"]*)"|true|false|-?\d+(?:\.\d+)?)', tup
            ):
                k = km.group(1)
                val_s = km.group(2)
                if km.group(3) is not None:
                    obj[k] = km.group(3)
                elif val_s == "true":
                    obj[k] = True
                elif val_s == "false":
                    obj[k] = False
                elif "." in val_s:
                    obj[k] = float(val_s)
                else:
                    obj[k] = int(val_s)
            if obj:
                items.append(obj)
        return items

    return {
        "lon_min": extract_num("lon_min"),
        "lon_max": extract_num("lon_max"),
        "lat_min": extract_num("lat_min"),
        "lat_max": extract_num("lat_max"),
        "width": extract_num("width", is_float=False),
        "height": extract_num("height", is_float=False),
        "states": extract_array_tuples("states"),
        "locations": extract_array_tuples("locations"),
        "impassables": extract_array_tuples("impassables"),
    }


def lonlat_to_px(
    lon: float, lat: float, cfg: dict
) -> tuple[float, float]:
    u = (lon - cfg["lon_min"]) / (cfg["lon_max"] - cfg["lon_min"])
    v = (cfg["lat_max"] - lat) / (cfg["lat_max"] - cfg["lat_min"])
    x = u * (cfg["width"] - 1)
    y = v * (cfg["height"] - 1)
    return x, y


def rasterize_states(geojson_path: Path, cfg: dict) -> np.ndarray:
    """Rasterizes the 32 INEGI state polygons onto a `height x width` uint8 grid (`255` = ocean)."""
    w, h = cfg["width"], cfg["height"]
    data = json.loads(geojson_path.read_text(encoding="utf-8"))
    inegi_to_idx = {s["inegi_code"]: idx for idx, s in enumerate(cfg["states"])}

    # Collect polygons per state with bounding area so small central states draw last (never overwritten).
    state_polys: list[tuple[float, int, list[list[tuple[float, float]]]]] = []
    for feat in data["features"]:
        code = int(feat["properties"]["state_code"])
        if code not in inegi_to_idx:
            continue
        s_idx = inegi_to_idx[code]
        geom = feat["geometry"]
        raw_polys = (
            [geom["coordinates"]]
            if geom["type"] == "Polygon"
            else geom["coordinates"]
        )
        kept_rings = []
        total_area = 0.0
        for poly in raw_polys:
            outer = poly[0]
            lons = [pt[0] for pt in outer]
            lats = [pt[1] for pt in outer]
            # Filter distant Pacific oceanic islands (Revillagigedo / Guadalupe) outside mainland/Baja frame
            if code == 6 and max(lons) < -108.0:
                continue
            if code == 2 and max(lons) < -117.6:
                continue
            px_ring = [lonlat_to_px(pt[0], pt[1], cfg) for pt in outer]
            # Shoelace area in pixels
            area = 0.5 * abs(
                sum(
                    px_ring[i][0] * px_ring[(i + 1) % len(px_ring)][1]
                    - px_ring[(i + 1) % len(px_ring)][0] * px_ring[i][1]
                    for i in range(len(px_ring))
                )
            )
            if area < 4.0 and len(raw_polys) > 1:
                continue
            total_area += area
            kept_rings.append(px_ring)
        state_polys.append((total_area, s_idx, kept_rings))

    # Draw largest states first so compact states (CDMX, Tlaxcala, Morelos, Colima, Aguascalientes) stay intact.
    state_polys.sort(key=lambda item: -item[0])
    img = Image.new("L", (w, h), 255)
    draw = ImageDraw.Draw(img)
    for _area, s_idx, rings in state_polys:
        for ring in rings:
            draw.polygon(ring, fill=s_idx)

    raster = np.array(img, dtype=np.uint8)
    # Guarantee every one of the 32 states has pixels
    for s_idx, st in enumerate(cfg["states"]):
        cnt = int(np.sum(raster == s_idx))
        if cnt == 0:
            raise RuntimeError(f"State {st['key']} rasterized to 0 pixels!")
    return raster


def build_voronoi_locations(
    state_raster: np.ndarray, cfg: dict
) -> tuple[np.ndarray, list[tuple[int, int]]]:
    """Subdivides each of the 32 states via Constrained Voronoi + 2 Lloyd Relaxation passes."""
    h, w = state_raster.shape
    loc_raster = np.full((h, w), NO_LOCATION_ID, dtype=np.uint16)
    state_key_to_idx = {s["key"]: idx for idx, s in enumerate(cfg["states"])}

    # Group locations by state
    locs_by_state: list[list[tuple[int, dict]]] = [[] for _ in cfg["states"]]
    for loc_id, loc in enumerate(cfg["locations"]):
        s_idx = state_key_to_idx[loc["state_key"]]
        locs_by_state[s_idx].append((loc_id, loc))

    capital_pixels: list[tuple[int, int]] = [(0, 0)] * len(cfg["locations"])

    for s_idx, state_locs in enumerate(locs_by_state):
        ys, xs = np.where(state_raster == s_idx)
        if len(xs) == 0:
            raise RuntimeError(f"State index {s_idx} has no pixels")

        if len(state_locs) == 1:
            loc_id, loc = state_locs[0]
            loc_raster[ys, xs] = loc_id
            sx, sy = lonlat_to_px(loc["lon"], loc["lat"], cfg)
            d2 = (xs - sx) ** 2 + (ys - sy) ** 2
            best = int(np.argmin(d2))
            capital_pixels[loc_id] = (int(xs[best]), int(ys[best]))
            continue

        # Snap initial city coordinates inside the state's exact pixel mask
        seeds = []
        orig_seeds = []
        is_cap = []
        loc_ids = []
        for loc_id, loc in state_locs:
            sx, sy = lonlat_to_px(loc["lon"], loc["lat"], cfg)
            d2 = (xs - sx) ** 2 + (ys - sy) ** 2
            best = int(np.argmin(d2))
            px, py = float(xs[best]), float(ys[best])
            seeds.append([px, py])
            orig_seeds.append((px, py))
            is_cap.append(bool(loc["capital"]))
            loc_ids.append(loc_id)
            capital_pixels[loc_id] = (int(px), int(py))

        # 2 passes of Constrained Lloyd Relaxation (Red Blob Games) keeping city capitals anchored
        for _lloyd_pass in range(2):
            seed_arr = np.array(seeds, dtype=np.float64)
            # Squared Euclidean distance (num_pixels x num_seeds)
            dx = xs[:, None] - seed_arr[None, :, 0]
            dy = ys[:, None] - seed_arr[None, :, 1]
            nearest = np.argmin(dx * dx + dy * dy, axis=1)

            for k in range(len(seeds)):
                mask = nearest == k
                if not np.any(mask):
                    continue
                cx = float(np.mean(xs[mask]))
                cy = float(np.mean(ys[mask]))
                ox, oy = orig_seeds[k]
                # Keep city seeds close to their real-world position so city picking stays exact
                anchor = 0.80 if is_cap[k] else 0.55
                nx = anchor * ox + (1.0 - anchor) * cx
                ny = anchor * oy + (1.0 - anchor) * cy
                # Clamp back onto nearest pixel inside the state
                d2 = (xs - nx) ** 2 + (ys - ny) ** 2
                best = int(np.argmin(d2))
                seeds[k] = [float(xs[best]), float(ys[best])]

        # Final Voronoi assignment
        seed_arr = np.array(seeds, dtype=np.float64)
        dx = xs[:, None] - seed_arr[None, :, 0]
        dy = ys[:, None] - seed_arr[None, :, 1]
        nearest = np.argmin(dx * dx + dy * dy, axis=1)
        for k, loc_id in enumerate(loc_ids):
            mask = nearest == k
            if not np.any(mask):
                raise RuntimeError(f"Location {loc_id} ended up with 0 pixels!")
            loc_raster[ys[mask], xs[mask]] = loc_id

    return loc_raster, capital_pixels


def carve_impassables(
    loc_raster: np.ndarray,
    state_raster: np.ndarray,
    capital_pixels: list[tuple[int, int]],
    cfg: dict,
) -> list[int]:
    """Carves 4 compact Sierra Madre impassable ridge polygons without breaking capitals or connectivity."""
    h, w = loc_raster.shape
    base_id = len(cfg["locations"])
    state_key_to_idx = {s["key"]: idx for idx, s in enumerate(cfg["states"])}
    impassable_states: list[int] = []

    yy, xx = np.mgrid[0:h, 0:w]
    cap_set = set(capital_pixels)

    for offset, imp in enumerate(cfg["impassables"]):
        imp_id = base_id + offset
        s_idx = state_key_to_idx[imp["state_key"]]
        impassable_states.append(s_idx)

        cx, cy = lonlat_to_px(imp["lon"], imp["lat"], cfg)
        rad = float(imp["radius_px"])
        # Elongated NW-SE cordillera ellipse matching Mexico's Sierra Madre orientation
        dx = xx - cx
        dy = yy - cy
        angle = math.radians(32.0)
        rx = dx * math.cos(angle) + dy * math.sin(angle)
        ry = -dx * math.sin(angle) + dy * math.cos(angle)
        ell = (rx / (rad * 0.72)) ** 2 + (ry / (rad * 1.45)) ** 2
        mask = (ell <= 1.0) & (state_raster == s_idx)

        # Protect capital pixels and ensure no playable location is wiped out
        for px, py in cap_set:
            if 0 <= py < h and 0 <= px < w:
                mask[max(0, py - 2) : min(h, py + 3), max(0, px - 2) : min(w, px + 3)] = False

        if int(np.sum(mask)) < 8:
            # Fallback small disk inside state
            mask = ((dx * dx + dy * dy) <= (rad * rad)) & (state_raster == s_idx)
        loc_raster[mask] = imp_id

    return impassable_states


def build_heightmap(state_raster: np.ndarray, loc_raster: np.ndarray, cfg: dict) -> np.ndarray:
    """Builds a smooth, realistic 16-bit Mexican elevation heightmap (0=ocean, 1..65535=land)."""
    h, w = state_raster.shape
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
    elev += np.clip(coast_dist / 12.0, 0.0, 1.0) * 0.14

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

    # Boost the 4 carved Sierra Madre impassable ridges cleanly
    impass_base = len(cfg["locations"])
    elev[loc_raster >= impass_base] += 0.24

    # Deterministic multi-octave smooth noise for organic 3D topography
    rng = np.random.default_rng(19002100)
    n1 = gaussian_filter(rng.standard_normal((h, w)), sigma=14.0)
    n2 = gaussian_filter(rng.standard_normal((h, w)), sigma=5.0)
    noise = (n1 / (np.std(n1) + 1e-6)) * 0.045 + (n2 / (np.std(n2) + 1e-6)) * 0.020
    elev = np.clip(elev + noise, 0.02, 1.0)

    # Smooth taper right at shoreline so 3D coastlines meet ocean water cleanly without cliffs
    shore_taper = np.clip(coast_dist / 4.5, 0.0, 1.0)
    elev = elev * shore_taper
    elev = gaussian_filter(elev, sigma=1.1)
    elev[~land] = 0.0

    # Normalize land peaks to full 16-bit dynamic range
    max_e = float(np.max(elev))
    if max_e > 0.0:
        elev = elev / max_e
    height_u16 = np.clip(np.round(elev * 65535.0), 0, 65535).astype(np.uint16)
    height_u16[~land] = 0
    return height_u16


def build_borders_sdf(
    loc_raster: np.ndarray, state_raster: np.ndarray
) -> np.ndarray:
    """Computes crisp 3-channel Euclidean SDF (`R=loc, G=state, B=coastline`)."""
    h, w = loc_raster.shape
    land = state_raster != 255

    loc_border = np.zeros((h, w), dtype=bool)
    loc_border[:, :-1] |= loc_raster[:, :-1] != loc_raster[:, 1:]
    loc_border[:, 1:] |= loc_raster[:, :-1] != loc_raster[:, 1:]
    loc_border[:-1, :] |= loc_raster[:-1, :] != loc_raster[1:, :]
    loc_border[1:, :] |= loc_raster[:-1, :] != loc_raster[1:, :]

    state_border = np.zeros((h, w), dtype=bool)
    state_border[:, :-1] |= state_raster[:, :-1] != state_raster[:, 1:]
    state_border[:, 1:] |= state_raster[:, :-1] != state_raster[:, 1:]
    state_border[:-1, :] |= state_raster[:-1, :] != state_raster[1:, :]
    state_border[1:, :] |= state_raster[:-1, :] != state_raster[1:, :]

    coast_border = np.zeros((h, w), dtype=bool)
    coast_border[:, :-1] |= land[:, :-1] != land[:, 1:]
    coast_border[:, 1:] |= land[:, :-1] != land[:, 1:]
    coast_border[:-1, :] |= land[:-1, :] != land[1:, :]
    coast_border[1:, :] |= land[:-1, :] != land[1:, :]

    d_loc = distance_transform_edt(~loc_border)
    d_state = distance_transform_edt(~state_border)
    d_coast_in = distance_transform_edt(land)
    d_coast_out = distance_transform_edt(~land)
    # Signed coast distance: 128 at shore, >128 inland, <128 ocean
    signed_coast = np.where(land, d_coast_in, -d_coast_out)

    r_ch = np.clip(np.round((d_loc / 16.0) * 255.0), 0, 255).astype(np.uint8)
    g_ch = np.clip(np.round((d_state / 18.0) * 255.0), 0, 255).astype(np.uint8)
    b_ch = np.clip(np.round(128.0 + (signed_coast / 28.0) * 127.0), 0, 255).astype(
        np.uint8
    )
    return np.stack([r_ch, g_ch, b_ch], axis=-1)


def extract_dual_mesh_edges(
    loc_raster: np.ndarray, cfg: dict
) -> list[tuple[int, int, int, int]]:
    """Extracts symmetric adjacency edges from shared pixel borders + verifies 100% connectivity."""
    playable_count = len(cfg["locations"])
    total_count = playable_count + len(cfg["impassables"])
    adj_counts: dict[tuple[int, int], int] = {}

    def record_pairs(a: np.ndarray, b: np.ndarray):
        mask = (a != b) & (a != NO_LOCATION_ID) & (b != NO_LOCATION_ID)
        pa = a[mask]
        pb = b[mask]
        for u, v in zip(pa.tolist(), pb.tolist()):
            key = (u, v) if u < v else (v, u)
            adj_counts[key] = adj_counts.get(key, 0) + 1

    record_pairs(loc_raster[:, :-1], loc_raster[:, 1:])
    record_pairs(loc_raster[:-1, :], loc_raster[1:, :])

    # Also check diagonal adjacency only to bridge 1-px pinch points (e.g., Colorado River delta / Baja-Sonora)
    record_pairs(loc_raster[:-1, :-1], loc_raster[1:, 1:])
    record_pairs(loc_raster[:-1, 1:], loc_raster[1:, :-1])

    key_by_id = [loc["key"] for loc in cfg["locations"]] + [
        imp["key"] for imp in cfg["impassables"]
    ]
    terrain_by_id = [int(loc["terrain"]) for loc in cfg["locations"]] + [6] * len(
        cfg["impassables"]
    )
    terrain_costs = {0: 100, 1: 120, 2: 130, 3: 145, 4: 100, 5: 160, 6: 10000}

    edges_map: dict[tuple[int, int], tuple[int, int]] = {}
    for (u, v), shared_px in adj_counts.items():
        if shared_px < 1:
            continue
        impass = u >= playable_count or v >= playable_count
        if impass:
            edges_map[(u, v)] = (10000, BIT_IMPASSABLE)
            continue
        ku, kv = key_by_id[u], key_by_id[v]
        is_rail = (ku, kv) in RAIL_CORRIDORS or (kv, ku) in RAIL_CORRIDORS
        base_cost = (terrain_costs[terrain_by_id[u]] + terrain_costs[terrain_by_id[v]]) // 2
        flags = 0
        if is_rail:
            flags |= BIT_RAIL
            base_cost = min(base_cost, 85)
        edges_map[(u, v)] = (base_cost, flags)

    # Verify 100% connectivity across all 80 playable locations via BFS from CDMX (id of loc_cdmx)
    id_by_key = {k: i for i, k in enumerate(key_by_id)}
    cdmx_id = id_by_key["loc_cdmx"]

    def get_visited() -> set[int]:
        adj: list[list[int]] = [[] for _ in range(total_count)]
        for (u, v), (_cost, flags) in edges_map.items():
            if (flags & BIT_IMPASSABLE) == 0:
                adj[u].append(v)
                adj[v].append(u)
        vis = {cdmx_id}
        q = deque([cdmx_id])
        while q:
            cur = q.popleft()
            for nb in adj[cur]:
                if nb not in vis:
                    vis.add(nb)
                    q.append(nb)
        return vis

    # Compute pixel centroids to bridge any single-pixel coastal strait (e.g., Mexicali <-> San Luis RC) if needed
    centroids = {}
    for loc_id in range(playable_count):
        ys, xs = np.where(loc_raster == loc_id)
        centroids[loc_id] = (float(np.mean(xs)), float(np.mean(ys)))

    visited = get_visited()
    while len(visited) < playable_count:
        unvisited = [i for i in range(playable_count) if i not in visited]
        best_pair = None
        best_d2 = float("inf")
        for u in unvisited:
            ux, uy = centroids[u]
            for v in visited:
                vx, vy = centroids[v]
                d2 = (ux - vx) ** 2 + (uy - vy) ** 2
                if d2 < best_d2:
                    best_d2 = d2
                    best_pair = (min(u, v), max(u, v))
        if best_pair is None:
            break
        edges_map[best_pair] = (110, BIT_RIVER)
        visited = get_visited()

    assert len(visited) == playable_count, f"Graph disconnected: {len(visited)}/{playable_count}"

    edges = []
    for (u, v), (cost, flags) in sorted(edges_map.items()):
        edges.append((u, v, cost, flags))
    return edges


def write_map_meta_ron(
    out_path: Path,
    loc_raster: np.ndarray,
    state_raster: np.ndarray,
    impassable_states: list[int],
    edges: list[tuple[int, int, int, int]],
    cfg: dict,
) -> None:
    """Exports `data/maps/mexico/map_meta.ron` matching `kuro-map::loader::MapMetaFile`."""
    h, w = loc_raster.shape
    state_key_to_idx = {s["key"]: idx for idx, s in enumerate(cfg["states"])}
    playable_count = len(cfg["locations"])

    loc_entries = []
    state_cap_loc = [0] * len(cfg["states"])

    for loc_id, loc in enumerate(cfg["locations"]):
        s_idx = state_key_to_idx[loc["state_key"]]
        if loc["capital"]:
            state_cap_loc[s_idx] = loc_id
        ys, xs = np.where(loc_raster == loc_id)
        cx = float(np.mean(xs))
        cy = float(np.mean(ys))
        u_bp = int(round((cx / (w - 1)) * 10000.0))
        v_bp = int(round((cy / (h - 1)) * 10000.0))
        loc_entries.append(
            f'        (id: LocationId({loc_id}), key: "{loc["key"]}", state_id: StateId({s_idx}), '
            f'terrain_id: TerrainId({int(loc["terrain"])}), centroid_u_bp: {u_bp}, centroid_v_bp: {v_bp}, '
            f'x: {int(round(cx))}, y: {int(round(cy))}, is_state_capital: {"true" if loc["capital"] else "false"}, impassable: false),'
        )

    for offset, imp in enumerate(cfg["impassables"]):
        loc_id = playable_count + offset
        s_idx = impassable_states[offset]
        ys, xs = np.where(loc_raster == loc_id)
        cx = float(np.mean(xs))
        cy = float(np.mean(ys))
        u_bp = int(round((cx / (w - 1)) * 10000.0))
        v_bp = int(round((cy / (h - 1)) * 10000.0))
        loc_entries.append(
            f'        (id: LocationId({loc_id}), key: "{imp["key"]}", state_id: StateId({s_idx}), '
            f'terrain_id: TerrainId(6), centroid_u_bp: {u_bp}, centroid_v_bp: {v_bp}, '
            f'x: {int(round(cx))}, y: {int(round(cy))}, is_state_capital: false, impassable: true),'
        )

    state_entries = []
    for s_idx, st in enumerate(cfg["states"]):
        ys, xs = np.where(state_raster == s_idx)
        cx = float(np.mean(xs))
        cy = float(np.mean(ys))
        u_bp = int(round((cx / (w - 1)) * 10000.0))
        v_bp = int(round((cy / (h - 1)) * 10000.0))
        state_entries.append(
            f'        (id: StateId({s_idx}), key: "{st["key"]}", macro_region_id: MacroRegionId({int(st["macro_region_id"])}), '
            f'capital_location_id: LocationId({state_cap_loc[s_idx]}), centroid_u_bp: {u_bp}, centroid_v_bp: {v_bp}),'
        )

    edge_entries = [
        f"        (a: LocationId({u}), b: LocationId({v}), cost: {cost}, flags: {flags}),"
        for (u, v, cost, flags) in edges
    ]

    ron_text = "\n".join(
        [
            "(",
            f"    width: {w},",
            f"    height: {h},",
            f"    macro_region_count: 8,",
            "    states: [",
            *state_entries,
            "    ],",
            "    locations: [",
            *loc_entries,
            "    ],",
            "    edges: [",
            *edge_entries,
            "    ],",
            ")",
            "",
        ]
    )
    out_path.write_text(ron_text, encoding="utf-8")


def main() -> None:
    repo_root = Path(__file__).resolve().parents[2]
    geojson_path = repo_root / "tools" / "map-compiler" / "sources" / "mexico_states.geojson"
    seeds_path = repo_root / "data" / "maps" / "mexico" / "seeds.ron"
    out_dir = repo_root / "data" / "maps" / "mexico"
    out_dir.mkdir(parents=True, exist_ok=True)

    cfg = parse_seeds_ron(seeds_path)
    assert len(cfg["states"]) == 32, f"Expected 32 states, got {len(cfg['states'])}"
    assert len(cfg["locations"]) == 80, f"Expected 80 playable locations, got {len(cfg['locations'])}"

    state_raster = rasterize_states(geojson_path, cfg)
    loc_raster, capital_pixels = build_voronoi_locations(state_raster, cfg)
    impassable_states = carve_impassables(loc_raster, state_raster, capital_pixels, cfg)
    height_u16 = build_heightmap(state_raster, loc_raster, cfg)
    borders_sdf = build_borders_sdf(loc_raster, state_raster)
    edges = extract_dual_mesh_edges(loc_raster, cfg)

    # Verify every location (0..83) has pixels and major cities pick cleanly
    total_locs = len(cfg["locations"]) + len(cfg["impassables"])
    min_px = 10**9
    for loc_id in range(total_locs):
        cnt = int(np.sum(loc_raster == loc_id))
        if cnt == 0:
            raise RuntimeError(f"LocationId({loc_id}) has 0 pixels after carving!")
        min_px = min(min_px, cnt)

    # 1. Raw binary `map_ids.r16ui` (little-endian u16) for < 5ms Rust loading
    (out_dir / "map_ids.r16ui").write_bytes(loc_raster.astype("<u2").tobytes())

    # 2. Lossless `map_ids.png` (`RGBA8`: R=id_lo, G=id_hi, B=state_id, A=255 land / 0 water)
    h, w = loc_raster.shape
    rgba = np.zeros((h, w, 4), dtype=np.uint8)
    land = loc_raster != NO_LOCATION_ID
    rgba[:, :, 0] = (loc_raster & 0xFF).astype(np.uint8)
    rgba[:, :, 1] = ((loc_raster >> 8) & 0xFF).astype(np.uint8)
    rgba[:, :, 2] = np.where(land, state_raster, 255).astype(np.uint8)
    rgba[:, :, 3] = np.where(land, 255, 0).astype(np.uint8)
    Image.fromarray(rgba, mode="RGBA").save(out_dir / "map_ids.png", optimize=True)

    # 3. Raw `heightmap.r16` + 8-bit smooth `heightmap.png` (Godot Image.load_from_file compatible)
    (out_dir / "heightmap.r16").write_bytes(height_u16.astype("<u2").tobytes())
    height_u8 = (height_u16 >> 8).astype(np.uint8)
    Image.fromarray(height_u8, mode="L").save(out_dir / "heightmap.png", optimize=True)

    # 4. Precomputed 3-channel SDF `borders_sdf.png`
    Image.fromarray(borders_sdf, mode="RGB").save(out_dir / "borders_sdf.png", optimize=True)

    # 5. Compiled `map_meta.ron`
    write_map_meta_ron(
        out_dir / "map_meta.ron", loc_raster, state_raster, impassable_states, edges, cfg
    )

    # Print city UV verification report
    city_checks = [
        ("loc_cdmx", -99.13, 19.43),
        ("loc_monterrey", -100.31, 25.68),
        ("loc_guadalajara", -103.35, 20.67),
        ("loc_veracruz", -96.13, 19.17),
        ("loc_merida", -89.62, 20.97),
        ("loc_tijuana", -117.03, 32.51),
    ]
    key_by_id = [l["key"] for l in cfg["locations"]] + [i["key"] for i in cfg["impassables"]]
    print(
        f"[map-compiler] OK: {w}x{h} | states=32 | playable=80 | impassables=4 | "
        f"edges={len(edges)} | min_cell_px={min_px}"
    )
    for expected_key, lon, lat in city_checks:
        px, py = lonlat_to_px(lon, lat, cfg)
        ix, iy = int(round(px)), int(round(py))
        got_id = int(loc_raster[iy, ix])
        got_key = key_by_id[got_id] if got_id < len(key_by_id) else "OCEAN"
        u = px / (w - 1)
        v = py / (h - 1)
        status = "OK" if got_key == expected_key else f"MISMATCH({got_key})"
        print(f"  city {expected_key:<16} uv=({u:.4f}, {v:.4f}) -> id={got_id:2d} [{status}]")


if __name__ == "__main__":
    main()
