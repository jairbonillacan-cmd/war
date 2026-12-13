#!/usr/bin/env python3
"""
Mexico GIS Map Compiler for Kuro Engine (Total Horizon — Devand, T-09 / ADR-003).

Reads official 32-state Mexico GeoJSON, `data/maps/mexico/seeds.ron`, and
`data/terrain/terrains.ron`, performs Constrained Voronoi + 2 Lloyd Relaxation passes
(Red Blob Games), carves 4 Sierra Madre impassable ridges, builds a realistic Mexican 16-bit
elevation heightmap, computes 3-channel Euclidean SDF borders (`borders_sdf.png`), extracts
a Dual Mesh CSR adjacency graph, verifies 100% land connectivity and raster parity, and
writes all binary/image/RON outputs to `data/maps/mexico/`.
"""

from __future__ import annotations

import json
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

from map_fields import build_borders_sdf, build_heightmap
from map_graph import extract_dual_mesh_edges, verify_map_ids_parity, write_map_meta_ron
from mexico_satellite import build_satellite_terrain_pack
from map_inputs import (
    BIT_RAIL,
    NO_LOCATION_ID,
    lonlat_to_px,
    parse_seeds_ron,
    parse_terrain_table,
)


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
            if area < 4.0 * ((w / 1024.0) ** 2) and len(raw_polys) > 1:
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
    for s_idx, st in enumerate(cfg["states"]):
        if int(np.sum(raster == s_idx)) == 0:
            raise RuntimeError(f"State {st['key']} rasterized to 0 pixels!")
    return raster


def build_voronoi_locations(
    state_raster: np.ndarray, cfg: dict
) -> tuple[np.ndarray, list[tuple[int, int]]]:
    """Subdivides each of the 32 states via Constrained Voronoi + 2 Lloyd Relaxation passes."""
    h, w = state_raster.shape
    loc_raster = np.full((h, w), NO_LOCATION_ID, dtype=np.uint16)
    state_key_to_idx = {s["key"]: idx for idx, s in enumerate(cfg["states"])}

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
                anchor = 0.80 if is_cap[k] else 0.55
                nx = anchor * ox + (1.0 - anchor) * cx
                ny = anchor * oy + (1.0 - anchor) * cy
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

    def apply_capital_protection(mask: np.ndarray) -> None:
        for px, py in cap_set:
            if 0 <= py < h and 0 <= px < w:
                pad = max(2, int(round(2.0 * (w / 1024.0))))
                mask[max(0, py - pad) : min(h, py + pad + 1), max(0, px - pad) : min(w, px + pad + 1)] = False

    scale = w / 1024.0
    for offset, imp in enumerate(cfg["impassables"]):
        imp_id = base_id + offset
        s_idx = state_key_to_idx[imp["state_key"]]
        impassable_states.append(s_idx)

        cx, cy = lonlat_to_px(imp["lon"], imp["lat"], cfg)
        rad = float(imp["radius_px"]) * scale
        # Elongated NW-SE cordillera ellipse matching Mexico's Sierra Madre orientation
        dx = xx - cx
        dy = yy - cy
        angle = math.radians(32.0)
        rx = dx * math.cos(angle) + dy * math.sin(angle)
        ry = -dx * math.sin(angle) + dy * math.cos(angle)
        ell = (rx / (rad * 0.72)) ** 2 + (ry / (rad * 1.45)) ** 2
        mask = (ell <= 1.0) & (state_raster == s_idx)
        apply_capital_protection(mask)

        if int(np.sum(mask)) < 8:
            # Fallback small disk inside state, keeping the same capital protection
            mask = ((dx * dx + dy * dy) <= (rad * rad)) & (state_raster == s_idx)
            apply_capital_protection(mask)
        loc_raster[mask] = imp_id

    return impassable_states


def main() -> None:
    repo_root = Path(__file__).resolve().parents[2]
    geojson_path = repo_root / "tools" / "map-compiler" / "sources" / "mexico_states.geojson"
    seeds_path = repo_root / "data" / "maps" / "mexico" / "seeds.ron"
    terrains_path = repo_root / "data" / "terrain" / "terrains.ron"
    out_dir = repo_root / "data" / "maps" / "mexico"
    out_dir.mkdir(parents=True, exist_ok=True)

    cfg = parse_seeds_ron(seeds_path)
    terrain_costs, impassable_terrain_id = parse_terrain_table(terrains_path)
    assert len(cfg["states"]) == 32, f"Expected 32 states, got {len(cfg['states'])}"
    assert len(cfg["locations"]) == 80, f"Expected 80 playable locations, got {len(cfg['locations'])}"

    state_raster = rasterize_states(geojson_path, cfg)
    loc_raster, capital_pixels = build_voronoi_locations(state_raster, cfg)
    impassable_states = carve_impassables(loc_raster, state_raster, capital_pixels, cfg)
    raw_gis_dir = repo_root / "data" / "raw_gis"
    sat_pack = build_satellite_terrain_pack(raw_gis_dir, state_raster, cfg)
    if sat_pack is not None:
        height_u16, terrain_normal_rgb, terrain_splat_rgba = sat_pack
    else:
        height_u16 = build_heightmap(state_raster, loc_raster, cfg)
        terrain_normal_rgb = None
        terrain_splat_rgba = None
    borders_sdf = build_borders_sdf(loc_raster, state_raster)
    edges = extract_dual_mesh_edges(loc_raster, cfg, terrain_costs, impassable_terrain_id)

    total_locs = len(cfg["locations"]) + len(cfg["impassables"])
    min_px = 10**9
    for loc_id in range(total_locs):
        cnt = int(np.sum(loc_raster == loc_id))
        if cnt == 0:
            raise RuntimeError(f"LocationId({loc_id}) has 0 pixels after carving!")
        min_px = min(min_px, cnt)

    # 1. Raw binary `map_ids.r16ui` (little-endian u16) for < 5ms Rust loading
    r16_path = out_dir / "map_ids.r16ui"
    r16_path.write_bytes(loc_raster.astype("<u2").tobytes())

    # 2. Lossless `map_ids.png` (`RGBA8`: R=id_lo, G=id_hi, B=state_id, A=255 land / 0 water)
    h, w = loc_raster.shape
    rgba = np.zeros((h, w, 4), dtype=np.uint8)
    land = loc_raster != NO_LOCATION_ID
    rgba[:, :, 0] = (loc_raster & 0xFF).astype(np.uint8)
    rgba[:, :, 1] = ((loc_raster >> 8) & 0xFF).astype(np.uint8)
    rgba[:, :, 2] = np.where(land, state_raster, 255).astype(np.uint8)
    rgba[:, :, 3] = np.where(land, 255, 0).astype(np.uint8)
    png_path = out_dir / "map_ids.png"
    Image.fromarray(rgba, mode="RGBA").save(png_path, optimize=True)
    verify_map_ids_parity(r16_path, png_path, (h, w), total_locs)

    # 3. Raw `heightmap.r16` (16-bit u16 LE) + 8-bit preview `heightmap.png` + real satellite normal & splat
    (out_dir / "heightmap.r16").write_bytes(height_u16.astype("<u2").tobytes())
    height_u8 = (height_u16 >> 8).astype(np.uint8)
    Image.fromarray(height_u8, mode="L").save(out_dir / "heightmap.png", optimize=True)
    if terrain_normal_rgb is not None:
        Image.fromarray(terrain_normal_rgb, mode="RGB").save(out_dir / "terrain_normal.png", optimize=True)
    if terrain_splat_rgba is not None:
        Image.fromarray(terrain_splat_rgba, mode="RGBA").save(out_dir / "terrain_splat.png", optimize=True)

    # 4. Precomputed 3-channel SDF `borders_sdf.png`
    Image.fromarray(borders_sdf, mode="RGB").save(out_dir / "borders_sdf.png", optimize=True)

    # 5. Compiled `map_meta.ron`
    write_map_meta_ron(
        out_dir / "map_meta.ron",
        loc_raster,
        state_raster,
        impassable_states,
        edges,
        cfg,
        impassable_terrain_id,
    )

    rail_edges = sum(1 for _u, _v, _c, flags in edges if flags & BIT_RAIL)
    city_checks = [
        ("loc_cdmx", -99.13, 19.43),
        ("loc_monterrey", -100.31, 25.68),
        ("loc_guadalajara", -103.35, 20.67),
        ("loc_veracruz", -96.13, 19.17),
        ("loc_merida", -89.62, 20.97),
        ("loc_tijuana", -117.03, 32.51),
    ]
    key_by_id = [loc["key"] for loc in cfg["locations"]] + [imp["key"] for imp in cfg["impassables"]]
    print(
        f"[map-compiler] OK: {w}x{h} | states={len(cfg['states'])} | playable={len(cfg['locations'])} | "
        f"impassables={len(cfg['impassables'])} | edges={len(edges)} | rail={rail_edges} | min_cell_px={min_px}"
    )
    for expected_key, lon, lat in city_checks:
        px, py = lonlat_to_px(lon, lat, cfg)
        ix, iy = int(round(px)), int(round(py))
        got_id = int(loc_raster[iy, ix])
        got_key = key_by_id[got_id] if got_id < len(key_by_id) else "OCEAN"
        u, v = px / (w - 1), py / (h - 1)
        status = "OK" if got_key == expected_key else f"MISMATCH({got_key})"
        print(f"  city {expected_key:<16} uv=({u:.4f}, {v:.4f}) -> id={got_id:2d} [{status}]")


if __name__ == "__main__":
    main()
