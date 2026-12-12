"""Idempotent localization updater and parity verifier for world map keys."""

from __future__ import annotations

import re
from pathlib import Path

CONTINENT_L10N: dict[str, tuple[str, str]] = {
    "continent_africa": ("Africa", "África"),
    "continent_antarctica": ("Antarctica", "Antártida"),
    "continent_asia": ("Asia", "Asia"),
    "continent_europe": ("Europe", "Europa"),
    "continent_north_america": ("North America", "América del Norte"),
    "continent_oceania": ("Oceania", "Oceanía"),
    "continent_south_america": ("South America", "América del Sur"),
}

WORLD_UI_L10N: dict[str, tuple[str, str]] = {
    "ui_continent": ("Region", "Región"),
    "ui_diplomatic_tier_simple": (
        "External Power (Macro View)",
        "Potencia Externa (Vista Macro)",
    ),
    "ui_foreign_nation": ("Sovereign Nation", "Nación Soberana"),
}

_ENTRY_RE = re.compile(r'^\s*"([^"]+)"\s*:\s*"((?:[^"\\]|\\.)*)"\s*,?\s*$')


def _escape_ron_str(text: str) -> str:
    return text.replace("\\", "\\\\").replace('"', '\\"')


def parse_l10n_ron(path: Path) -> tuple[str, dict[str, str]]:
    """Parses `data/localization/{en,es}.ron` strictly, rejecting duplicate keys."""
    raw = path.read_text(encoding="utf-8")
    lang_m = re.search(r'language\s*:\s*"([^"]+)"', raw)
    if not lang_m:
        raise ValueError(f"Missing language field in {path}")
    language = lang_m.group(1)

    body_m = re.search(r"entries\s*:\s*\{(.*)\}", raw, re.S)
    if not body_m:
        raise ValueError(f"Missing entries map in {path}")

    entries: dict[str, str] = {}
    for line in body_m.group(1).splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("//"):
            continue
        m = _ENTRY_RE.match(line)
        if not m:
            raise ValueError(f"Unparseable localization line in {path}: {line!r}")
        key = m.group(1)
        val = m.group(2).replace('\\"', '"').replace("\\\\", "\\")
        if key in entries:
            raise ValueError(f"Duplicate localization key '{key}' in {path}")
        entries[key] = val
    return language, entries


def write_l10n_ron(path: Path, language: str, entries: dict[str, str]) -> None:
    """Writes deterministically sorted RON localization table."""
    lines = [
        "(",
        f'    language: "{language}",',
        "    entries: {",
    ]
    for key in sorted(entries.keys()):
        val = _escape_ron_str(entries[key])
        lines.append(f'        "{key}": "{val}",')
    lines.append("    },")
    lines.append(")")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def update_world_localization(
    l10n_dir: Path,
    country_l10n: dict[str, tuple[str, str]],
) -> int:
    """Merges world `country_*`, `continent_*`, and world UI keys into EN/ES RON files."""
    en_path = l10n_dir / "en.ron"
    es_path = l10n_dir / "es.ron"

    en_lang, en_entries = parse_l10n_ron(en_path)
    es_lang, es_entries = parse_l10n_ron(es_path)
    if en_lang != "en" or es_lang != "es":
        raise ValueError(f"Unexpected language codes: {en_lang}, {es_lang}")

    # Preserve all non-world keys verbatim; replace only world-owned keys idempotently.
    managed_prefixes = ("country_", "continent_")
    managed_ui = set(WORLD_UI_L10N.keys())

    base_en = {
        k: v
        for k, v in en_entries.items()
        if not k.startswith(managed_prefixes) and k not in managed_ui
    }
    base_es = {
        k: v
        for k, v in es_entries.items()
        if not k.startswith(managed_prefixes) and k not in managed_ui
    }
    if set(base_en.keys()) != set(base_es.keys()):
        raise ValueError("Existing EN/ES base localization keys are out of sync!")

    merged_en = dict(base_en)
    merged_es = dict(base_es)

    for src in (CONTINENT_L10N, WORLD_UI_L10N, country_l10n):
        for key, (en_val, es_val) in src.items():
            if not en_val.strip() or not es_val.strip():
                raise ValueError(f"Empty localization value for key '{key}'")
            if key in merged_en or key in merged_es:
                raise ValueError(f"Localization key collision for '{key}'")
            merged_en[key] = en_val
            merged_es[key] = es_val

    write_l10n_ron(en_path, "en", merged_en)
    write_l10n_ron(es_path, "es", merged_es)

    # Re-read from disk to prove exact parity and valid RON structure.
    _, check_en = parse_l10n_ron(en_path)
    _, check_es = parse_l10n_ron(es_path)
    if set(check_en.keys()) != set(check_es.keys()):
        raise RuntimeError("EN/ES localization key parity check failed after write!")
    return len(check_en)
