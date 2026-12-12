"""Country catalog, sovereign merges, localization overrides, terrain, and palette coloring."""

from __future__ import annotations

import re
import unicodedata

# Dependencies, micro-enclaves (<4px), and disputed slivers merged into their sovereign
# so no real landmass becomes an ocean hole on the 3D globe.
MERGE_TO: dict[str, str] = {
    "PRI": "USA", "VIR": "USA", "GUM": "USA", "MNP": "USA", "ASM": "USA",
    "FLK": "GBR", "SGS": "GBR", "BMU": "GBR", "CYM": "GBR", "VGB": "GBR",
    "TCA": "GBR", "AIA": "GBR", "MSR": "GBR", "SHN": "GBR", "PCN": "GBR",
    "IOT": "GBR", "JEY": "GBR", "GGY": "GBR", "IMN": "GBR",
    "NCL": "FRA", "PYF": "FRA", "ATF": "FRA", "WLF": "FRA", "SPM": "FRA",
    "MAF": "FRA", "BLM": "FRA", "MCO": "FRA",
    "FRO": "DNK",
    "ABW": "NLD", "CUW": "NLD", "SXM": "NLD",
    "ALD": "FIN",
    "HKG": "CHN", "MAC": "CHN",
    "COK": "NZL", "NIU": "NZL",
    "NFK": "AUS", "HMD": "AUS", "IOA": "AUS", "ATC": "AUS",
    "KAS": "IND",
    "CYN": "CYP",
    "SOL": "SOM",
    "VAT": "ITA",
}

CONTINENT_KEY_MAP: dict[str, str] = {
    "North America": "continent_north_america",
    "South America": "continent_south_america",
    "Europe": "continent_europe",
    "Africa": "continent_africa",
    "Asia": "continent_asia",
    "Oceania": "continent_oceania",
    "Antarctica": "continent_antarctica",
}

SEVEN_SEAS_CONTINENT: dict[str, str] = {
    "SYC": "continent_africa",
    "MUS": "continent_africa",
    "MDV": "continent_asia",
}

# Clean player-facing English overrides where Natural Earth NAME_EN is verbose or formal.
EN_NAME_OVERRIDES: dict[str, str] = {
    "USA": "United States",
    "CHN": "China",
    "BHS": "Bahamas",
    "GMB": "Gambia",
    "CZE": "Czechia",
    "COD": "DR Congo",
    "COG": "Republic of the Congo",
    "CIV": "Ivory Coast",
    "CPV": "Cabo Verde",
    "SWZ": "Eswatini",
    "TLS": "Timor-Leste",
    "FSM": "Micronesia",
    "STP": "Sao Tome and Principe",
    "TWN": "Taiwan",
    "PSE": "Palestine",
    "PSX": "Palestine",
    "SAH": "Western Sahara",
    "SDS": "South Sudan",
    "VCT": "Saint Vincent and the Grenadines",
    "KNA": "Saint Kitts and Nevis",
    "ATG": "Antigua and Barbuda",
    "BIH": "Bosnia and Herzegovina",
    "CAF": "Central African Republic",
    "DOM": "Dominican Republic",
    "GNQ": "Equatorial Guinea",
    "SLB": "Solomon Islands",
    "MHL": "Marshall Islands",
}

# Authentic Spanish player-facing overrides where Natural Earth NAME_ES is archaic or odd.
ES_NAME_OVERRIDES: dict[str, str] = {
    "USA": "Estados Unidos",
    "CHN": "China",
    "TWN": "Taiwán",
    "CZE": "Chequia",
    "COD": "República Democrática del Congo",
    "COG": "República del Congo",
    "SWZ": "Esuatini",
    "MMR": "Myanmar",
    "FSM": "Micronesia",
    "TLS": "Timor Oriental",
    "ROU": "Rumania",
    "BHR": "Baréin",
    "QAT": "Catar",
    "BGD": "Bangladés",
    "DJI": "Yibuti",
    "MWI": "Malaui",
    "ZWE": "Zimbabue",
    "BWA": "Botsuana",
    "LSO": "Lesoto",
    "BLZ": "Belice",
    "SUR": "Surinam",
    "TTO": "Trinidad y Tobago",
    "GRL": "Groenlandia",
    "ATA": "Antártida",
    "SAH": "Sahara Occidental",
    "SDS": "Sudán del Sur",
    "PSX": "Palestina",
}

# Curated muted geopolitical cartographic colors for major powers and Mexico's neighbors
# (harmonized with Mexico's 8 bloc colors without clashing along Rio Grande / Chiapas).
CURATED_COLORS: dict[str, tuple[int, int, int]] = {
    "USA": (78, 116, 162),
    "CAN": (176, 92, 88),
    "GRL": (172, 186, 194),
    "GTM": (176, 128, 86),
    "BLZ": (134, 114, 156),
    "HND": (118, 148, 134),
    "SLV": (146, 108, 136),
    "NIC": (164, 146, 92),
    "CRI": (96, 136, 156),
    "PAN": (166, 108, 106),
    "CUB": (166, 146, 84),
    "BRA": (88, 142, 92),
    "ARG": (108, 152, 182),
    "CHL": (164, 104, 88),
    "COL": (182, 156, 82),
    "PER": (156, 108, 124),
    "VEN": (118, 138, 168),
    "BOL": (142, 148, 92),
    "ECU": (174, 132, 96),
    "PRY": (138, 112, 148),
    "URY": (144, 164, 142),
    "GBR": (178, 86, 92),
    "IRL": (94, 144, 98),
    "FRA": (76, 112, 166),
    "DEU": (118, 126, 134),
    "ESP": (188, 156, 78),
    "PRT": (88, 134, 98),
    "ITA": (104, 148, 102),
    "POL": (174, 112, 122),
    "UKR": (174, 158, 92),
    "SWE": (86, 124, 164),
    "NOR": (156, 94, 96),
    "FIN": (158, 170, 182),
    "RUS": (84, 126, 92),
    "TUR": (172, 96, 84),
    "GRC": (106, 144, 174),
    "ROU": (152, 136, 92),
    "AUT": (168, 116, 112),
    "CHE": (168, 96, 98),
    "NLD": (182, 130, 86),
    "BEL": (168, 146, 94),
    "EGY": (182, 158, 104),
    "ZAF": (102, 146, 118),
    "NGA": (86, 138, 106),
    "ETH": (156, 128, 88),
    "MAR": (166, 98, 86),
    "DZA": (112, 146, 112),
    "LBY": (158, 144, 102),
    "SDN": (164, 120, 92),
    "COD": (118, 146, 104),
    "KEN": (146, 104, 98),
    "TZA": (96, 138, 144),
    "AGO": (156, 106, 94),
    "SAU": (92, 136, 98),
    "IRN": (118, 144, 124),
    "IRQ": (162, 136, 96),
    "SYR": (154, 114, 118),
    "ISR": (106, 138, 172),
    "KAZ": (118, 154, 158),
    "IND": (186, 132, 78),
    "PAK": (96, 138, 96),
    "AFG": (148, 124, 98),
    "CHN": (184, 142, 74),
    "MNG": (146, 132, 104),
    "JPN": (176, 96, 102),
    "KOR": (98, 132, 168),
    "PRK": (148, 96, 98),
    "TWN": (114, 152, 136),
    "VNM": (168, 108, 92),
    "THA": (132, 116, 158),
    "MMR": (142, 146, 96),
    "IDN": (162, 114, 94),
    "PHL": (108, 136, 166),
    "MYS": (114, 148, 118),
    "AUS": (176, 134, 90),
    "NZL": (92, 138, 136),
    "ATA": (204, 214, 224),
}

# Balanced muted cartographic palette for graph-coloring remaining nations.
FALLBACK_PALETTE: list[tuple[int, int, int]] = [
    (168, 136, 92),   # warm sand
    (112, 146, 118),  # muted sage
    (114, 136, 166),  # dusty slate blue
    (166, 112, 102),  # soft terracotta
    (144, 124, 158),  # muted lavender
    (156, 152, 96),   # olive ochre
    (102, 148, 146),  # muted teal
    (174, 122, 126),  # dusty rose
    (132, 148, 104),  # meadow olive
    (168, 144, 114),  # parchment tan
    (124, 132, 154),  # steel periwinkle
    (158, 118, 132),  # muted mauve
    (118, 152, 132),  # eucalyptus
    (176, 138, 104),  # warm clay
    (138, 144, 124),  # lichen grey-green
    (152, 128, 106),  # muted umber
]

MOUNTAIN_COUNTRIES = {
    "AFG", "AND", "ARM", "AUT", "AZE", "BOL", "BTN", "CHE", "CHL", "COL",
    "ECU", "ETH", "GEO", "IRN", "KGZ", "LIE", "LSO", "NPL", "PER", "RWA",
    "TJK", "TUR", "YEM",
}
JUNGLE_COUNTRIES = {
    "BLZ", "BRA", "BRN", "CMR", "COD", "COG", "CRI", "FJI", "GAB", "GNQ",
    "GTM", "GUY", "HND", "IDN", "KHM", "LAO", "LBR", "MMR", "MYS", "NIC",
    "PAN", "PHL", "PNG", "SLB", "SLE", "SUR", "THA", "TLS", "VEN", "VNM",
    "VUT", "WSM",
}
FOREST_COUNTRIES = {
    "BLR", "CAN", "DEU", "EST", "FIN", "FRA", "JPN", "KOR", "LTU", "LVA",
    "NOR", "NZL", "PRK", "RUS", "SWE", "USA",
}
URBAN_COUNTRIES = {
    "BEL", "BHR", "KWT", "LUX", "MLT", "NLD", "QAT", "SGP", "SMR", "TWN",
}
HILLS_COUNTRIES = {
    "ALB", "BIH", "BGR", "CHN", "CYP", "CZE", "DZA", "ESP", "GBR", "GRC",
    "HRV", "IND", "IRL", "ITA", "JOR", "KEN", "LBN", "MAR", "MDG", "MKD",
    "MNE", "MNG", "OMN", "PAK", "PRT", "ROU", "SRB", "SVK", "SVN", "UGA",
    "ZAF", "ZWE",
}


def resolve_continent_key(iso_a3: str, raw_continent: str) -> str:
    """Maps Natural Earth CONTINENT onto the 7 canonical `continent_*` localization keys."""
    if iso_a3 in SEVEN_SEAS_CONTINENT:
        return SEVEN_SEAS_CONTINENT[iso_a3]
    if raw_continent in CONTINENT_KEY_MAP:
        return CONTINENT_KEY_MAP[raw_continent]
    raise ValueError(f"Unmapped continent '{raw_continent}' for {iso_a3}")


def resolve_names(iso_a3: str, props: dict) -> tuple[str, str]:
    """Returns clean player-facing (en_name, es_name) for a canonical country."""
    en_raw = str(props.get("NAME_EN") or props.get("NAME") or iso_a3).strip()
    es_raw = str(props.get("NAME_ES") or en_raw).strip()
    en = EN_NAME_OVERRIDES.get(iso_a3, en_raw)
    es = ES_NAME_OVERRIDES.get(iso_a3, es_raw)
    return en, es


def slugify_country_key(iso_a3: str, en_name: str) -> str:
    """Produces a deterministic ASCII `country_<slug>` key (e.g. `country_united_states`)."""
    norm = unicodedata.normalize("NFKD", en_name).encode("ascii", "ignore").decode("ascii")
    slug = re.sub(r"[^a-z0-9]+", "_", norm.lower()).strip("_")
    if not slug:
        slug = iso_a3.lower()
    return f"country_{slug}"


def resolve_terrain_id(iso_a3: str) -> int:
    """Assigns dominant TerrainId (`0..6` matching `data/terrain/terrains.ron`)."""
    if iso_a3 == "ATA":
        return 6  # impassable_ridge (Antarctic ice sheet)
    if iso_a3 in MOUNTAIN_COUNTRIES:
        return 5  # mountain
    if iso_a3 in URBAN_COUNTRIES:
        return 4  # urban
    if iso_a3 in JUNGLE_COUNTRIES:
        return 3  # jungle
    if iso_a3 in FOREST_COUNTRIES:
        return 2  # forest
    if iso_a3 in HILLS_COUNTRIES:
        return 1  # hills
    return 0  # plains


def _rgb_dist_sq(a: tuple[int, int, int], b: tuple[int, int, int]) -> int:
    return (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2


def assign_country_colors(
    iso_list: list[str],
    adjacency: dict[str, set[str]],
) -> dict[str, tuple[int, int, int]]:
    """Assigns curated colors first, then deterministically graph-colors remaining nations."""
    colors: dict[str, tuple[int, int, int]] = {}
    for iso in iso_list:
        if iso in CURATED_COLORS:
            colors[iso] = CURATED_COLORS[iso]

    remaining = [iso for iso in iso_list if iso not in colors]
    # Color highest-degree nodes first, breaking ties alphabetically for 100% determinism.
    remaining.sort(key=lambda iso: (-len(adjacency.get(iso, ())), iso))

    for iso in remaining:
        nbrs = [colors[n] for n in sorted(adjacency.get(iso, ())) if n in colors]
        best_col = FALLBACK_PALETTE[0]
        best_score = -1
        # Deterministic rotation offset per ISO so non-adjacent islands vary pleasantly.
        offset = sum((idx + 1) * ord(ch) for idx, ch in enumerate(iso)) % len(FALLBACK_PALETTE)
        for step in range(len(FALLBACK_PALETTE)):
            cand = FALLBACK_PALETTE[(offset + step) % len(FALLBACK_PALETTE)]
            min_d2 = min((_rgb_dist_sq(cand, nc) for nc in nbrs), default=10**9)
            if min_d2 > best_score:
                best_score = min_d2
                best_col = cand
        colors[iso] = best_col

    return colors
