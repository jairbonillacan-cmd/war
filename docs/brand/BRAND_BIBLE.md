# Brand Bible — Devand · Kuro Engine · Total Horizon

- **Status:** v1.0 (Lean MVP `v0.1`)
- **Tokens:** [`tokens.json`](../../design/brand-kit/tokens.json) · **Asset index:** [`manifest.json`](../../design/brand-kit/manifest.json)
- **Related:** [UI_DESIGN_SYSTEM.md](UI_DESIGN_SYSTEM.md), [SCREEN_BLUEPRINTS.md](SCREEN_BLUEPRINTS.md), [NEWS_AND_EVENTS_SYSTEM.md](NEWS_AND_EVENTS_SYSTEM.md), [GODOT4_HANDOFF.md](GODOT4_HANDOFF.md)

---

## 1. Brand Architecture

```mermaid
flowchart TD
    DEVAND["Devand\nStudio (endorser)"] --> KURO["Kuro Engine\nTechnology (ingredient brand)"]
    DEVAND --> TH["Total Horizon\nFlagship franchise (master brand for players)"]
    KURO --> TH
    TH --> EP["EraPacks / Data Packs\n(sub-brand, always under Total Horizon)"]
```

| Level | Brand | Role | Voice | Where it appears |
| :--- | :--- | :--- | :--- | :--- |
| Studio | **Devand** | Maker and endorser | Quiet, architectural, precise | Boot splash stage 1, launcher footer, credits, storefront publisher field |
| Technology | **Kuro Engine** | Ingredient brand; signals determinism and performance | Technical, exact, numeric | Boot splash stage 2, "Powered by" badge, F1 console header, benchmark/checksum surfaces |
| Franchise | **Total Horizon** | The product players buy and talk about | Authoritative, historical, sweeping | Everything player-facing; always the largest mark on any surface |

**Hierarchy rule:** on any single surface, Total Horizon is dominant. Devand and Kuro Engine appear together only in the launcher footer and credits, never larger than 25% of the Total Horizon mark's width.

**Material concept — "Obsidian Brass & Tactical Cartography":** anodized obsidian surfaces, brushed antique brass hardware, archival cartographic paper, 1 px steel hairlines. Reference board: [`master_style_anchor.png`](../../design/brand-kit/style/master_style_anchor.png).

---

## 2. Logo System

### 2.1 Assets

| Mark | Asset | Composition |
| :--- | :--- | :--- |
| Total Horizon — hero lockup | [`total_horizon_logo_hero.png`](../../design/brand-kit/logos/total_horizon_logo_hero.png) | Compass-rose medallion (8-point rose inside a graduated brass ring) + serif wordmark: `TOTAL` in brass, `HORIZON` in ivory, brass horizon rule beneath |
| Total Horizon — stacked lockup | [`total_horizon_logo_stacked.png`](../../design/brand-kit/logos/total_horizon_logo_stacked.png) | Medallion above two-line wordmark + `1900 — 2100+` subtitle |
| Total Horizon — app icon (glyph) | [`total_horizon_app_icon.png`](../../design/brand-kit/logos/total_horizon_app_icon.png) | **Horizon Dial glyph:** simplified tick-free brass dial ring framing a 4-point cardinal star over a brass horizon arc on a chamfered obsidian tile inside a 6% `#0D1117` margin |
| Devand — studio mark | [`devand_studio_logo.png`](../../design/brand-kit/logos/devand_studio_logo.png) | Architectural geometric `D` monogram + wide-tracked `DEVAND` sans wordmark |
| Kuro Engine — badge | [`kuro_engine_badge.png`](../../design/brand-kit/logos/kuro_engine_badge.png) | Hexagonal node mark + `POWERED BY` eyebrow + `KURO ENGINE` wordmark |
| Lockup matrix | [`brand_lockups_sheet.png`](../../design/brand-kit/logos/brand_lockups_sheet.png) | 3 × 3: {Total Horizon, Devand, Kuro Engine} × {Dark, Light, Monochrome} |

### 2.2 Mark Hierarchy (Total Horizon)

| Tier | Mark | Use from | Use until |
| :-: | :--- | :--- | :--- |
| A | Hero horizontal lockup | Launcher hero, main menu, storefront header, trailers | Min 240 px wide |
| B | Stacked lockup | Box art, capsules with square/vertical space, loading screens | Min 120 px wide |
| C | Compass-rose medallion alone | Watermarks, seals on Tier 1 news, save-file thumbnails | Min 48 px |
| D | Horizon Dial glyph | App icon, taskbar, favicon, `.kurosave` file icon | 16 px |

The glyph (Tier D) is the simplified reduction of the medallion: a bold tick-free brass dial ring framing the four cardinal points and the horizon arc, with intercardinal spokes and degree graduations removed. Never place Tier C and Tier D on the same surface.

### 2.3 Clearspace

Unit **X = cap height of the `T` in `TOTAL`** at the rendered size.

| Mark | Clearspace (all sides) |
| :--- | :--- |
| Hero lockup | 1 X |
| Stacked lockup | 1 X |
| Medallion / glyph | 0.25 × medallion diameter |
| Devand mark | Height of the `D` monogram × 0.5 |
| Kuro Engine badge | Height of the hexagon × 0.5 |

No text, UI, or image edge enters clearspace. Clearspace may overlap flat `obsidian_void` or `panel_base` only.

### 2.4 Minimum Sizes

| Mark | Digital min | Print min |
| :--- | :--- | :--- |
| Hero lockup | 240 px wide | 40 mm |
| Stacked lockup | 120 px wide | 25 mm |
| Medallion | 48 px | 10 mm |
| Glyph | 16 px | 5 mm |
| Devand mark | 96 px wide | 18 mm |
| Kuro badge | 140 px wide (with `POWERED BY`) · 32 px (hexagon alone) | 24 mm |

### 2.5 Small-Size Legibility (App Icon)

Export from the 1024 px master. Sizes: `1024, 512, 256, 128, 64, 48, 32, 24, 16`.

| Size | Rule |
| :-: | :--- |
| ≥ 64 px | Master as-is (frame, tile bevel, star, arc) |
| 32–48 px | Remove tile inner bevel; frame becomes a flat 2 px brass border; star and arc keep brushed texture off (flat `#D99B38`) |
| 16–24 px | Frame becomes a 1 px `#9A6D24` outline; star 10 px tall at 16 px, snapped to the pixel grid; arc 1 px `#D99B38` (2 px at 24); tile flat `#151A22` |

Downscale with a Lanczos filter, then hand-correct 16/24/32 px on the pixel grid. Test against both light and dark taskbars; the brass frame must separate the tile from a dark taskbar.

> [!NOTE]
> All 32 studio master PNGs under `design/brand-kit/` are 24-bit `RGB` masters on flat anodized obsidian (`#0D1117`/`#0E1218`). Engineers extract `RGBA` runtime alpha assets into `client-godot/assets/` using the offline pipeline in [GODOT4_HANDOFF.md §1](GODOT4_HANDOFF.md#1-asset-preparation-alpha-extraction-pipeline) before compositing logos or emblems over key art, the 3D globe, or archival paper.

### 2.6 Color Usage

| Variant | Background | Mark colors |
| :--- | :--- | :--- |
| Dark (default) | `#0D1117` / `#151A22` | `TOTAL` + medallion `#D99B38`→`#F2C26B` brass; `HORIZON` `#E6EDF5` |
| Light | `#EAE2D0` / `#F4EFE3` | Medallion + `TOTAL` `#9A6D24`; `HORIZON` `#181A1E` |
| Monochrome | Any flat surface | Single color: `#E6EDF5` on dark, `#181A1E` on light. Used for stencils, single-color print, video overlays |

### 2.7 Misuse (Anti-Slop)

Never:
1. Recolor the brass to purple, magenta, cyan, neon green, or any gradient outside the brass ladder.
2. Add outer glow, bloom, lens flares, or glass/blur plates behind a mark.
3. Stretch, skew, rotate, or apply perspective to a lockup.
4. Change the wordmark typeface, set it in all-lowercase, or re-track it.
5. Swap the colors of `TOTAL` and `HORIZON`.
6. Place the dark-variant mark on archival paper or a busy part of key art without a 1 X obsidian clear zone.
7. Combine the medallion and the glyph in one composition.
8. Add taglines, emoji, sparkle icons, or "NEW" badges inside clearspace.
9. Use AI-generated text artifacts: any lockup with a misspelled or extra glyph is rejected.
10. Show Devand or Kuro Engine larger than Total Horizon on a player-facing surface.

---

## 3. Boot Splash Storyboard

Reference: [`boot_splash_sequence.png`](../../design/brand-kit/keyart/boot_splash_sequence.png). Total ≤ 6.0 s. Any key, click, or gamepad button skips to the next stage; a second input skips to the main menu. After first launch, stages 1–2 auto-skip (Settings → General → Show intro splash).

| Stage | Time | Content | Motion | Audio |
| :-: | :--- | :--- | :--- | :--- |
| 1 · Devand | 0.0–1.8 s | `devand_studio_logo` centered, 18% of screen width, on `#0D1117` | Fade in 400 ms, hold, fade out 300 ms | Single brass detent (`ui_click_primary`, −18 dBFS) |
| 2 · Kuro Engine | 1.8–3.6 s | `kuro_engine_badge`, 22% width; Micro caption `DETERMINISTIC SIMULATION · BUILD <hash8>` in `text.muted` | Fade in 300 ms; hexagon hairline draws 600 ms; fade out 300 ms | Low telemetry pulse |
| 3 · Total Horizon | 3.6–6.0 s | Hero lockup 40% width over a slow brass meridian sweep across the horizon line; loading bar (2 px brass on `track_recessed`) at bottom 8% | Lockup fades in 500 ms; meridian sweep linear 2.4 s; hands off to main menu globe with 240 ms crossfade | `news_era4_orbital` swell at −14 dBFS |

Loading work runs underneath all three stages; if loading finishes early, stage 3 still completes its sweep (no hard cut). If loading exceeds 6 s, stage 3 holds with the bar progressing; never loop stages 1–2.

---

## 4. Storefront & Key Art

Hero key art: [`launcher_hero_banner.png`](../../design/brand-kit/keyart/launcher_hero_banner.png).

| Capsule (Steam) | Size | Logo | Rules |
| :--- | :--- | :--- | :--- |
| Header capsule | 920 × 430 | Hero lockup, ≥ 55% width | Globe/Mexico right; logo left in the art's breathing room |
| Small capsule | 462 × 174 | Hero lockup, ≥ 80% width | Logo must be legible at 120 px wide; drop all secondary art detail |
| Main capsule | 1232 × 706 | Hero lockup, ≥ 45% width | Full key art; Mexico visible on globe |
| Vertical capsule | 748 × 896 | Stacked lockup | Globe lower half; logo upper third |
| Library hero | 3840 × 1240 | None (logo is a separate asset) | No text in art |
| Library logo | 1280 × 720 max, transparent | Hero lockup | Requires runtime RGBA alpha export ([GODOT4_HANDOFF.md §1](GODOT4_HANDOFF.md#1-asset-preparation-alpha-extraction-pipeline)) |
| Page background | 1438 × 810 | None | Darken art to ≤ 30% luminance |

Rules:
1. Logo sits on obsidian or deep shadow areas only; minimum contrast between logo ivory and local background 7:1.
2. No UI screenshots inside capsules (Steam guideline); screenshots go in the screenshot carousel.
3. No review quotes, award laurels, or discount badges baked into art.
4. Key art palette stays within surfaces + brass + bloc colors; no purple/neon grading.
5. Mexico must be readable on the globe in every capsule large enough to show the globe.
6. Localized capsules: wordmark stays `TOTAL HORIZON` in all locales; only subtitles localize (`Gran Estrategia · 1900 — 2100+`).

---

## 5. Era-Adaptive Identity Matrix

The core identity (marks, typefaces, surface ladder, brass) is constant across eras. Eras modulate accents, news format, texture, and audio only. Gameplay chrome (Top Bar, drawer, inspector) never changes per era, so players never relearn the UI.

| Dimension | Era I · 1900–1949 | Era II · 1950–1999 | Era III · 2000–2049 | Era IV · 2050–2100+ |
| :--- | :--- | :--- | :--- | :--- |
| Token key | `era1_1900_1949` | `era2_1950_1999` | `era3_2000_2049` | `era4_2050_2100_plus` |
| Name (EN / ES) | Industrial Sovereign / Soberanía Industrial | Cold War Geopolitics / Geopolítica de Guerra Fría | Modern Strategic Command / Mando Estratégico Moderno | Horizon Frontier / Frontera del Horizonte |
| Accent primary | `#C68B33` tarnished bronze | `#C99846` cable brass | `#D99B38` brand brass | `#DFCFA6` platinum-gold |
| Accent secondary | `#7E3B2B` oxblood | `#3E6B89` diplomatic steel | `#4E9AD6` intel blue | `#69B3C7` stratospheric steel |
| Medallion finish | Tarnished bronze, heavier patina | Satin brass | Brushed brass (master) | Brushed platinum-gold, thinner ring |
| Tier 1 news format | Letterpress broadsheet on `#EAE2D0` | Teletype cable on `#DFDBD0`, red stamp `#B83B33` | Obsidian intelligence brief on `#151A22` | Orbital telemetry dossier on `#0F151E` |
| News typography | Newsreader 700, opsz 72, justified columns | JetBrains Mono header + Newsreader body | Inter headline 700 + Newsreader deck | Newsreader 500 italic deck + Inter 600 headline |
| Seal / stamp | Crimson wax seal with medallion | Rectangular rubber stamp `CLASIFICADO / CLASSIFIED` | Live-wire chevron tag | Platinum hairline medallion |
| Texture | Paper grain, ink spread | Halftone, carbon smudge | None (flat obsidian) | None; 1 px vector diagram lines |
| Loading screen art | Sepia rail/sierra plate | Brutalist foundry plate | Gulf port plate | Orbital tether plate |
| Audio signature | `news_era1_dispatch` | `news_era2_cable` | `news_era3_wire` | `news_era4_orbital` |
| Repeatable tech chip | — | — | — | `semantic.frontier` + `2100+` level badge |

**Era switch moment:** the first in-game day of a new era fires one Tier 1 dispatch introducing the era, then swaps accents. Accent swaps tween `modulate` over 240 ms on brand surfaces only.

Era news plates: [`news_era1_1915_earthquake.png`](../../design/brand-kit/news/news_era1_1915_earthquake.png) · [`news_era2_1968_prototype_weapon.png`](../../design/brand-kit/news/news_era2_1968_prototype_weapon.png) · [`news_era3_2030_governors_pact.png`](../../design/brand-kit/news/news_era3_2030_governors_pact.png) · [`news_era4_2095_frontier_horizon.png`](../../design/brand-kit/news/news_era4_2095_frontier_horizon.png).

---

## 6. Regional Bloc Heraldry

All eight emblems share one shield silhouette, rim, camera, lighting, and margin; only the field color and central charge change. Field colors are the CVD-verified bloc primaries ([UI_DESIGN_SYSTEM.md §4](UI_DESIGN_SYSTEM.md#4-regional-bloc-palette-colorblind-safe)).

| # | Bloc | Field | Charge | Asset |
| :-: | :--- | :--- | :--- | :--- |
| 1 | Northeast (Monterrey) | `#1E446C` | Anvil, Cerro de la Silla peaks, gear | [`bloc_northeast_monterrey.png`](../../design/brand-kit/emblems/bloc_northeast_monterrey.png) |
| 2 | Central Highlands (CDMX) | `#E6B03C` | Deep obsidian & brass eagle wings, stepped temple monolith, laurel | [`bloc_central_cdmx.png`](../../design/brand-kit/emblems/bloc_central_cdmx.png) |
| 3 | Gulf & South (Veracruz) | `#1F6347` | Fortified maritime star bastion, naval anchor, energy flame, wave chevrons | [`bloc_gulf_veracruz.png`](../../design/brand-kit/emblems/bloc_gulf_veracruz.png) |
| 4 | North (Chihuahua) | `#8F2C26` | 5-point frontier star, twin maneuver chevrons, northern mesa canyon, railway ties | [`bloc_north_chihuahua.png`](../../design/brand-kit/emblems/bloc_north_chihuahua.png) |
| 5 | West (Guadalajara) | `#82C0E3` | Brushed-brass Jalisco agave rosette, Los Arcos stone arch, Sierra peaks | [`bloc_west_guadalajara.png`](../../design/brand-kit/emblems/bloc_west_guadalajara.png) |
| 6 | Bajio (Queretaro/Leon) | `#DDD3BE` | Queretaro aqueduct arches, central precision gearwheel, 8-point golden star | [`bloc_bajio_queretaro.png`](../../design/brand-kit/emblems/bloc_bajio_queretaro.png) |
| 7 | Northwest (Hermosillo/Tijuana) | `#D96A24` | Pacific desert compass rose, solar horizon arc, twin curved trade meridian arrows | [`bloc_northwest_hermosillo.png`](../../design/brand-kit/emblems/bloc_northwest_hermosillo.png) |
| 8 | Yucatan Peninsula (Merida) | `#46A692` | Stepped Maya pyramid with El Castillo temple shrine, angular solar crown, coastal chevron waves | [`bloc_yucatan_merida.png`](../../design/brand-kit/emblems/bloc_yucatan_merida.png) |

Emblem render sizes: 128 px (dossier), 48 px (diplomacy list), 32 px (Top Bar), 20 px (inspector owner chip). Below 32 px the charge must still read as a distinct silhouette; that silhouette is the non-color identifier for CVD players.

---

## 7. Voice & Copy

- **Tone:** archival, sober, specific. Write like a war-room briefing or a 1930s wire editor, not a marketing deck.
- **Do:** name places, dates, and numbers. "Rail strike halts the Monterrey–Saltillo line" beats "Workers are unhappy".
- **Don't:** exclamation marks in UI, "epic", "ultimate", "revolutionary", emoji, second-person hype.
- **Bilingual parity:** Spanish copy is written, not machine-translated. Keep accents (`Bajío`, `Querétaro`, `Yucatán`) in player-facing strings; engineering keys stay ASCII English (`bajio`, `queretaro`).

---

## 8. Asset Index

Full machine-readable index with dimensions, import presets, 9-slice and atlas metadata: [`manifest.json`](../../design/brand-kit/manifest.json).

| Category | Assets |
| :--- | :--- |
| Style | [`master_style_anchor.png`](../../design/brand-kit/style/master_style_anchor.png) |
| Logos | [`total_horizon_logo_hero.png`](../../design/brand-kit/logos/total_horizon_logo_hero.png) · [`total_horizon_logo_stacked.png`](../../design/brand-kit/logos/total_horizon_logo_stacked.png) · [`total_horizon_app_icon.png`](../../design/brand-kit/logos/total_horizon_app_icon.png) · [`devand_studio_logo.png`](../../design/brand-kit/logos/devand_studio_logo.png) · [`kuro_engine_badge.png`](../../design/brand-kit/logos/kuro_engine_badge.png) · [`brand_lockups_sheet.png`](../../design/brand-kit/logos/brand_lockups_sheet.png) |
| Key art | [`launcher_hero_banner.png`](../../design/brand-kit/keyart/launcher_hero_banner.png) · [`boot_splash_sequence.png`](../../design/brand-kit/keyart/boot_splash_sequence.png) |
| Concepts | [`concept_launcher_desktop.png`](../../design/brand-kit/concepts/concept_launcher_desktop.png) · [`concept_main_menu_globe.png`](../../design/brand-kit/concepts/concept_main_menu_globe.png) · [`concept_bloc_selection.png`](../../design/brand-kit/concepts/concept_bloc_selection.png) · [`concept_ingame_hud_overview.png`](../../design/brand-kit/concepts/concept_ingame_hud_overview.png) · [`concept_news_and_event_modals.png`](../../design/brand-kit/concepts/concept_news_and_event_modals.png) |
| Emblems | See §6 |
| News plates | See §5 |
| UI kit | [`panel_frame_9slice.png`](../../design/brand-kit/ui-kit/panel_frame_9slice.png) · [`modal_frame_ornate_9slice.png`](../../design/brand-kit/ui-kit/modal_frame_ornate_9slice.png) · [`button_states_sheet.png`](../../design/brand-kit/ui-kit/button_states_sheet.png) · [`compass_rose_watermark.png`](../../design/brand-kit/ui-kit/compass_rose_watermark.png) · [`tactical_icons_core_sheet.png`](../../design/brand-kit/ui-kit/tactical_icons_core_sheet.png) · [`map_modes_and_alerts_icons.png`](../../design/brand-kit/ui-kit/map_modes_and_alerts_icons.png) |
