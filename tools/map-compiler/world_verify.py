"""Disk read-back verification for compiled `data/maps/world_mvp/` artifacts."""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import binary_dilation, label

from world_fields import NO_LOCATION_ID

WORLD_W = 8192
WORLD_H = 4096

MAJOR_COUNTRY_CHECKS: list[tuple[str, int, int]] = [
    ("USA", -9850, 3980),
    ("CAN", -10630, 5610),
    ("GTM", -9050, 1550),
    ("BLZ", -8875, 1720),
    ("CUB", -7950, 2200),
    ("BRA", -5190, -1420),
    ("ESP", -370, 4040),
    ("FRA", 220, 4660),
    ("GBR", -150, 5280),
    ("DEU", 1045, 5115),
    ("RUS", 3760, 5575),
    ("CHN", 11640, 3990),
    ("IND", 7720, 2860),
    ("JPN", 13970, 3570),
    ("AUS", 13400, -2500),
    ("ATA", 2000, -8200),
]

MEXICO_INTERIOR_CHECKS: list[tuple[str, int, int]] = [
    ("CDMX", -9913, 1943),
    ("Monterrey", -10031, 2568),
    ("Guadalajara", -10335, 2067),
]


def write_world_meta_ron(path: Path, inset: dict[str, int], countries: list[dict]) -> None:
    """Writes pure-integer `data/maps/world_mvp/world_meta.ron` (zero floats)."""
    lines = [
        "(",
        f"    width: {WORLD_W},",
        f"    height: {WORLD_H},",
        "    mexico_inset: (",
        f"        lon_min_x100: {inset['lon_min_x100']},",
        f"        lon_max_x100: {inset['lon_max_x100']},",
        f"        lat_min_x100: {inset['lat_min_x100']},",
        f"        lat_max_x100: {inset['lat_max_x100']},",
        f"        base_count: {inset['base_count']},",
        "    ),",
        "    countries: [",
    ]
    for c in countries:
        r, g, b = c["color_rgb"]
        lines.append(
            f'        (id: {c["id"]}, iso_a3: "{c["iso_a3"]}", key: "{c["key"]}", '
            f'continent_key: "{c["continent_key"]}", '
            f'centroid_lon_x100: {c["centroid_lon_x100"]}, '
            f'centroid_lat_x100: {c["centroid_lat_x100"]}, '
            f'color_rgb: ({r}, {g}, {b}), '
            f'terrain_id: {c["terrain_id"]}, area_px: {c["area_px"]}),'
        )
    lines.append("    ],")
    lines.append(")")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def pick_world_px(lon_x100: int, lat_x100: int, mode: str = "floor") -> tuple[int, int]:
    """Maps integer lon_x100/lat_x100 to 4096x2048 pixel index (floor or round-(W-1))."""
    u = (lon_x100 / 100.0 + 180.0) / 360.0
    v = (90.0 - lat_x100 / 100.0) / 180.0
    if mode == "floor":
        rx = min(WORLD_W - 1, max(0, int(math.floor(u * WORLD_W))))
        ry = min(WORLD_H - 1, max(0, int(math.floor(v * WORLD_H))))
    else:
        rx = min(WORLD_W - 1, max(0, int(round(u * (WORLD_W - 1)))))
        ry = min(WORLD_H - 1, max(0, int(round(v * (WORLD_H - 1)))))
    return rx, ry


def _verify_mexico_composite_seam(
    repo_root: Path,
    disk_ids: np.ndarray,
    full_ne_land: np.ndarray,
    inset: dict[str, int],
) -> None:
    """Proves ZERO ocean slivers along USA/GTM/BLZ borders when compositing Mexico inset."""
    mex_rgba = np.array(Image.open(repo_root / "data" / "maps" / "mexico" / "map_ids.png"))
    mh, mw = mex_rgba.shape[:2]
    mex_land = mex_rgba[:, :, 3] > 127

    lon_min = inset["lon_min_x100"] / 100.0
    lon_max = inset["lon_max_x100"] / 100.0
    lat_min = inset["lat_min_x100"] / 100.0
    lat_max = inset["lat_max_x100"] / 100.0

    x0, y0 = pick_world_px(inset["lon_min_x100"], inset["lat_max_x100"], "floor")
    x1, y1 = pick_world_px(inset["lon_max_x100"], inset["lat_min_x100"], "floor")

    yy, xx = np.mgrid[y0 : y1 + 1, x0 : x1 + 1]
    lon = -180.0 + ((xx + 0.5) / WORLD_W) * 360.0
    lat = 90.0 - ((yy + 0.5) / WORLD_H) * 180.0
    mu = (lon - lon_min) / (lon_max - lon_min)
    mv = (lat_max - lat) / (lat_max - lat_min)
    in_box = (mu >= 0.0) & (mu <= 1.0) & (mv >= 0.0) & (mv <= 1.0)
    mx = np.clip(np.floor(mu * mw).astype(int), 0, mw - 1)
    my = np.clip(np.floor(mv * mh).astype(int), 0, mh - 1)
    inset_land = np.where(in_box, mex_land[my, mx], False)

    sub_world_land = disk_ids[y0 : y1 + 1, x0 : x1 + 1] != NO_LOCATION_ID
    sub_ne_land = full_ne_land[y0 : y1 + 1, x0 : x1 + 1]
    comp = inset_land | sub_world_land
    ocean_lbl, _ = label(~comp)
    border_lbls = (
        set(ocean_lbl[0, :].tolist())
        | set(ocean_lbl[-1, :].tolist())
        | set(ocean_lbl[:, 0].tolist())
        | set(ocean_lbl[:, -1].tolist())
    )
    enclosed = (~comp) & (~np.isin(ocean_lbl, list(border_lbls)))
    adj_inset = binary_dilation(inset_land, iterations=1)
    adj_world = binary_dilation(sub_world_land, iterations=1)
    slivers = int(np.sum(enclosed & adj_inset & adj_world & sub_ne_land))
    if slivers != 0:
        raise RuntimeError(f"Mexico border seam check failed: {slivers} enclosed ocean slivers remain!")
    print("[world-compiler] Mexico border composite seam check: 0 enclosed border slivers OK")


def verify_world_outputs(
    repo_root: Path,
    out_dir: Path,
    countries: list[dict],
    inset: dict[str, int],
    full_ne_land: np.ndarray,
) -> None:
    """Re-reads all compiled rasters from disk and enforces strict geometric invariants."""
    rgba = np.array(Image.open(out_dir / "world_ids.png"))
    if rgba.shape != (WORLD_H, WORLD_W, 4):
        raise RuntimeError(f"Unexpected world_ids.png shape: {rgba.shape}")
    disk_ids = rgba[:, :, 0].astype(np.uint16) | (rgba[:, :, 1].astype(np.uint16) << 8)
    alpha = rgba[:, :, 3]

    land_mask = alpha == 255
    ocean_mask = alpha == 0
    if not np.all(land_mask | ocean_mask):
        raise RuntimeError("world_ids.png contains non-binary alpha values!")
    if np.any(disk_ids[ocean_mask] != NO_LOCATION_ID):
        raise RuntimeError("Ocean/Mexico interior pixels must encode 0xFFFF!")
    max_id = inset["base_count"] + len(countries)
    if np.any((disk_ids[land_mask] < inset["base_count"]) | (disk_ids[land_mask] >= max_id)):
        raise RuntimeError("Foreign land pixel ID out of [base_count, base_count + N)!")

    # Every single country's centroid MUST pick back to its exact ID in both floor & round modes.
    id_to_iso = {c["id"]: c["iso_a3"] for c in countries}
    for c in countries:
        for mode in ("floor", "round"):
            rx, ry = pick_world_px(c["centroid_lon_x100"], c["centroid_lat_x100"], mode)
            got = int(disk_ids[ry, rx])
            if got != c["id"] or int(alpha[ry, rx]) != 255:
                raise RuntimeError(
                    f"Disk centroid mismatch for {c['iso_a3']} ({mode}): expected {c['id']}, got {got}"
                )

    print("[world-compiler] Major country pick verification:")
    for expected_iso, lon_x100, lat_x100 in MAJOR_COUNTRY_CHECKS:
        rx, ry = pick_world_px(lon_x100, lat_x100, "floor")
        got_id = int(disk_ids[ry, rx])
        got_iso = id_to_iso.get(got_id, "OCEAN")
        if got_iso != expected_iso:
            raise RuntimeError(
                f"Major pick failed for {expected_iso} at ({lon_x100},{lat_x100}): got {got_iso} ({got_id})"
            )
        print(f"  {expected_iso} ({lon_x100/100:7.2f}, {lat_x100/100:6.2f}) -> px=({rx:4d},{ry:4d}) id={got_id:3d} OK")

    for name, lon_x100, lat_x100 in MEXICO_INTERIOR_CHECKS:
        rx, ry = pick_world_px(lon_x100, lat_x100, "floor")
        if int(alpha[ry, rx]) != 0 or int(disk_ids[ry, rx]) != NO_LOCATION_ID:
            raise RuntimeError(f"Mexico interior {name} was not transparent on world_ids.png!")

    _verify_mexico_composite_seam(repo_root, disk_ids, full_ne_land, inset)

    sdf = np.array(Image.open(out_dir / "world_borders_sdf.png"))
    hmap = np.array(Image.open(out_dir / "world_heightmap.png"))
    if sdf.shape != (WORLD_H, WORLD_W, 3):
        raise RuntimeError(f"Unexpected world_borders_sdf.png shape: {sdf.shape}")
    if hmap.shape != (WORLD_H // 2, WORLD_W // 2):
        raise RuntimeError(f"Unexpected world_heightmap.png shape: {hmap.shape}")
    sdf_seam = int(np.max(np.abs(sdf[:, 0].astype(np.int16) - sdf[:, -1].astype(np.int16))))
    hmap_seam = int(np.max(np.abs(hmap[:, 0].astype(np.int16) - hmap[:, -1].astype(np.int16))))
    print(f"[world-compiler] Antimeridian seam max-diff: sdf={sdf_seam}, heightmap={hmap_seam}")
    if sdf_seam > 22 or hmap_seam > 8:
        raise RuntimeError(f"Antimeridian seam too large: sdf={sdf_seam}, heightmap={hmap_seam}")
