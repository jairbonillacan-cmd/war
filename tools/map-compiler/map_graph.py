"""Dual-mesh edge extraction, RON metadata export, and raster parity verification."""

from __future__ import annotations

from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image

from map_inputs import BIT_IMPASSABLE, BIT_RAIL, BIT_RIVER, NO_LOCATION_ID, RAIL_CORRIDORS


def extract_dual_mesh_edges(
    loc_raster: np.ndarray,
    cfg: dict,
    terrain_costs: dict[int, int],
    impassable_terrain_id: int,
    rail_corridors: set[tuple[str, str]] | None = None,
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
    # Diagonal adjacency bridges 1-px pinch points (e.g., Colorado River delta / Baja-Sonora)
    record_pairs(loc_raster[:-1, :-1], loc_raster[1:, 1:])
    record_pairs(loc_raster[:-1, 1:], loc_raster[1:, :-1])

    key_by_id = [loc["key"] for loc in cfg["locations"]] + [
        imp["key"] for imp in cfg["impassables"]
    ]
    id_by_key = {k: i for i, k in enumerate(key_by_id)}

    # Validate every rail corridor maps to two distinct adjacent playable locations
    corridors = RAIL_CORRIDORS if rail_corridors is None else rail_corridors
    rail_pairs: set[tuple[int, int]] = set()
    for ka, kb in sorted(corridors):
        if ka not in id_by_key or kb not in id_by_key:
            raise ValueError(f"Unknown location key in RAIL_CORRIDORS: ({ka!r}, {kb!r})")
        u, v = id_by_key[ka], id_by_key[kb]
        if u == v or u >= playable_count or v >= playable_count:
            raise ValueError(f"Invalid rail corridor endpoints: ({ka!r}, {kb!r})")
        pair = (u, v) if u < v else (v, u)
        if pair in rail_pairs:
            raise ValueError(f"Duplicate rail corridor: ({ka!r}, {kb!r})")
        if pair not in adj_counts:
            raise ValueError(f"Non-adjacent rail corridor: ({ka!r}, {kb!r})")
        rail_pairs.add(pair)

    terrain_by_id = [int(loc["terrain"]) for loc in cfg["locations"]] + [
        impassable_terrain_id
    ] * len(cfg["impassables"])
    for loc_id, tid in enumerate(terrain_by_id[:playable_count]):
        if tid not in terrain_costs or tid == impassable_terrain_id:
            raise ValueError(f"Invalid playable terrain_id {tid} for {key_by_id[loc_id]}")
    impass_cost = terrain_costs[impassable_terrain_id]

    edges_map: dict[tuple[int, int], tuple[int, int]] = {}
    for (u, v), shared_px in adj_counts.items():
        if shared_px < 1:
            continue
        if u >= playable_count or v >= playable_count:
            edges_map[(u, v)] = (impass_cost, BIT_IMPASSABLE)
            continue
        base_cost = (terrain_costs[terrain_by_id[u]] + terrain_costs[terrain_by_id[v]]) // 2
        flags = 0
        if (u, v) in rail_pairs:
            flags |= BIT_RAIL
            base_cost = min(base_cost, 85)
        edges_map[(u, v)] = (base_cost, flags)

    # Ensure Bajio exclave corridor (Leon <-> Aguascalientes, Fed. 45D / Ferromex Bajio trunk)
    # stays connected inside Bloc 5 regardless of raster resolution so Aguascalientes never starves.
    for ka, kb in [("loc_leon", "loc_aguascalientes")]:
        if ka in id_by_key and kb in id_by_key:
            u, v = id_by_key[ka], id_by_key[kb]
            pair = (min(u, v), max(u, v))
            if pair not in edges_map:
                edges_map[pair] = (85, BIT_RAIL)

    # Verify 100% connectivity across all 80 playable locations via BFS from CDMX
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

    if len(visited) != playable_count:
        raise RuntimeError(f"Graph disconnected: {len(visited)}/{playable_count}")

    return [(u, v, cost, flags) for (u, v), (cost, flags) in sorted(edges_map.items())]


def write_map_meta_ron(
    out_path: Path,
    loc_raster: np.ndarray,
    state_raster: np.ndarray,
    impassable_states: list[int],
    edges: list[tuple[int, int, int, int]],
    cfg: dict,
    impassable_terrain_id: int,
) -> None:
    """Exports `data/maps/mexico/map_meta.ron` matching `kuro-map::loader::MapMetaFile`."""
    h, w = loc_raster.shape
    state_key_to_idx = {s["key"]: idx for idx, s in enumerate(cfg["states"])}
    playable_count = len(cfg["locations"])

    macro_ids = {int(st["macro_region_id"]) for st in cfg["states"]}
    if not macro_ids or min(macro_ids) < 0:
        raise ValueError(f"Invalid macro_region_id values: {sorted(macro_ids)}")
    macro_region_count = max(macro_ids) + 1

    loc_entries = []
    state_cap_loc = [0] * len(cfg["states"])

    for loc_id, loc in enumerate(cfg["locations"]):
        s_idx = state_key_to_idx[loc["state_key"]]
        if loc["capital"]:
            state_cap_loc[s_idx] = loc_id
        ys, xs = np.where(loc_raster == loc_id)
        cx, cy = float(np.mean(xs)), float(np.mean(ys))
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
        cx, cy = float(np.mean(xs)), float(np.mean(ys))
        u_bp = int(round((cx / (w - 1)) * 10000.0))
        v_bp = int(round((cy / (h - 1)) * 10000.0))
        loc_entries.append(
            f'        (id: LocationId({loc_id}), key: "{imp["key"]}", state_id: StateId({s_idx}), '
            f'terrain_id: TerrainId({impassable_terrain_id}), centroid_u_bp: {u_bp}, centroid_v_bp: {v_bp}, '
            f'x: {int(round(cx))}, y: {int(round(cy))}, is_state_capital: false, impassable: true),'
        )

    state_entries = []
    for s_idx, st in enumerate(cfg["states"]):
        ys, xs = np.where(state_raster == s_idx)
        cx, cy = float(np.mean(xs)), float(np.mean(ys))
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
            f"    macro_region_count: {macro_region_count},",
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


def verify_map_ids_parity(
    r16_path: Path, png_path: Path, expected_shape: tuple[int, int], total_locs: int
) -> None:
    """Self-checks that `map_ids.png` on disk decodes pixel-for-pixel identically to `map_ids.r16ui`."""
    h, w = expected_shape
    raw_ids = np.fromfile(r16_path, dtype="<u2")
    if raw_ids.size != h * w:
        raise RuntimeError(f"{r16_path.name} size mismatch: got {raw_ids.size}, expected {h * w}")
    r16_ids = raw_ids.reshape((h, w))

    with Image.open(png_path) as img:
        if img.mode != "RGBA" or img.size != (w, h):
            raise RuntimeError(f"{png_path.name} header mismatch: mode={img.mode}, size={img.size}")
        rgba = np.array(img, dtype=np.uint8)

    decoded_ids = rgba[:, :, 0].astype(np.uint16) | (rgba[:, :, 1].astype(np.uint16) << 8)
    mismatches = int(np.count_nonzero(decoded_ids != r16_ids))
    if mismatches != 0:
        raise RuntimeError(
            f"{png_path.name} vs {r16_path.name} parity failed: {mismatches} mismatched pixels"
        )

    expected_alpha = np.where(r16_ids != NO_LOCATION_ID, 255, 0).astype(np.uint8)
    if not np.array_equal(rgba[:, :, 3], expected_alpha):
        raise RuntimeError(f"{png_path.name} alpha mask disagrees with land/ocean pixels in {r16_path.name}")

    land_ids = decoded_ids[r16_ids != NO_LOCATION_ID]
    if land_ids.size == 0 or int(np.max(land_ids)) >= total_locs:
        raise RuntimeError(f"{png_path.name} contains out-of-range land LocationId >= {total_locs}")
