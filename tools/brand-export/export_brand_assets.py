#!/usr/bin/env python3
"""Export runtime Godot 4.7 assets from immutable design/brand-kit/ masters.

Follows docs/brand/GODOT4_HANDOFF.md and design/brand-kit/manifest.json:
- Keeps design/brand-kit/ strictly immutable as source art.
- Exports missing Phase 3-4 runtime assets into client-godot/assets/brand/
  (logos, key art, 4 era news plates, ornate 9-slice modal frame, tactical icons).
- Writes exact Godot 4.7 .import presets (ui_lossless_crisp, ui_icon_atlas, keyart_vram_hq).
"""
from __future__ import annotations

from collections import deque
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "design" / "brand-kit"
DST = ROOT / "client-godot" / "assets" / "brand"

PRESET_LOSSLESS_CRISP = """[remap]

importer="texture"
type="CompressedTexture2D"
metadata={
"vram_texture": false
}

[deps]

source_file="{res_path}"

[params]

compress/mode=0
compress/high_quality=true
compress/lossy_quality=0.7
compress/hdr_compression=1
compress/normal_map=0
compress/channel_pack=0
mipmaps/generate=false
mipmaps/limit=-1
roughness/mode=0
roughness/src_normal=""
process/fix_alpha_border=true
process/premult_alpha=false
process/normal_map_invert_y=false
process/hdr_as_srgb=false
process/hdr_clamp_exposure=false
process/size_limit=0
detect_3d/compress_to=0
"""

PRESET_ICON_ATLAS = """[remap]

importer="texture"
type="CompressedTexture2D"
metadata={
"vram_texture": false
}

[deps]

source_file="{res_path}"

[params]

compress/mode=0
compress/high_quality=true
compress/lossy_quality=0.7
compress/hdr_compression=1
compress/normal_map=0
compress/channel_pack=0
mipmaps/generate=true
mipmaps/limit=-1
roughness/mode=0
roughness/src_normal=""
process/fix_alpha_border=true
process/premult_alpha=false
process/normal_map_invert_y=false
process/hdr_as_srgb=false
process/hdr_clamp_exposure=false
process/size_limit=0
detect_3d/compress_to=0
"""

PRESET_KEYART_HQ = """[remap]

importer="texture"
type="CompressedTexture2D"
metadata={
"vram_texture": true
}

[deps]

source_file="{res_path}"

[params]

compress/mode=2
compress/high_quality=true
compress/lossy_quality=0.85
compress/hdr_compression=1
compress/normal_map=0
compress/channel_pack=0
mipmaps/generate=true
mipmaps/limit=-1
roughness/mode=0
roughness/src_normal=""
process/fix_alpha_border=false
process/premult_alpha=false
process/normal_map_invert_y=false
process/hdr_as_srgb=false
process/hdr_clamp_exposure=false
process/size_limit=0
detect_3d/compress_to=0
"""


def _corner_bg(img: Image.Image) -> tuple[int, int, int]:
    px = img.load()
    w, h = img.size
    samples = [px[2, 2], px[w - 3, 2], px[2, h - 3], px[w - 3, h - 3]]
    return (
        sum(s[0] for s in samples) // 4,
        sum(s[1] for s in samples) // 4,
        sum(s[2] for s in samples) // 4,
    )


def _color_dist(c: tuple[int, int, int], bg: tuple[int, int, int]) -> float:
    return ((c[0] - bg[0]) ** 2 + (c[1] - bg[1]) ** 2 + (c[2] - bg[2]) ** 2) ** 0.5


def extract_exterior_alpha(img: Image.Image, hard_tol: float = 20.0, soft_tol: float = 38.0) -> Image.Image:
    """Flood-fill background from border pixels so dark interior fills stay opaque."""
    rgb = img.convert("RGB")
    w, h = rgb.size
    bg = _corner_bg(rgb)
    px = rgb.load()
    visited = bytearray(w * h)
    q: deque[tuple[int, int]] = deque()

    def try_seed(x: int, y: int) -> None:
        idx = y * w + x
        if not visited[idx] and _color_dist(px[x, y], bg) <= hard_tol:
            visited[idx] = 1
            q.append((x, y))

    for x in range(w):
        try_seed(x, 0)
        try_seed(x, h - 1)
    for y in range(h):
        try_seed(0, y)
        try_seed(w - 1, y)

    while q:
        cx, cy = q.popleft()
        for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
            if 0 <= nx < w and 0 <= ny < h:
                idx = ny * w + nx
                if not visited[idx] and _color_dist(px[nx, ny], bg) <= hard_tol:
                    visited[idx] = 1
                    q.append((nx, ny))

    rgba = rgb.convert("RGBA")
    out = rgba.load()
    for y in range(h):
        row = y * w
        for x in range(w):
            if visited[row + x]:
                r, g, b, _ = out[x, y]
                out[x, y] = (r, g, b, 0)
            else:
                # 1px feathering along exterior seam pixels
                adj_bg = False
                for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                    if 0 <= nx < w and 0 <= ny < h and visited[ny * w + nx]:
                        adj_bg = True
                        break
                if adj_bg:
                    d = _color_dist(px[x, y], bg)
                    if d < soft_tol:
                        a = int(max(0.0, min(255.0, (d - hard_tol * 0.5) / (soft_tol - hard_tol * 0.5) * 255.0)))
                        r, g, b, _ = out[x, y]
                        out[x, y] = (r, g, b, a)
    return rgba


def extract_logo_alpha(img: Image.Image, strip_grid: bool = False) -> Image.Image:
    """Global dark-obsidian matte extraction for freestanding logos/marks (incl. letter counters)."""
    rgb = img.convert("RGB")
    w, h = rgb.size
    bg = _corner_bg(rgb)
    rgba = rgb.convert("RGBA")
    px = rgb.load()
    out = rgba.load()
    lo = 22.0
    hi = 54.0
    for y in range(h):
        for x in range(w):
            r, g, b = px[x, y]
            d = _color_dist((r, g, b), bg)
            # Suppress faint cool-slate drafting grid (#384557) on hero logo backdrop
            is_cool_grid = strip_grid and (b >= r + 6) and (r < 95) and (g < 105) and (b < 120)
            if d <= lo or is_cool_grid:
                out[x, y] = (r, g, b, 0)
            elif d < hi:
                a = int((d - lo) / (hi - lo) * 255.0)
                out[x, y] = (r, g, b, a)
    return rgba


def write_asset(img: Image.Image, rel_dst: str, preset_template: str) -> None:
    dst_path = DST / rel_dst
    dst_path.parent.mkdir(parents=True, exist_ok=True)
    img.save(dst_path, optimize=True)
    res_path = "res://assets/brand/" + rel_dst.replace("\\", "/")
    imp_path = Path(str(dst_path) + ".import")
    imp_path.write_text(preset_template.replace("{res_path}", res_path), encoding="utf-8", newline="\n")


def export_all() -> None:
    # 1. Official Brand Logos (alpha-extracted, lossless crisp)
    logo_specs = [
        ("logos/total_horizon_logo_hero.png", "logos/total_horizon_logo_hero.png", (672, 378), True, PRESET_LOSSLESS_CRISP),
        ("logos/total_horizon_logo_stacked.png", "logos/total_horizon_logo_stacked.png", (512, 512), False, PRESET_LOSSLESS_CRISP),
        ("logos/devand_studio_logo.png", "logos/devand_studio_logo.png", (672, 378), False, PRESET_LOSSLESS_CRISP),
        ("logos/kuro_engine_badge.png", "logos/kuro_engine_badge.png", (672, 378), False, PRESET_LOSSLESS_CRISP),
    ]
    for src_rel, dst_rel, size, strip_grid, preset in logo_specs:
        im = Image.open(SRC / src_rel)
        rgba = extract_logo_alpha(im, strip_grid=strip_grid)
        rgba = rgba.resize(size, Image.Resampling.LANCZOS)
        write_asset(rgba, dst_rel, preset)

    app_icon = extract_exterior_alpha(Image.open(SRC / "logos/total_horizon_app_icon.png"), hard_tol=24.0, soft_tol=42.0)
    write_asset(app_icon.resize((256, 256), Image.Resampling.LANCZOS), "logos/total_horizon_app_icon.png", PRESET_ICON_ATLAS)

    # 2. Key Art Banner + 4 Era News Plates (16:9 @ 960x540, VRAM HQ)
    keyart_and_news = [
        ("keyart/launcher_hero_banner.png", "keyart/launcher_hero_banner.png"),
        ("news/news_era1_1915_earthquake.png", "news/news_era1_1915_earthquake.png"),
        ("news/news_era2_1968_prototype_weapon.png", "news/news_era2_1968_prototype_weapon.png"),
        ("news/news_era3_2030_governors_pact.png", "news/news_era3_2030_governors_pact.png"),
        ("news/news_era4_2095_frontier_horizon.png", "news/news_era4_2095_frontier_horizon.png"),
    ]
    for src_rel, dst_rel in keyart_and_news:
        im = Image.open(SRC / src_rel).convert("RGB").resize((960, 540), Image.Resampling.LANCZOS)
        write_asset(im, dst_rel, PRESET_KEYART_HQ)

    # 3. Ornate Modal 9-Slice Frame (GODOT4_HANDOFF.md §4.2: crop (68,72,887,880) -> 444x440, 80/74/80/74 margins)
    modal_src = Image.open(SRC / "ui-kit/modal_frame_ornate_9slice.png")
    modal_crop = modal_src.crop((68, 72, 68 + 887, 72 + 880))
    modal_rgba = extract_exterior_alpha(modal_crop, hard_tol=22.0, soft_tol=40.0)
    modal_rt = modal_rgba.resize((444, 440), Image.Resampling.LANCZOS)
    write_asset(modal_rt, "frames/modal_frame_ornate_9slice_rt.png", PRESET_LOSSLESS_CRISP)

    # 4. Tactical Icons missing from Stage C (GODOT4_HANDOFF.md §5.1 & §5.2 -> 64x64 RGBA mipmapped)
    core_sheet = Image.open(SRC / "ui-kit/tactical_icons_core_sheet.png")
    core_slices = {
        "icon_country_laws.png": (152, 284, 196, 188),
        "icon_infantry.png": (434, 284, 196, 188),
        "icon_artillery.png": (716, 284, 196, 188),
        "icon_armor.png": (997, 284, 196, 188),
        "icon_civ_factory.png": (152, 499, 196, 188),
        "icon_mil_factory.png": (434, 499, 196, 188),
        "icon_infrastructure_rail.png": (716, 499, 196, 188),
        "icon_fortification.png": (997, 499, 196, 188),
    }
    for name, (x, y, w, h) in core_slices.items():
        tile = core_sheet.crop((x, y, x + w, y + h))
        rgba = extract_exterior_alpha(tile, hard_tol=24.0, soft_tol=44.0)
        sq = Image.new("RGBA", (max(w, h), max(w, h)), (0, 0, 0, 0))
        sq.paste(rgba, ((sq.width - w) // 2, (sq.height - h) // 2))
        write_asset(sq.resize((64, 64), Image.Resampling.LANCZOS), f"icons/{name}", PRESET_ICON_ATLAS)

    alerts_sheet = Image.open(SRC / "ui-kit/map_modes_and_alerts_icons.png")
    alert_slices = {
        "icon_alert_war.png": (51, 373, 280, 280),
        "icon_alert_encirclement.png": (372, 373, 280, 280),
        "icon_alert_capital_capture.png": (693, 373, 280, 280),
        "icon_diplo_peace.png": (51, 694, 280, 280),
        "icon_external_market.png": (372, 694, 280, 280),
        "icon_tech_frontier.png": (693, 694, 280, 280),
    }
    for name, (x, y, w, h) in alert_slices.items():
        tile = alerts_sheet.crop((x, y, x + w, y + h))
        rgba = extract_exterior_alpha(tile, hard_tol=24.0, soft_tol=44.0)
        write_asset(rgba.resize((64, 64), Image.Resampling.LANCZOS), f"icons/{name}", PRESET_ICON_ATLAS)

    exported = sorted(p.relative_to(DST).as_posix() for p in DST.rglob("*.png"))
    print(f"Exported {len(exported)} brand runtime assets into {DST.relative_to(ROOT).as_posix()}:")
    for p in exported:
        im = Image.open(DST / p)
        print(f"  - {p} ({im.width}x{im.height} {im.mode})")


if __name__ == "__main__":
    export_all()
