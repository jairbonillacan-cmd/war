"""Input parsing for the Mexico map compiler: seeds, terrain move costs, rail corridors."""

from __future__ import annotations

import re
from pathlib import Path

NO_LOCATION_ID = 0xFFFF
BIT_IMPASSABLE = 1 << 0
BIT_RIVER = 1 << 1
BIT_RAIL = 1 << 2

# Strategic Mexican rail trunk corridors (location key pairs). Every pair MUST share a pixel
# border on the compiled raster; `extract_dual_mesh_edges` fails the build otherwise.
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
    # Central trunk: CDMX -> Bajio -> Altiplano -> Ciudad Juarez
    ("loc_cdmx", "loc_toluca"),
    ("loc_toluca", "loc_queretaro"),
    ("loc_queretaro", "loc_guanajuato"),
    ("loc_guanajuato", "loc_leon"),
    ("loc_leon", "loc_lagos_moreno"),
    ("loc_lagos_moreno", "loc_aguascalientes"),
    ("loc_aguascalientes", "loc_zacatecas"),
    ("loc_zacatecas", "loc_fresnillo"),
    ("loc_fresnillo", "loc_torreon"),
    ("loc_torreon", "loc_gomez_palacio"),
    ("loc_gomez_palacio", "loc_parral"),
    ("loc_parral", "loc_chihuahua"),
    ("loc_chihuahua", "loc_cd_juarez"),
    # Northeast trunk: Bajio -> San Luis Potosi -> Saltillo -> Monterrey -> border
    ("loc_guanajuato", "loc_slp"),
    ("loc_slp", "loc_matehuala"),
    ("loc_matehuala", "loc_linares"),
    ("loc_linares", "loc_saltillo"),
    ("loc_saltillo", "loc_monterrey"),
    ("loc_monterrey", "loc_reynosa"),
    ("loc_monterrey", "loc_sabinas_hidalgo"),
    # Pacific trunk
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


def parse_terrain_table(path: Path) -> tuple[dict[int, int], int]:
    """Reads `data/terrain/terrains.ron`: returns (move_cost by TerrainId, impassable TerrainId)."""
    raw = re.sub(r"//.*", "", path.read_text(encoding="utf-8"))
    rows = re.findall(
        r"id:\s*TerrainId\((\d+)\).*?move_cost:\s*(\d+).*?impassable:\s*(true|false)",
        raw,
        re.S,
    )
    costs = {int(tid): int(cost) for tid, cost, _imp in rows}
    if not rows or sorted(costs) != list(range(len(rows))):
        raise ValueError(f"{path}: TerrainIds must be dense 0..n-1, got {sorted(costs)}")
    impassable = [int(tid) for tid, _cost, imp in rows if imp == "true"]
    if len(impassable) != 1:
        raise ValueError(f"{path}: expected exactly 1 impassable terrain, got {impassable}")
    return costs, impassable[0]


def lonlat_to_px(lon: float, lat: float, cfg: dict) -> tuple[float, float]:
    u = (lon - cfg["lon_min"]) / (cfg["lon_max"] - cfg["lon_min"])
    v = (cfg["lat_max"] - lat) / (cfg["lat_max"] - cfg["lat_min"])
    x = u * (cfg["width"] - 1)
    y = v * (cfg["height"] - 1)
    return x, y
