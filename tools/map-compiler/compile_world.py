#!/usr/bin/env python3
"""
Global Simple World Map Compiler for Kuro Engine (Total Horizon — Devand, Stage A).

Compiles Natural Earth 50m countries (`ne_50m_admin_0_countries.geojson`) into a
4096x2048 equirectangular global layer paired seamlessly with the 84-location
high-detail Mexico inset (`data/maps/mexico/`):
  - `data/maps/world_mvp/world_ids.png`         (4096x2048 RGBA8 lossless ID map)
  - `data/maps/world_mvp/world_borders_sdf.png` (4096x2048 RGB8 wrapped border/coast SDF)
  - `data/maps/world_mvp/world_heightmap.png`   (2048x1024 L8 wrapped global relief)
  - `data/maps/world_mvp/world_meta.ron`        (pure integer lon/lat x100 metadata)
And updates `data/localization/{en,es}.ron` with exact 100% key parity.
"""

from __future__ import annotations

import hashlib
import json
import math
import re
import urllib.request
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt, label

from map_inputs import parse_seeds_ron
from world_catalog import (
    MERGE_TO,
    assign_country_colors,
    resolve_continent_key,
    resolve_names,
    resolve_terrain_id,
    slugify_country_key,
)
from world_fields import NO_LOCATION_ID, build_world_borders_sdf, build_world_heightmap, wrapped_edt
from world_l10n import update_world_localization
from world_verify import pick_world_px, verify_world_outputs, write_world_meta_ron

NE50M_URL = (
    "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/"
    "master/geojson/ne_50m_admin_0_countries.geojson"
)
WORLD_W = 4096
WORLD_H = 2048
MIN_COUNTRY_PX = 3
MEXICO_DILATE_PX = 3.0


def ensure_ne50m_geojson(dst: Path) -> Path:
    """Downloads Natural Earth 50m countries GeoJSON into gitignored raw_gis if missing."""
    if dst.exists() and dst.stat().st_size > 1_000_000:
        return dst
    dst.parent.mkdir(parents=True, exist_ok=True)
    urllib.request.urlretrieve(NE50M_URL, dst)
    return dst


def verify_mexico_inset_config(repo_root: Path) -> dict[str, int]:
    """Reads Mexico seeds & map_meta to verify exact inset bbox and base_count=84."""
    seeds_path = repo_root / "data" / "maps" / "mexico" / "seeds.ron"
    meta_path = repo_root / "data" / "maps" / "mexico" / "map_meta.ron"
    cfg = parse_seeds_ron(seeds_path)

    seed_count = len(cfg["locations"]) + len(cfg["impassables"])
    meta_raw = meta_path.read_text(encoding="utf-8")
    meta_loc_ids = re.findall(r"\bid:\s*LocationId\(\d+\)", meta_raw)
    if seed_count != 84 or len(meta_loc_ids) != 84:
        raise RuntimeError(
            f"Expected 84 Mexico locations, got seeds={seed_count}, meta={len(meta_loc_ids)}"
        )

    inset = {
        "lon_min_x100": int(round(cfg["lon_min"] * 100.0)),
        "lon_max_x100": int(round(cfg["lon_max"] * 100.0)),
        "lat_min_x100": int(round(cfg["lat_min"] * 100.0)),
        "lat_max_x100": int(round(cfg["lat_max"] * 100.0)),
        "base_count": seed_count,
    }
    expected = {
        "lon_min_x100": -11850,
        "lon_max_x100": -8650,
        "lat_min_x100": 1400,
        "lat_max_x100": 3300,
        "base_count": 84,
    }
    if inset != expected:
        raise RuntimeError(f"Mexico inset mismatch: got {inset}, expected {expected}")
    return inset


def lonlat_to_world_px(lon: float, lat: float) -> tuple[float, float]:
    """Projects equirectangular (lon, lat) onto 4096x2048 pixel space (texel center at +0.5)."""
    u = (lon + 180.0) / 360.0
    v = (90.0 - lat) / 180.0
    return u * WORLD_W, v * WORLD_H


def _ring_area(pts: list[tuple[float, float]]) -> float:
    n = len(pts)
    if n < 3:
        return 0.0
    acc = 0.0
    for i in range(n):
        x0, y0 = pts[i]
        x1, y1 = pts[(i + 1) % n]
        acc += x0 * y1 - x1 * y0
    return 0.5 * abs(acc)


def rasterize_world_countries(geojson_path: Path) -> tuple[np.ndarray, dict[str, dict], dict[int, str]]:
    """Rasterizes canonical NE50m countries (including temporary MEX) onto 4096x2048."""
    data = json.loads(geojson_path.read_text(encoding="utf-8"))
    polys_by_iso: dict[str, list[list[list[list[float]]]]] = {}
    props_by_iso: dict[str, dict] = {}

    for feat in data["features"]:
        props = feat["properties"]
        raw_iso = str(props["ADM0_A3"]).strip()
        canon_iso = MERGE_TO.get(raw_iso, raw_iso)
        if raw_iso == canon_iso:
            props_by_iso[canon_iso] = props
        geom = feat["geometry"]
        polys = [geom["coordinates"]] if geom["type"] == "Polygon" else geom["coordinates"]
        if canon_iso == "MEX":
            # Exclude distant Pacific islands (Guadalupe / Revillagigedo) omitted from
            # `data/maps/mexico/map_ids.png` so world SDF/heightmap never shows phantom rings.
            filtered = []
            for poly in polys:
                lons = [pt[0] for pt in poly[0]]
                lats = [pt[1] for pt in poly[0]]
                if max(lons) < -117.6 or (max(lons) < -108.0 and max(lats) < 20.5):
                    continue
                filtered.append(poly)
            polys = filtered
        polys_by_iso.setdefault(canon_iso, []).extend(polys)

    # Sort canonical groups by descending outer polygon area so enclaves draw last.
    area_by_iso: dict[str, float] = {}
    for iso, polys in polys_by_iso.items():
        area_by_iso[iso] = sum(
            _ring_area([lonlat_to_world_px(pt[0], pt[1]) for pt in poly[0]]) for poly in polys
        )
    draw_order = sorted(polys_by_iso.keys(), key=lambda iso: (-area_by_iso[iso], iso))

    canvas = np.full((WORLD_H, WORLD_W), -1, dtype=np.int32)
    idx_to_iso: dict[int, str] = {}

    for idx, iso in enumerate(draw_order):
        idx_to_iso[idx] = iso
        polys = polys_by_iso[iso]
        has_holes = any(len(poly) > 1 for poly in polys)
        if not has_holes:
            img = Image.new("L", (WORLD_W, WORLD_H), 0)
            draw = ImageDraw.Draw(img)
            for poly in polys:
                outer = [lonlat_to_world_px(pt[0], pt[1]) for pt in poly[0]]
                if len(outer) >= 3:
                    draw.polygon(outer, fill=1)
            mask = np.array(img, dtype=np.uint8) > 0
            canvas[mask] = idx
            continue

        # Order-independent per-polygon union of (outer \ holes) so merged enclaves fill holes.
        country_mask = np.zeros((WORLD_H, WORLD_W), dtype=bool)
        for poly in polys:
            outer = [lonlat_to_world_px(pt[0], pt[1]) for pt in poly[0]]
            if len(outer) < 3:
                continue
            xs = [p[0] for p in outer]
            ys = [p[1] for p in outer]
            x0 = max(0, int(math.floor(min(xs))) - 1)
            y0 = max(0, int(math.floor(min(ys))) - 1)
            x1 = min(WORLD_W, int(math.ceil(max(xs))) + 2)
            y1 = min(WORLD_H, int(math.ceil(max(ys))) + 2)
            bw, bh = x1 - x0, y1 - y0
            if bw <= 0 or bh <= 0:
                continue
            local = Image.new("L", (bw, bh), 0)
            ldraw = ImageDraw.Draw(local)
            ldraw.polygon([(px - x0, py - y0) for px, py in outer], fill=1)
            for hole in poly[1:]:
                hr = [(lonlat_to_world_px(pt[0], pt[1])[0] - x0, lonlat_to_world_px(pt[0], pt[1])[1] - y0) for pt in hole]
                if len(hr) >= 3:
                    ldraw.polygon(hr, fill=0)
            country_mask[y0:y1, x0:x1] |= np.array(local, dtype=np.uint8) > 0
        canvas[country_mask] = idx

    return canvas, props_by_iso, idx_to_iso


def apply_mexico_seam_trick(
    full_canvas: np.ndarray,
    iso_to_temp: dict[str, int],
) -> np.ndarray:
    """Dilates USA/GTM/BLZ 3px strictly into NE50m Mexico mask; clears Mexico interior."""
    out = full_canvas.copy()
    mex_id = iso_to_temp["MEX"]
    border_neighbors = [iso_to_temp["USA"], iso_to_temp["GTM"], iso_to_temp["BLZ"]]

    mex_mask = full_canvas == mex_id
    ys, xs = np.where(mex_mask)
    y0, y1 = max(0, int(ys.min()) - 8), min(WORLD_H, int(ys.max()) + 9)
    x0, x1 = max(0, int(xs.min()) - 8), min(WORLD_W, int(xs.max()) + 9)

    sub_full = full_canvas[y0:y1, x0:x1]
    sub_mex = sub_full == mex_id
    sub_nbr = np.isin(sub_full, border_neighbors)

    dist, (ny, nx) = distance_transform_edt(~sub_nbr, return_indices=True)
    dilate_here = sub_mex & (dist <= MEXICO_DILATE_PX)
    clear_here = sub_mex & (~dilate_here)

    sub_out = out[y0:y1, x0:x1]
    sub_out[dilate_here] = sub_full[ny[dilate_here], nx[dilate_here]]
    sub_out[clear_here] = -1
    out[y0:y1, x0:x1] = sub_out
    return out


def extract_adjacency(world_ids: np.ndarray, id_to_iso: dict[int, str]) -> dict[str, set[str]]:
    """Extracts 4-connected + antimeridian-wrapped country adjacency from the final ID grid."""
    adj: dict[str, set[str]] = {iso: set() for iso in id_to_iso.values()}
    land = world_ids != NO_LOCATION_ID

    right_ids = np.roll(world_ids, -1, axis=1)
    right_land = np.roll(land, -1, axis=1)
    h_pairs = land & right_land & (world_ids != right_ids)
    for a, b in np.unique(
        np.stack([world_ids[h_pairs], right_ids[h_pairs]], axis=-1), axis=0
    ).tolist():
        ia, ib = id_to_iso[a], id_to_iso[b]
        adj[ia].add(ib)
        adj[ib].add(ia)

    v_pairs = land[:-1, :] & land[1:, :] & (world_ids[:-1, :] != world_ids[1:, :])
    for a, b in np.unique(
        np.stack([world_ids[:-1, :][v_pairs], world_ids[1:, :][v_pairs]], axis=-1), axis=0
    ).tolist():
        ia, ib = id_to_iso[a], id_to_iso[b]
        adj[ia].add(ib)
        adj[ib].add(ia)

    return adj


def _dual_mode_coord_x100(px: int, size: int, min_deg: float, span_deg: float, invert: bool) -> int:
    """Computes integer deg*100 inside the intersection of floor(u*N) and round(u*(N-1)) cells."""
    lo = max(px / size, (px - 0.5) / (size - 1))
    hi = min((px + 1) / size, (px + 0.5) / (size - 1))
    u = 0.5 * (lo + hi)
    deg = (min_deg + span_deg - u * span_deg) if invert else (min_deg + u * span_deg)
    return int(round(deg * 100.0))


def compute_interior_centroid(
    world_ids: np.ndarray,
    cid: int,
    iso_a3: str,
) -> tuple[int, int]:
    """Finds a guaranteed interior Pole-of-Inaccessibility pixel and returns (lon_x100, lat_x100)."""
    mask = world_ids == cid
    ys, xs = np.where(mask)
    if len(xs) == 0:
        raise RuntimeError(f"Country {iso_a3} (id={cid}) has 0 pixels!")

    touches_wrap = (xs.min() == 0) and (xs.max() == WORLD_W - 1)
    if touches_wrap:
        edt_mask = mask.copy()
        # Keep polar landmasses (Antarctica) centered away from the -90° globe pole singularity.
        if iso_a3 == "ATA":
            edt_mask[-1, :] = False
        dist_sub = wrapped_edt(edt_mask, pad=64)
        mask_sub = mask
        x0, y0 = 0, 0
    else:
        y0 = max(0, int(ys.min()) - 2)
        y1 = min(WORLD_H, int(ys.max()) + 3)
        x0 = max(0, int(xs.min()) - 2)
        x1 = min(WORLD_W, int(xs.max()) + 3)
        mask_sub = mask[y0:y1, x0:x1]
        dist_sub = distance_transform_edt(mask_sub)

    max_d = float(np.max(dist_sub))
    best_mask = mask_sub & (dist_sub >= max_d - 1e-6)
    bys, bxs = np.where(best_mask)
    if len(bxs) == 1:
        px, py = x0 + int(bxs[0]), y0 + int(bys[0])
    else:
        labeled, n_comp = label(mask_sub)
        if n_comp > 1:
            comp_ids = labeled[bys, bxs]
            comp_sizes = np.bincount(labeled.ravel())
            comp_sizes[0] = 0
            best_size = int(np.max(comp_sizes[comp_ids]))
            keep = comp_sizes[comp_ids] == best_size
            bys, bxs = bys[keep], bxs[keep]
        mx, my = float(np.median(bxs)), float(np.median(bys))
        d2 = (bxs - mx) ** 2 + (bys - my) ** 2
        best_i = int(np.argmin(d2))
        px, py = x0 + int(bxs[best_i]), y0 + int(bys[best_i])

    lon_x100 = max(-17999, min(17999, _dual_mode_coord_x100(px, WORLD_W, -180.0, 360.0, False)))
    lat_x100 = max(-8999, min(8999, _dual_mode_coord_x100(py, WORLD_H, -90.0, 180.0, True)))

    # Round-trip proof on BOTH texel-floor and round-(W-1) conventions.
    for round_mode in ("floor", "round"):
        rx, ry = pick_world_px(lon_x100, lat_x100, round_mode)
        if int(world_ids[ry, rx]) != cid:
            raise RuntimeError(
                f"Centroid round-trip failed for {iso_a3} (id={cid}) in {round_mode} mode: "
                f"({lon_x100}, {lat_x100}) -> ({rx}, {ry}) got {int(world_ids[ry, rx])}"
            )
    return lon_x100, lat_x100


def main() -> None:
    repo_root = Path(__file__).resolve().parents[2]
    raw_geojson = ensure_ne50m_geojson(
        repo_root / "data" / "raw_gis" / "ne_50m_admin_0_countries.geojson"
    )
    out_dir = repo_root / "data" / "maps" / "world_mvp"
    out_dir.mkdir(parents=True, exist_ok=True)

    inset = verify_mexico_inset_config(repo_root)
    base_id = inset["base_count"]

    full_canvas, props_by_iso, idx_to_iso = rasterize_world_countries(raw_geojson)
    iso_to_temp = {iso: idx for idx, iso in idx_to_iso.items()}

    # Filter foreign micro entities < MIN_COUNTRY_PX before computing SDF & final IDs.
    kept_foreign: list[str] = []
    for idx, iso in idx_to_iso.items():
        if iso == "MEX":
            continue
        cnt = int(np.sum(full_canvas == idx))
        if cnt < MIN_COUNTRY_PX:
            full_canvas[full_canvas == idx] = -1
        else:
            kept_foreign.append(iso)

    # Full raster (including temporary MEX) feeds crisp SDF & continuous global heightmap.
    full_u16 = np.where(full_canvas >= 0, full_canvas, NO_LOCATION_ID).astype(np.uint16)
    borders_sdf = build_world_borders_sdf(full_u16)
    heightmap_u8 = build_world_heightmap(full_canvas >= 0)

    # Apply seam-free Mexico border trick (3px neighbor dilation into NE50m MEX, clear interior).
    final_temp = apply_mexico_seam_trick(full_canvas, iso_to_temp)

    # Build deterministic sorted catalog with dense IDs starting at 84.
    catalog_rows: list[dict] = []
    seen_keys: set[str] = set()
    for iso in kept_foreign:
        props = props_by_iso[iso]
        en_name, es_name = resolve_names(iso, props)
        key = slugify_country_key(iso, en_name)
        if key in seen_keys:
            key = f"{key}_{iso.lower()}"
        seen_keys.add(key)
        catalog_rows.append(
            {
                "iso_a3": iso,
                "key": key,
                "en_name": en_name,
                "es_name": es_name,
                "continent_key": resolve_continent_key(iso, str(props["CONTINENT"])),
                "terrain_id": resolve_terrain_id(iso),
            }
        )
    catalog_rows.sort(key=lambda r: (r["iso_a3"], r["key"]))

    # Remap final_temp -> dense IDs 84..84+N-1 (0xFFFF for ocean & Mexico interior).
    remap_lut = np.full(len(idx_to_iso) + 1, NO_LOCATION_ID, dtype=np.uint16)
    id_to_iso: dict[int, str] = {}
    for offset, row in enumerate(catalog_rows):
        cid = base_id + offset
        row["id"] = cid
        id_to_iso[cid] = row["iso_a3"]
        remap_lut[iso_to_temp[row["iso_a3"]]] = cid

    world_ids = np.where(
        final_temp >= 0,
        remap_lut[np.maximum(final_temp, 0)],
        NO_LOCATION_ID,
    ).astype(np.uint16)

    adj = extract_adjacency(world_ids, id_to_iso)
    colors = assign_country_colors([r["iso_a3"] for r in catalog_rows], adj)

    country_l10n: dict[str, tuple[str, str]] = {}
    for row in catalog_rows:
        cid = row["id"]
        row["area_px"] = int(np.sum(world_ids == cid))
        if row["area_px"] < MIN_COUNTRY_PX:
            raise RuntimeError(f"Country {row['iso_a3']} dropped below {MIN_COUNTRY_PX}px!")
        lon_x100, lat_x100 = compute_interior_centroid(world_ids, cid, row["iso_a3"])
        row["centroid_lon_x100"] = lon_x100
        row["centroid_lat_x100"] = lat_x100
        row["color_rgb"] = colors[row["iso_a3"]]
        country_l10n[row["key"]] = (row["en_name"], row["es_name"])

    # Write 4 world_mvp artifacts
    land = world_ids != NO_LOCATION_ID
    rgba = np.zeros((WORLD_H, WORLD_W, 4), dtype=np.uint8)
    rgba[:, :, 0] = (world_ids & 0xFF).astype(np.uint8)
    rgba[:, :, 1] = ((world_ids >> 8) & 0xFF).astype(np.uint8)
    rgba[:, :, 2] = 0
    rgba[:, :, 3] = np.where(land, 255, 0).astype(np.uint8)

    ids_path = out_dir / "world_ids.png"
    sdf_path = out_dir / "world_borders_sdf.png"
    hmap_path = out_dir / "world_heightmap.png"
    meta_path = out_dir / "world_meta.ron"

    Image.fromarray(rgba, mode="RGBA").save(ids_path, optimize=True)
    Image.fromarray(borders_sdf, mode="RGB").save(sdf_path, optimize=True)
    Image.fromarray(heightmap_u8, mode="L").save(hmap_path, optimize=True)
    write_world_meta_ron(meta_path, inset, catalog_rows)

    total_l10n = update_world_localization(repo_root / "data" / "localization", country_l10n)
    verify_world_outputs(repo_root, out_dir, catalog_rows, inset, full_canvas >= 0)

    print(
        f"[world-compiler] OK: {WORLD_W}x{WORLD_H} | countries={len(catalog_rows)} "
        f"(ids {base_id}..{base_id + len(catalog_rows) - 1}) | l10n_keys={total_l10n}"
    )
    for p in (ids_path, sdf_path, hmap_path, meta_path):
        sha = hashlib.sha256(p.read_bytes()).hexdigest()[:16]
        print(f"  {p.name:<24} {p.stat().st_size:8d} bytes  sha256={sha}...")


if __name__ == "__main__":
    main()
