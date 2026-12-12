# Godot 4.7 Handoff Specification — Total Horizon

- **Status:** v1.0 (Lean MVP `v0.1` · verified against Pass 2 UI kit PNGs)
- **Target Theme:** `client-godot/themes/kuro_tactical.tres` (read-only reference; engineers apply the drop-in snippet below during UI integration)
- **Tokens & Index:** [`tokens.json`](../../design/brand-kit/tokens.json) · [`manifest.json`](../../design/brand-kit/manifest.json)
- **Related:** [UI_DESIGN_SYSTEM.md](UI_DESIGN_SYSTEM.md), [SCREEN_BLUEPRINTS.md](SCREEN_BLUEPRINTS.md), [ADR-011](../adr/ADR-011-reactive-godot4-ui-and-localization.md)

---

## 1. Asset Preparation & Alpha Extraction Pipeline

All 32 master PNGs under `design/brand-kit/` are generated as 24-bit `RGB` masters on flat anodized obsidian (`#0D1117` / `#0E1218` / `#10151B`). Before copying runtime textures into `client-godot/assets/ui/`, run a single offline Python/PIL export step to:

1. **Crop & scale 9-slice frames** (`panel_frame_9slice.png`, `modal_frame_ornate_9slice.png`, `button_states_sheet.png`) to their exact runtime dimensions (`§4`) and convert the outer chamfer background (`dist(rgb, bg) < 12`) to `RGBA` transparency (`a = 0`) with 1 px anti-aliased edge feathering.
2. **Extract alpha masks** for all 6 logos (`logos/*.png`), all 8 regional bloc emblems (`emblems/*.png`), and `compass_rose_watermark.png` so they composite cleanly over the 3D globe, map modes, and archival paper (`#EAE2D0`). For `total_horizon_logo_hero.png`, mask out the faint `#384557` background grid during runtime alpha extraction.
3. **Keep `design/brand-kit/` immutable as source art.** Godot consumes processed runtime copies under `client-godot/assets/brand/` and `client-godot/assets/ui/`.

---

## 2. Token-to-Theme Mapping (`kuro_tactical.tres`)

### 2.1 Color & StyleBox Mapping Table

| `tokens.json` Path | `kuro_tactical.tres` Resource / Property | Exact Godot `Color` |
| :--- | :--- | :--- |
| `color.surfaces.panel_base` | `StyleBoxFlat_panel.bg_color` | `Color(0.082, 0.102, 0.133, 0.94)` |
| `color.surfaces.panel_elevated` | `StyleBoxFlat_card.bg_color` / `TooltipPanel` | `Color(0.106, 0.133, 0.176, 0.96)` |
| `color.surfaces.control_normal` | `StyleBoxFlat_btn_normal.bg_color` | `Color(0.130, 0.165, 0.215, 0.95)` |
| `color.surfaces.control_hover` | `StyleBoxFlat_btn_hover.bg_color` | `Color(0.190, 0.240, 0.310, 1.0)` |
| `color.surfaces.input_recessed` | `StyleBoxFlat_input.bg_color` | `Color(0.055, 0.070, 0.095, 0.98)` |
| `color.surfaces.track_recessed` | `StyleBoxFlat_progress_bg.bg_color` | `Color(0.048, 0.062, 0.088, 0.98)` |
| `color.borders.hairline_panel` | `StyleBoxFlat_panel.border_color` | `Color(0.220, 0.270, 0.340, 0.90)` |
| `color.borders.hairline_control` | `StyleBoxFlat_btn_normal.border_color` | `Color(0.270, 0.330, 0.420, 0.90)` |
| `color.brass.brass_primary` | `StyleBoxFlat_btn_hover.border_color` / `btn_pressed.bg_color` | `Color(0.850, 0.610, 0.220, 0.95)` |
| `color.brass.brass_hover` | `StyleBoxFlat_btn_pressed.border_color` | `Color(0.950, 0.760, 0.420, 1.0)` |
| `color.semantic.positive` | `StyleBoxFlat_progress_fill.bg_color` | `Color(0.240, 0.720, 0.480, 0.96)` |
| `color.text.primary` | `Label/colors/font_color`, `Button/colors/font_color` | `Color(0.900, 0.930, 0.960, 1.0)` |
| `color.text.hover_warm` | `Button/colors/font_hover_color` | `Color(1.000, 0.960, 0.880, 1.0)` |
| `color.text.inverse` | `Button/colors/font_pressed_color` | `Color(0.070, 0.090, 0.120, 1.0)` |
| `color.text.muted` | `Button/colors/font_disabled_color` | `Color(0.529, 0.596, 0.675, 1.0)` |

### 2.2 Drop-In Ready `kuro_tactical.tres` Snippet (Extended v1.0)

Engineers replace `client-godot/themes/kuro_tactical.tres` with this complete theme once font files (`§3`) and 9-slice runtime PNGs (`§4`) are copied into `client-godot/assets/`.

```ini
[gd_resource type="Theme" load_steps=18 format=3]

[ext_resource type="FontVariation" path="res://assets/fonts/inter_ui_tnum.tres" id="1_font_ui"]
[ext_resource type="FontVariation" path="res://assets/fonts/newsreader_display.tres" id="2_font_display"]
[ext_resource type="FontVariation" path="res://assets/fonts/jetbrains_mono_telemetry.tres" id="3_font_mono"]
[ext_resource type="Texture2D" path="res://assets/ui/panel_frame_9slice_rt.png" id="4_tex_panel"]
[ext_resource type="Texture2D" path="res://assets/ui/modal_frame_ornate_9slice_rt.png" id="5_tex_modal"]

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_panel"]
bg_color = Color(0.082, 0.102, 0.133, 0.94)
border_width_left = 1
border_width_top = 1
border_width_right = 1
border_width_bottom = 1
border_color = Color(0.220, 0.270, 0.340, 0.90)
corner_radius_top_left = 4
corner_radius_top_right = 4
corner_radius_bottom_right = 4
corner_radius_bottom_left = 4
content_margin_left = 8.0
content_margin_top = 6.0
content_margin_right = 8.0
content_margin_bottom = 6.0

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_elevated"]
bg_color = Color(0.106, 0.133, 0.176, 0.96)
border_width_left = 1
border_width_top = 1
border_width_right = 1
border_width_bottom = 1
border_color = Color(0.270, 0.330, 0.420, 0.90)
corner_radius_top_left = 4
corner_radius_top_right = 4
corner_radius_bottom_right = 4
corner_radius_bottom_left = 4
content_margin_left = 12.0
content_margin_top = 10.0
content_margin_right = 12.0
content_margin_bottom = 10.0

[sub_resource type="StyleBoxTexture" id="StyleBoxTexture_panel_framed"]
texture = ExtResource("4_tex_panel")
texture_margin_left = 28.0
texture_margin_top = 28.0
texture_margin_right = 28.0
texture_margin_bottom = 28.0
content_margin_left = 16.0
content_margin_top = 14.0
content_margin_right = 16.0
content_margin_bottom = 14.0
axis_stretch_horizontal = 0
axis_stretch_vertical = 0

[sub_resource type="StyleBoxTexture" id="StyleBoxTexture_modal_ornate"]
texture = ExtResource("5_tex_modal")
texture_margin_left = 80.0
texture_margin_top = 74.0
texture_margin_right = 80.0
texture_margin_bottom = 74.0
content_margin_left = 28.0
content_margin_top = 72.0
content_margin_right = 28.0
content_margin_bottom = 24.0
axis_stretch_horizontal = 0
axis_stretch_vertical = 0

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_btn_normal"]
bg_color = Color(0.130, 0.165, 0.215, 0.95)
border_width_left = 1
border_width_top = 1
border_width_right = 1
border_width_bottom = 1
border_color = Color(0.270, 0.330, 0.420, 0.90)
corner_radius_top_left = 3
corner_radius_top_right = 3
corner_radius_bottom_right = 3
corner_radius_bottom_left = 3
content_margin_left = 12.0
content_margin_top = 6.0
content_margin_right = 12.0
content_margin_bottom = 6.0

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_btn_hover"]
bg_color = Color(0.190, 0.240, 0.310, 1.0)
border_width_left = 1
border_width_top = 1
border_width_right = 1
border_width_bottom = 1
border_color = Color(0.850, 0.610, 0.220, 0.95)
corner_radius_top_left = 3
corner_radius_top_right = 3
corner_radius_bottom_right = 3
corner_radius_bottom_left = 3
content_margin_left = 12.0
content_margin_top = 6.0
content_margin_right = 12.0
content_margin_bottom = 6.0

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_btn_pressed"]
bg_color = Color(0.850, 0.610, 0.220, 0.95)
border_width_left = 1
border_width_top = 1
border_width_right = 1
border_width_bottom = 1
border_color = Color(0.950, 0.760, 0.420, 1.0)
corner_radius_top_left = 3
corner_radius_top_right = 3
corner_radius_bottom_right = 3
corner_radius_bottom_left = 3
content_margin_left = 12.0
content_margin_top = 6.0
content_margin_right = 12.0
content_margin_bottom = 6.0

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_btn_disabled"]
bg_color = Color(0.082, 0.102, 0.133, 0.70)
border_width_left = 1
border_width_top = 1
border_width_right = 1
border_width_bottom = 1
border_color = Color(0.220, 0.270, 0.340, 0.60)
corner_radius_top_left = 3
corner_radius_top_right = 3
corner_radius_bottom_right = 3
corner_radius_bottom_left = 3
content_margin_left = 12.0
content_margin_top = 6.0
content_margin_right = 12.0
content_margin_bottom = 6.0

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_btn_focus"]
draw_center = false
border_width_left = 2
border_width_top = 2
border_width_right = 2
border_width_bottom = 2
border_color = Color(0.851, 0.608, 0.220, 0.90)
corner_radius_top_left = 3
corner_radius_top_right = 3
corner_radius_bottom_right = 3
corner_radius_bottom_left = 3

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_input"]
bg_color = Color(0.055, 0.070, 0.095, 0.98)
border_width_left = 1
border_width_top = 1
border_width_right = 1
border_width_bottom = 1
border_color = Color(0.320, 0.390, 0.490, 0.90)
corner_radius_top_left = 3
corner_radius_top_right = 3
corner_radius_bottom_right = 3
corner_radius_bottom_left = 3
content_margin_left = 8.0
content_margin_top = 5.0
content_margin_right = 8.0
content_margin_bottom = 5.0

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_progress_bg"]
bg_color = Color(0.048, 0.062, 0.088, 0.98)
border_width_left = 1
border_width_top = 1
border_width_right = 1
border_width_bottom = 1
border_color = Color(0.240, 0.300, 0.380, 0.90)
corner_radius_top_left = 3
corner_radius_top_right = 3
corner_radius_bottom_right = 3
corner_radius_bottom_left = 3

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_progress_fill"]
bg_color = Color(0.240, 0.720, 0.480, 0.96)
corner_radius_top_left = 2
corner_radius_top_right = 2
corner_radius_bottom_right = 2
corner_radius_bottom_left = 2

[resource]
default_font = ExtResource("1_font_ui")
default_font_size = 14
Button/colors/font_color = Color(0.900, 0.930, 0.960, 1.0)
Button/colors/font_disabled_color = Color(0.529, 0.596, 0.675, 1.0)
Button/colors/font_hover_color = Color(1.000, 0.960, 0.880, 1.0)
Button/colors/font_pressed_color = Color(0.070, 0.090, 0.120, 1.0)
Button/styles/disabled = SubResource("StyleBoxFlat_btn_disabled")
Button/styles/focus = SubResource("StyleBoxFlat_btn_focus")
Button/styles/hover = SubResource("StyleBoxFlat_btn_hover")
Button/styles/normal = SubResource("StyleBoxFlat_btn_normal")
Button/styles/pressed = SubResource("StyleBoxFlat_btn_pressed")
Label/colors/font_color = Color(0.900, 0.930, 0.960, 1.0)
LineEdit/colors/font_color = Color(0.920, 0.950, 0.980, 1.0)
LineEdit/styles/normal = SubResource("StyleBoxFlat_input")
PanelContainer/styles/panel = SubResource("StyleBoxFlat_panel")
ProgressBar/styles/background = SubResource("StyleBoxFlat_progress_bg")
ProgressBar/styles/fill = SubResource("StyleBoxFlat_progress_fill")
TooltipPanel/styles/panel = SubResource("StyleBoxFlat_elevated")
DisplayHeader/base_type = &"Label"
DisplayHeader/fonts/font = ExtResource("2_font_display")
DisplayHeader/font_sizes/font_size = 24
TelemetryLabel/base_type = &"Label"
TelemetryLabel/fonts/font = ExtResource("3_font_mono")
TelemetryLabel/font_sizes/font_size = 15
FramedPanel/base_type = &"PanelContainer"
FramedPanel/styles/panel = SubResource("StyleBoxTexture_panel_framed")
OrnateModal/base_type = &"PanelContainer"
OrnateModal/styles/panel = SubResource("StyleBoxTexture_modal_ornate")
```

---

## 3. Fonts & OpenType `tnum` Configuration

Place SIL OFL 1.1 variable `.ttf` files in `client-godot/assets/fonts/`:
- `Newsreader-VariableFont_opsz,wght.ttf`
- `Inter-VariableFont_opsz,wght.ttf`
- `JetBrainsMono-VariableFont_wght.ttf`

### 3.1 Font `.import` Preset (MSDF + Crisp Hinting)

```ini
[remap]
importer="font_data_dynamic"
type="FontFile"

[params]
generate_mipmaps=false
disable_embedded_bitmaps=true
antialiasing=1
hinting=1
subpixel_positioning=4
multichannel_signed_distance_field=true
msdf_pixel_range=8
msdf_size=48
allow_system_fallback=false
```

- Enable `multichannel_signed_distance_field=true` on `Newsreader` (smoothly scales map labels from 12 px to 72 px without glyph cache churn) and `Inter` (crisp across `90%–150%` UI Scale). Keep `hinting=1` (`Light`) and `multichannel_signed_distance_field=false` on `JetBrainsMono` at `12–15 px` for pixel-sharp console/telemetry rendering.

### 3.2 `FontVariation` Resources with OpenType Integer Tags

`client-godot/assets/fonts/newsreader_display.tres` (`wght = 2003265652 -> 600`, `opsz = 1869640570 -> 32`):

```ini
[gd_resource type="FontVariation" load_steps=2 format=3]

[ext_resource type="FontFile" path="res://assets/fonts/Newsreader-VariableFont_opsz,wght.ttf" id="1"]

[resource]
base_font = ExtResource("1")
variation_opentype = {
1869640570: 32,
2003265652: 600
}
```

`client-godot/assets/fonts/inter_ui_tnum.tres` (`tnum = 1953396077`, `cv05 = 1668689973`):

```ini
[gd_resource type="FontVariation" load_steps=2 format=3]

[ext_resource type="FontFile" path="res://assets/fonts/Inter-VariableFont_opsz,wght.ttf" id="1"]

[resource]
base_font = ExtResource("1")
opentype_features = {
1668689973: 1,
1953396077: 1
}
```

`client-godot/assets/fonts/jetbrains_mono_telemetry.tres` (`tnum = 1953396077`, `zero = 2053468783`):

```ini
[gd_resource type="FontVariation" load_steps=2 format=3]

[ext_resource type="FontFile" path="res://assets/fonts/JetBrainsMono-VariableFont_wght.ttf" id="1"]

[resource]
base_font = ExtResource("1")
opentype_features = {
1953396077: 1,
2053468783: 1
}
```

---

## 4. 9-Slice `StyleBoxTexture` Measurements (Verified)

All coordinates below were measured directly via PIL pixel scans on the finalized Pass 1/Pass 2 PNGs in `design/brand-kit/ui-kit/`.

### 4.1 `panel_frame_9slice.png` (`1024 × 1024`)

- **Crop region in source:** `Rect2(50, 50, 923, 923)` (removes uniform `#0F1319` outer margin).
- **Corner brass brackets:** top-left bracket ends at `(160, 160)` (`110 px` from region edge); bottom-right starts at `(863, 862)` (`110 px` from region edge). Uniform matte center cavity fills `(162..861)²`.
- **Source margins:** `left = 112, top = 112, right = 112, bottom = 112`.
- **Runtime export (`0.25×` Lanczos → `231 × 231`):**
  - `texture_margin_left = 28.0`, `texture_margin_top = 28.0`, `texture_margin_right = 28.0`, `texture_margin_bottom = 28.0`
  - `content_margin_left = 16.0`, `content_margin_top = 14.0`, `content_margin_right = 16.0`, `content_margin_bottom = 14.0`

### 4.2 `modal_frame_ornate_9slice.png` (`1024 × 1024`, Pass 2 Verified)

- **Crop region in source:** `Rect2(68, 72, 887, 880)` (Pass 2 confirmed symmetric top/bottom corner brackets at `x ∈ [106..224]` and `[800..918]`).
- **Source margins:** `left = 160, top = 148, right = 160, bottom = 148`.
- **Built-in header band:** spans `y = 30..131` relative to crop top (`101 px` tall).
- **Runtime export (`0.50×` Lanczos → `444 × 440`):**
  - `texture_margin_left = 80.0`, `texture_margin_top = 74.0`, `texture_margin_right = 80.0`, `texture_margin_bottom = 74.0`
  - `content_margin_left = 28.0`, `content_margin_top = 72.0` (places modal body strictly below the header rule), `content_margin_right = 28.0`, `content_margin_bottom = 24.0`
  - Place modal title `HBoxContainer` anchored at `offset_top = 15.0, offset_bottom = 66.0` inside the top margin.
  - **Width guardrail:** ideal for `480–720 px` modals (Pause, Save, Tier 2 Events). For `880 px` Tier 1 Dispatches, use `panel_frame_9slice_rt.png` + custom header bar so the center ruler diamond never stretches.

### 4.3 `button_states_sheet.png` (`1344 × 756`)

Layout verified as a **4-row × 1-column vertical stack** (not 2×4). Slice into 4 `AtlasTexture`s (or 4 cropped `302 × 35` runtime PNGs at `0.25×` scale):

| State | Source `Rect2(x, y, w, h)` | Source Margins L/T/R/B | Runtime (`0.25×`) Margins L/T/R/B |
| :--- | :--- | :--- | :--- |
| `normal` | `Rect2(68, 51, 1208, 140)` | `40 / 32 / 40 / 32` | `10 / 8 / 10 / 8` |
| `hover` | `Rect2(68, 222, 1208, 140)` | `40 / 32 / 40 / 32` | `10 / 8 / 10 / 8` |
| `pressed` | `Rect2(68, 393, 1208, 140)` | `40 / 32 / 40 / 32` | `10 / 8 / 10 / 8` |
| `disabled` | `Rect2(68, 563, 1208, 140)` | `40 / 32 / 40 / 32` | `10 / 8 / 10 / 8` |

---

## 5. `AtlasTexture` Slicing Coordinates

### 5.1 `tactical_icons_core_sheet.png` (`1344 × 756`, 4 cols × 3 rows)

Measured tile bounds: cell width `196 px`, cell height `188 px`, columns `x ∈ {152, 434, 716, 997}`, rows `y ∈ {69, 284, 499}`.

| Icon ID | Row, Col | `AtlasTexture.region` (`Rect2`) |
| :--- | :-: | :--- |
| `icon_money` | 0, 0 | `Rect2(152, 69, 196, 188)` |
| `icon_industrial_material` | 0, 1 | `Rect2(434, 69, 196, 188)` |
| `icon_manpower` | 0, 2 | `Rect2(716, 69, 196, 188)` |
| `icon_stability` | 0, 3 | `Rect2(997, 69, 196, 188)` |
| `icon_political_power` *(also Country & Laws tab)* | 1, 0 | `Rect2(152, 284, 196, 188)` |
| `icon_infantry` | 1, 1 | `Rect2(434, 284, 196, 188)` |
| `icon_artillery` | 1, 2 | `Rect2(716, 284, 196, 188)` |
| `icon_armor` | 1, 3 | `Rect2(997, 284, 196, 188)` |
| `icon_civ_factory` | 2, 0 | `Rect2(152, 499, 196, 188)` |
| `icon_mil_factory` | 2, 1 | `Rect2(434, 499, 196, 188)` |
| `icon_infrastructure_rail` | 2, 2 | `Rect2(716, 499, 196, 188)` |
| `icon_fortification` | 2, 3 | `Rect2(997, 499, 196, 188)` |

### 5.2 `map_modes_and_alerts_icons.png` (`1024 × 1024`, 3 cols × 3 rows)

Measured tile bounds: exact `280 × 280 px` square cells, `321 px` stride, columns `x ∈ {51, 372, 693}`, rows `y ∈ {51, 373, 694}`.

| Icon ID | Row, Col | `AtlasTexture.region` (`Rect2`) |
| :--- | :-: | :--- |
| `icon_map_political` | 0, 0 | `Rect2(51, 51, 280, 280)` |
| `icon_map_terrain` | 0, 1 | `Rect2(372, 51, 280, 280)` |
| `icon_map_supply` | 0, 2 | `Rect2(693, 51, 280, 280)` |
| `icon_alert_war` | 1, 0 | `Rect2(51, 373, 280, 280)` |
| `icon_alert_encirclement` | 1, 1 | `Rect2(372, 373, 280, 280)` |
| `icon_alert_capital_capture` | 1, 2 | `Rect2(693, 373, 280, 280)` |
| `icon_diplo_peace` | 2, 0 | `Rect2(51, 694, 280, 280)` |
| `icon_external_market` | 2, 1 | `Rect2(372, 694, 280, 280)` |
| `icon_tech_frontier` | 2, 2 | `Rect2(693, 694, 280, 280)` |

---

## 6. Godot 4.7 Texture `.import` Presets

### Preset A — `ui_lossless_crisp` (9-Slice Frames, Buttons, Logos, Watermark)
```ini
[remap]
importer="texture"
type="CompressedTexture2D"

[params]
compress/mode=0
compress/high_quality=true
mipmaps/generate=false
process/fix_alpha_border=true
process/premult_alpha=false
```

### Preset B — `ui_icon_atlas` (Icon Sheets & 8 Regional Bloc Emblems)
Icons scale from `196–280 px` / `1024 px` down to `16–48 px`; enable mipmaps with Lanczos downscaling to eliminate shimmer on 1 px brass bevels.
```ini
[remap]
importer="texture"
type="CompressedTexture2D"

[params]
compress/mode=0
mipmaps/generate=true
mipmaps/limit=-1
process/fix_alpha_border=true
process/premult_alpha=false
```

### Preset C — `keyart_vram_hq` (Key Art Banners, News Plates, Boot Splash)
```ini
[remap]
importer="texture"
type="CompressedTexture2D"

[params]
compress/mode=2
compress/high_quality=true
mipmaps/generate=true
process/fix_alpha_border=false
```

---

## 7. Godot Engineering Integration Checklist

1. **Fonts:** Download SIL OFL `Newsreader`, `Inter`, `JetBrains Mono` variable `.ttf` into `client-godot/assets/fonts/`, apply `§3.1` `.import` presets, and create the `FontVariation` `.tres` resources (`§3.2`).
2. **Runtime UI Export:** Run the crop/downscale/alpha script on `design/brand-kit/` outputs into `client-godot/assets/ui/` and `client-godot/assets/brand/`, keeping `design/brand-kit/` untouched.
3. **Import Presets:** Apply Preset A (`ui_lossless_crisp`), Preset B (`ui_icon_atlas`), and Preset C (`keyart_vram_hq`) per [`manifest.json`](../../design/brand-kit/manifest.json).
4. **Theme Upgrade:** Apply `§2.2` into `client-godot/themes/kuro_tactical.tres`; verify zero missing resource warnings on headless boot.
5. **HUD Wiring (`ADR-011`):**
   - Bind Top Bar counters to `TelemetryLabel` theme variation with fixed `custom_minimum_size.x` and `if label.text != next: label.text = next`.
   - Enforce Single Primary Left-Panel Rule (`420 px` max drawer) and adaptive Inspector height (`280 px` compact / `420 px` full) so visible map stays `>= 65.4%` at `1080p`.
   - Keep `kuro-godot` thin (`~150 LOC` Rust adapter); zero Rust changes to `kuro-types` or `kuro-core`.
6. **Bilingual QA:** Switch live between `en` and `es` localization tables across all 4 tabs, all 18 events, and the Combat Forecast card; verify zero text clipping or layout shift.
7. **Verification Gate:** Run `tools\dev-build.ps1` (if Rust changed) and `tools\verify.ps1`; confirm exit code `0` including live Godot 4.7 headless smoke + `main.tscn` boot.
