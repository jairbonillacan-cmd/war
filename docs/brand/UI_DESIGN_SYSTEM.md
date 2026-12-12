# UI Design System — Total Horizon

- **Status:** v1.0 (Lean MVP `v0.1`)
- **Source of truth:** [`tokens.json`](../../design/brand-kit/tokens.json). This document explains the tokens; it never overrides them.
- **Engine theme:** `client-godot/themes/kuro_tactical.tres` (mapping in [GODOT4_HANDOFF.md](GODOT4_HANDOFF.md))
- **Related:** [BRAND_BIBLE.md](BRAND_BIBLE.md), [SCREEN_BLUEPRINTS.md](SCREEN_BLUEPRINTS.md), [NEWS_AND_EVENTS_SYSTEM.md](NEWS_AND_EVENTS_SYSTEM.md), [ADR-011](../adr/ADR-011-reactive-godot4-ui-and-localization.md)

---

## 1. Design Principles

1. **The map is the product.** Chrome frames the map; it never competes with it. `>= 65%` of the viewport stays map at 1080p with one primary tab open (ADR-011).
2. **Obsidian carries structure, brass carries intent.** Brass marks only what the player can act on or what is selected. A screen with brass everywhere has no hierarchy.
3. **Numbers never move.** Every live number uses tabular figures in a fixed-width slot. Text that does not change is not reassigned (Victoria 3 DD #76).
4. **Color is never the only signal.** Every semantic state carries a shape, icon, or label (combat outcome glyphs, supply hatch, bloc crest).
5. **Restraint over spectacle.** Motion is 120–240 ms, mechanical, no overshoot. No neon, no glow, no purple, no glass blur stacks.
6. **Upfront first, nested second.** Decision-critical values render in the panel itself. Tooltips explain derivations; they do not hide the answer (EU5 community feedback on over-nesting).

---

## 2. Surface Ladder

Rooted in `kuro_tactical.tres`. Alpha values are part of the token; panels are slightly translucent so the map stays perceptible behind chrome.

| Token | Hex | Godot `Color` | Role |
| :--- | :--- | :--- | :--- |
| `obsidian_void` | `#0D1117` | `Color(0.051, 0.067, 0.090, 1.0)` | Root backdrop, logo canvas, modal letterbox |
| `track_recessed` | `#0C1016` | `Color(0.048, 0.062, 0.088, 0.98)` | Progress troughs, debug console |
| `input_recessed` | `#0E1218` | `Color(0.055, 0.070, 0.095, 0.98)` | Inputs, search, command line |
| `panel_base` | `#151A22` | `Color(0.082, 0.102, 0.133, 0.94)` | Top Bar, drawer, inspector, modals |
| `panel_elevated` | `#1B222D` | `Color(0.106, 0.133, 0.176, 0.96)` | Nested cards, tooltip body, dropdowns |
| `control_normal` | `#212A37` | `Color(0.130, 0.165, 0.215, 0.95)` | Buttons, list rows, inactive tabs |
| `control_hover` | `#303D4F` | `Color(0.190, 0.240, 0.310, 1.0)` | Hovered/focused controls |
| `archival_paper` | `#EAE2D0` | `Color(0.918, 0.886, 0.816, 1.0)` | Era I–II broadsheet surface |
| `archival_paper_elevated` | `#F4EFE3` | `Color(0.957, 0.937, 0.890, 1.0)` | Light-mode lockups, masthead highlight |

**Border hairlines (always 1 px):** `hairline_panel #384557`, `hairline_track #3D4D61`, `hairline_control #45546B`, `hairline_input #52637D`, `archival_rule #5C5243`.

**Elevation rule:** each step up the ladder adds ~+4 L\*. Never skip more than two steps between a container and its child. Elevation comes from fill + hairline, never from drop shadows larger than 2 px.

### Antique Brass

| Token | Hex | Role |
| :--- | :--- | :--- |
| `brass_muted` | `#6E5020` | Rivets, disabled brass, inner fillets |
| `brass_deep` | `#9A6D24` | Recess/shadow bevel, seal rims |
| `brass_primary` | `#D99B38` | Primary CTA fill, hover border, active tab bar |
| `brass_hover` | `#F2C26B` | Top-edge catch-light, pressed border, CTA hover |
| `brass_wash` | `#D99B38` @ 18% | Active tab wash, focus ring halo |

---

## 3. Text & Semantic Colors

| Token | Hex | Role |
| :--- | :--- | :--- |
| `text.primary` | `#E6EDF5` | Default label and button text |
| `text.input` | `#EBF2FA` | LineEdit text |
| `text.hover_warm` | `#FFF5E0` | Button hover text |
| `text.secondary` | `#A6B4C4` | Supporting labels, units |
| `text.muted` | `#8798AC` | Metadata, disabled-adjacent captions |
| `text.inverse` | `#12171F` | Text on brass fills |
| `text.archival_ink` | `#181A1E` | Broadsheet body |
| `text.archival_muted` | `#4A463D` | Broadsheet bylines, captions |
| `semantic.positive` | `#3DB87A` | Gains, Clear Advantage, alliance, progress fill |
| `semantic.warning` | `#E5A93B` | Contested, strained supply, low control |
| `semantic.danger` | `#EB6C63` (deep `#B8322E`) | Deficits, war, Disadvantage, encirclement |
| `semantic.intel` | `#4E9AD6` (deep `#2D6694`) | Research, recon, diplomacy, tooltip keywords |
| `semantic.frontier` | `#DFCFA6` (alt `#B8C7D9`) | Repeatable `2100+` tech, Era IV prestige |

Each semantic color has a `bg_tint` (see `tokens.json`) for chip and pill backgrounds. Chips use `bg_tint` fill + semantic text + 1 px semantic border at 60% alpha.

### 3.1 Verified Contrast (WCAG 2.2)

Computed with the WCAG relative-luminance formula against opaque hex values.

| Foreground | Background | Ratio | Rating |
| :--- | :--- | :-: | :-: |
| `text.primary #E6EDF5` | `panel_base #151A22` | 14.80 | AAA |
| `text.primary #E6EDF5` | `control_normal #212A37` | 12.27 | AAA |
| `text.primary #E6EDF5` | `control_hover #303D4F` | 9.34 | AAA |
| `text.secondary #A6B4C4` | `panel_base #151A22` | 8.27 | AAA |
| `text.secondary #A6B4C4` | `control_normal #212A37` | 6.86 | AA |
| `text.muted #8798AC` | `panel_base #151A22` | 5.92 | AA |
| `text.muted #8798AC` | `control_normal #212A37` | 4.90 | AA |
| `text.inverse #12171F` | `brass_primary #D99B38` | 7.44 | AAA |
| `text.inverse #12171F` | `brass_hover #F2C26B` | 10.88 | AAA |
| `brass_primary #D99B38` | `panel_base #151A22` | 7.23 | AAA |
| `semantic.positive #3DB87A` | `panel_base #151A22` | 6.93 | AA |
| `semantic.warning #E5A93B` | `panel_base #151A22` | 8.37 | AAA |
| `semantic.danger #EB6C63` | `panel_base #151A22` | 5.70 | AA |
| `semantic.danger #EB6C63` | `control_normal #212A37` | 4.73 | AA |
| `semantic.intel #4E9AD6` | `panel_base #151A22` | 5.75 | AA |
| `semantic.frontier #DFCFA6` | `panel_base #151A22` | 11.32 | AAA |
| `archival_ink #181A1E` | `archival_paper #EAE2D0` | 13.51 | AAA |
| `archival_muted #4A463D` | `archival_paper #EAE2D0` | 7.29 | AAA |

> [!IMPORTANT]
> `text.muted` is the floor for any readable text on `control_normal`. Never place `text.muted` on `control_hover` or on map terrain. `semantic.danger` deep `#B8322E` is a fill color only; it fails AA as text on dark surfaces.

---

## 4. Regional Bloc Palette (Colorblind-Safe)

Verified with Machado 2009 severe CVD simulation (linear RGB) and pairwise CIELAB ΔE76. "Adjacent" means the blocs share a land border on the Mexico map.

| # | Bloc (EN / ES) | Capital | Palette | Primary | Label ink | Label contrast |
| :-: | :--- | :--- | :--- | :--- | :--- | :-: |
| 1 | Northeast / Noreste | Monterrey | Forged Foundry Steel-Blue | `#1E446C` | `#E6EDF5` | 8.48 |
| 2 | Central Highlands / Altiplano Central | Mexico City | Federal Sovereign Gold | `#E6B03C` | `#12171F` | 9.11 |
| 3 | Gulf & South / Golfo y Sur | Veracruz | Veracruz Jungle Emerald | `#1F6347` | `#E6EDF5` | 6.07 |
| 4 | North / Norte | Chihuahua | Chihuahuan Canyon Crimson | `#8F2C26` | `#E6EDF5` | 6.96 |
| 5 | West / Occidente | Guadalajara | Pacific Agave Azure | `#82C0E3` | `#12171F` | 9.07 |
| 6 | Bajio / Bajío | Queretaro / Leon | Bajio Colonial Limestone | `#DDD3BE` | `#12171F` | 12.10 |
| 7 | Northwest / Noroeste | Hermosillo / Tijuana | Sonoran Burnt Copper | `#D96A24` | `#12171F` | 5.17 |
| 8 | Yucatan Peninsula / Península de Yucatán | Merida | Mayan Caribbean Sea-Jade | `#46A692` | `#12171F` | 6.10 |

| Vision | Min ΔE (all pairs) | Min ΔE (adjacent pairs) |
| :--- | :-: | :-: |
| Normal | 26.6 | 26.6 |
| Deuteranopia | 16.8 | 25.9 |
| Protanopia | 12.1 | 26.8 |
| Tritanopia | 13.7 | 13.7 |

**Design logic:** the eight colors are spread across lightness first (dark: 1, 3, 4; mid: 7, 8; light: 2, 5, 6) and hue second, so CVD collapse along the red-green or blue-yellow axis still leaves a lightness step. The weakest adjacent pair under tritanopia (Northeast ↔ Gulf & South, ΔE 13.7) is resolved by redundancy: distinct crest silhouette, capital label, and the bloc border hatch (Settings → Map → Bloc Patterns).

**Map application:** fill at 100% in the 2D political mode; at `zoom_progress < 0.5` (3D relief) multiply fill by 0.85 and blend 20% with terrain shading. Occupation stripes use the occupier primary at 45° in the LUT secondary row.

---

## 5. Map Mode Palettes

| Mode (key) | Token group | Rule |
| :--- | :--- | :--- |
| Political (`1`) | `map_modes.political` | Bloc fills; national border `#E6EDF5` 95%, state `#8A99AD` 72%, location `#4C5B6E` 45%; friendly front `#4E9AD6`, hostile front `#EB6C63`; selection `#F2C26B` |
| Terrain (`2`) | `map_modes.terrain` | Plains `#7D8F69` (0%), Hills `#9C845E` (−15%), Forest/Jungle `#36644A` (−25%), Urban `#8C96A3` (−30%), Mountain `#5E5852` (−40%), Impassable Sierra `#353230` |
| Supply (`3`) | `map_modes.supply` | 0% `#B8322E` → 25% `#D1602E` → 50% `#E0A336` → 75% `#3DB87A` → 100% `#3B8EC4`; rail corridors `#F2C26B`; hubs `#E6EDF5` |

**Supply CVD check (adjacent-stop ΔE):** Normal 21.5 / 36.1 / 73.3 / 71.0 · Deutan 16.4 / 18.8 / 44.1 / 58.1 · Protan 23.4 / 29.1 / 34.9 / 61.9 · Tritan 14.5 / 31.4 / 81.4 / 16.9. The ramp ends in steel-blue rather than a second green so that "optimal" never collapses into "adequate" for red-green CVD. Locations below 25% supply also receive a diagonal hatch overlay.

**Terrain legend rule:** every terrain swatch in the legend shows its combat modifier as text. The terrain mode is the only mode where impassables are not tinted with the neighbor bloc color.

---

## 6. Typography

All three families ship under the **SIL Open Font License 1.1** (free for commercial use, embeddable in Godot exports and on the web).

| Role | Family | Why |
| :--- | :--- | :--- |
| Display / editorial | **Newsreader** (variable `opsz` 6–72, `wght` 400–700, italic) | Optical sizing gives a true headline cut for broadsheets and a sturdy text cut for map labels. Carries the archival-press voice without Cinzel's all-caps limitation (Spanish lowercase accents read cleanly). |
| UI sans | **Inter** (variable `opsz`, `wght` 400–700) | Highest small-size legibility of the OFL sans families; tall x-height; full Latin Extended (`ñ á é í ó ú ü ¿ ¡`); native `tnum` and `cv05` (single-story `l` disambiguation). |
| Telemetry mono | **JetBrains Mono** (`wght` 400–700) | Fixed advance by construction; `zero` slashed-zero for checksums and IDs; distinct `1 l I` for console input. |

Fallback stacks are in `tokens.json → typography.families.*.fallback_stack`.

### 6.1 Type Scale (1080p logical px)

| Token | Family | Size | Line height | Weight | Tracking | Use |
| :--- | :--- | :-: | :-: | :-: | :-: | :--- |
| `H1` | Newsreader | 32 | 1.15 | 600 | +0.04 em | Screen titles, broadsheet headline |
| `H2` | Newsreader | 24 | 1.20 | 600 | +0.03 em | Modal titles, event headlines, dossier titles |
| `H3` | Newsreader | 18 | 1.28 | 600 | +0.02 em | Drawer sections, inspector title |
| `H4` | Inter | 15 | 1.33 | 600 | +0.02 em | Card headers, tab labels, CTA text |
| `Body` | Inter | 14 | 1.48 | 400 | 0 | Default UI copy (`default_font_size = 14`) |
| `Caption` | Inter | 12 | 1.40 | 500 | +0.02 em | Metadata, effect sublabels |
| `Micro` | Inter | 11 | 1.30 | 600 | +0.08 em, UPPERCASE | Overlines, stamps, keycaps |
| `Telemetry_LG` | JetBrains Mono | 15 | 1.20 | 600 | 0 | Top Bar values, date |
| `Telemetry_SM` | JetBrains Mono | 12 | 1.25 | 500 | 0 | Deltas, modifier chips, FPS/Tick, checksum, console |

**Floor:** nothing below 11 px at 1080p. `Micro` is never used for sentences.

### 6.2 OpenType Configuration

| Feature | Tag int (Godot dictionary key) | Applied to |
| :--- | :-: | :--- |
| `tnum` tabular figures | `1953396077` | Inter (all numeric labels), JetBrains Mono |
| `zero` slashed zero | `2053468783` | JetBrains Mono |
| `cv05` single-story `l` | `1668689973` | Inter |

Godot 4 stores `FontVariation.opentype_features` with integer tag keys. Generate them at runtime with `TextServerManager.get_primary_interface().name_to_tag("tnum")` or use the literals above in `.tres`. Exact resources: [GODOT4_HANDOFF.md §3](GODOT4_HANDOFF.md#3-fonts-opentype-tnum-configuration).

### 6.3 Localization Expansion (EN → ES)

- Spanish runs 15–25% longer than English in UI strings. Every container sized for text reserves **+20%** over the English measure.
- Buttons and tabs: `autowrap` off, `clip_text` off, `text_overrun_behavior = OVERRUN_TRIM_ELLIPSIS` only as a last resort. Decision buttons wrap to a maximum of 2 lines.
- String budgets (characters, including spaces) are enforced per surface in [SCREEN_BLUEPRINTS.md §0.3](SCREEN_BLUEPRINTS.md#03-string-budgets-bilingual-expansion-guards-en-es-20) and [NEWS_AND_EVENTS_SYSTEM.md §3.2](NEWS_AND_EVENTS_SYSTEM.md#32-budgets).
- Number formatting is locale-aware: EN `1,250.5` / ES `1 250,5` (thin space grouping). Tabular slots are sized for the longer form.

---

## 7. Spacing, Layout, Shape

**Grid:** 4 px base. Scale `xxs 2 · xs 4 · sm 8 · md 12 · lg 16 · xl 24 · 2xl 32 · 3xl 48`. Component padding uses `sm`/`md`; section gaps use `lg`/`xl`.

**Layout targets (1920×1080 logical):**

| Element | Size |
| :--- | :--- |
| Top Bar height | 44 |
| Left tab rail width | 56 |
| Primary drawer width | 420 (max) |
| State Inspector | 320 × 280 (drawer open) / 320 × 420 (drawer closed) |
| Combat Forecast card | 296 wide (hover-only, excluded from map budget) |
| Map Mode Bar | 176 × 44 |
| News ticker height | 30 (spans map region only) |

**Visible map at 1080p** (computed): drawer + compact inspector **65.4%** · drawer only **69.7%** · inspector only **83.6%** · chrome only **90.1%**. The compact inspector state exists to keep the worst case above the 65% floor.

**Radii:** `progress_fill 2 · control 3 · panel 4 · modal 6 · pill 999`. Matches `kuro_tactical.tres`.

**Chamfers:** ornate frames use an 8 px 45° corner cut (texture-based); the app icon uses a 14% chamfer. Flat `StyleBoxFlat` panels keep the 4 px radius; do not mix chamfer and radius on the same element.

**Borders:** 1 px hairline everywhere; 2 px only for the active tab indicator and keyboard focus ring.

### 7.1 9-Slice Frames (verified)

Measured from the generated PNGs (PIL pixel scan). Source values are in source-texture pixels; runtime values apply after the crop + downscale export defined in [GODOT4_HANDOFF.md §4](GODOT4_HANDOFF.md#4-9-slice-styleboxtexture-measurements-verified).

| Asset | Source region | Source margins L/T/R/B | Runtime scale | Runtime size | Runtime margins L/T/R/B |
| :--- | :--- | :--- | :-: | :-: | :--- |
| [`panel_frame_9slice.png`](../../design/brand-kit/ui-kit/panel_frame_9slice.png) | `(50, 50, 923, 923)` | 112 / 112 / 112 / 112 | 0.25 | 231 × 231 | 28 / 28 / 28 / 28 |
| [`modal_frame_ornate_9slice.png`](../../design/brand-kit/ui-kit/modal_frame_ornate_9slice.png) | `(68, 72, 887, 880)` | 160 / 148 / 160 / 148 | 0.5 | 444 × 440 | 80 / 74 / 80 / 74 |
| [`button_states_sheet.png`](../../design/brand-kit/ui-kit/button_states_sheet.png) (per state) | 4 × `(68, y, 1208, 140)` | 40 / 32 / 40 / 32 | 0.25 | 302 × 35 | 10 / 8 / 10 / 8 |

Use: `panel_frame` for the drawer, inspector, and dossier cards. `modal_frame_ornate` for Tier 1/Tier 2 modals and Pause. Flat `StyleBoxFlat` (from `.tres`) for the Top Bar, tooltips, list rows, and anything under 48 px tall.

---

## 8. Motion

| Token | ms | Easing | Use |
| :--- | :-: | :--- | :--- |
| `micro_hover` | 120 | `standard_out` | Button hover fill/border |
| `control_state` | 150 | `standard_out` | Toggle, segmented control, slider thumb |
| `drawer_slide` | 180 | `standard_out` | Primary drawer open (`standard_in` 150 on close) |
| `modal_enter` | 220 | `standard_out` | Event modal: opacity 0→1 + translate 8 px up |
| `modal_exit` | 160 | `standard_in` | Modal dismiss |
| `news_dispatch_enter` | 240 | `standard_out` | Tier 1 broadsheet: opacity + scale 0.98→1.0 |
| `tooltip_fade` | 120 | linear | Tooltip in/out |
| `tooltip_lock_delay` | 350 | — | Hover dwell before a tooltip appears |

- `standard_out = cubic-bezier(0.16, 1, 0.3, 1)` → Godot `Tween.TRANS_CUBIC` + `EASE_OUT`. `standard_in = cubic-bezier(0.4, 0, 1, 1)` → `TRANS_QUAD` + `EASE_IN`.
- **No motion** on: map mode switch (instant LUT swap), speed changes, Top Bar value updates, keyboard-triggered tab switches (content swaps instantly; only the 2 px brass indicator slides, 120 ms).
- Animate only `modulate`, `position`, and `scale`. Never animate `size` or `custom_minimum_size` (forces container relayout).
- **Reduced motion** (Settings → Accessibility): all transforms collapse to an 80 ms opacity crossfade.
- Every tween is interruptible: starting a new tween on the same property kills the previous one.

---

## 9. Audio Cue Taxonomy

Direction: tactile brass, steel drafting tools, paper, low war-room telemetry. No sci-fi chirps, no synth risers. Audio ships in `v0.3` (ADR-011); IDs are reserved now so UI code can emit them.

| Cue ID | Category | ms | Character | Trigger |
| :--- | :--- | :-: | :--- | :--- |
| `ui_hover_subtle` | ui | 35 | Damped steel tick, −18 dBFS | Hover on primary controls only (not list rows) |
| `ui_click_primary` | ui | 75 | Brass detent click, −12 dBFS | Button press |
| `ui_tab_switch` | ui | 110 | Brass ledger slide, −14 dBFS | Primary tab open/close |
| `ui_error_blocked` | ui | 140 | Muffled iron thud, −12 dBFS | Invalid action, insufficient resources |
| `sim_speed_step` | clock | 60 | Escapement click, pitch rises with speed | Speed change |
| `sim_pause_toggle` | clock | 120 | Pocket-watch clasp | Pause/resume |
| `map_mode_switch` | map | 95 | Vellum overlay snap | Keys `1`–`3` |
| `corps_order_confirm` | warfare | 160 | Map pin on oak table | Move/attack order |
| `battle_start_alert` | warfare | 420 | Muted artillery + bell | Battle begins on player territory |
| `capital_autocapture` | warfare | 550 | Brass stamp + snare roll | State capital capture completes |
| `news_era1_dispatch` | news | 650 | Newspaper fold + letterpress thump | Tier 1, 1900–1949 |
| `news_era2_cable` | news | 600 | Teletype burst + rubber stamp | Tier 1, 1950–1999 |
| `news_era3_wire` | news | 450 | Two-tone wire chime | Tier 1, 2000–2049 |
| `news_era4_orbital` | news | 500 | Brass-platinum telemetry pulse | Tier 1, 2050+ |
| `event_decision_confirm` | event | 260 | Pen stroke + seal press | Tier 2 option chosen |

Loudness: UI bus normalized to −23 LUFS integrated (EBU R128); no cue exceeds −1 dBTP. At speed 5, `sim_*` and `ui_hover_subtle` are rate-limited to 1 per 100 ms.

---

## 10. Anti-Reflow Rules (ADR-011)

1. **Fixed numeric slots.** Every live number sits in a `Label` with `custom_minimum_size.x` sized for its longest locale form in `Telemetry_LG`/`Telemetry_SM`, `horizontal_alignment = RIGHT`, `tnum` on.
2. **Skip unchanged text.** `if label.text != new_text: label.text = new_text`. Never assign every frame.
3. **Version-gated redraw.** Panels redraw only when `UiStore` reports a new `snapshot_version` and the panel is visible.
4. **No layout animation.** Animate transforms and `modulate` only (§8).
5. **Pre-sized containers.** Drawers, inspector, and modals have fixed widths; content scrolls rather than resizing the container.
6. **Map labels** rebuild only on `labels_version` change.
7. **Icon slots are fixed.** Icons render at 16, 20, 24, or 32 px only; never scale to fit text.
8. **Locale switch** triggers one full relayout, then the rules above apply.

---

## 11. Iconography

| Sheet | Grid | Cells (row-major) |
| :--- | :-: | :--- |
| [`tactical_icons_core_sheet.png`](../../design/brand-kit/ui-kit/tactical_icons_core_sheet.png) | 4 × 3 | Money · Industrial Material · Manpower · Stability / Political Power (Country & Laws tab) · Infantry · Artillery · Armor / Civilian Factory · Military Factory · Infrastructure & Rail · Fortification |
| [`map_modes_and_alerts_icons.png`](../../design/brand-kit/ui-kit/map_modes_and_alerts_icons.png) | 3 × 3 | Political · Terrain · Supply / War Declared · Encirclement · Capital Auto-Capture / Peace Treaty · External Market · Frontier (`2100+`) |

Icons are tile-backed (obsidian tile + brass/ivory charge). Render sizes: 32 px (tab rail, map mode bar), 24 px (inspector headers, alert pills), 20 px (Top Bar), 16 px (inline chips). Atlas coordinates: [GODOT4_HANDOFF.md §5](GODOT4_HANDOFF.md#5-atlastexture-slicing-coordinates).

> [!NOTE]
> The tab rail needs four tab icons. Use `Political Power` (tactical r1c0) for `Country & Laws`, `Infantry` crossed rifles (tactical r1c1) for `Weapons & Tech` in `v0.1` (a dedicated caliper icon is planned for `v0.2`), `External Market` globe (alerts r2c1) for `Diplomacy & Market`, and `Armor` (tactical r1c3) for `Army`.
