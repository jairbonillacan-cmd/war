# Screen Blueprints — Total Horizon (`v0.1`)

- **Status:** v1.0 (Lean MVP `v0.1`)
- **Tokens:** [`tokens.json`](../../design/brand-kit/tokens.json) · **Design system:** [UI_DESIGN_SYSTEM.md](UI_DESIGN_SYSTEM.md)
- **Architecture contract:** [ADR-011](../adr/ADR-011-reactive-godot4-ui-and-localization.md) (Unidirectional Data Flow via `UiStore`, Single Primary Left-Panel Rule, `>= 65%` visible map, `<= 3` clicks for frequent actions)
- **Concepts:** [`concept_launcher_desktop.png`](../../design/brand-kit/concepts/concept_launcher_desktop.png) · [`concept_main_menu_globe.png`](../../design/brand-kit/concepts/concept_main_menu_globe.png) · [`concept_bloc_selection.png`](../../design/brand-kit/concepts/concept_bloc_selection.png) · [`concept_ingame_hud_overview.png`](../../design/brand-kit/concepts/concept_ingame_hud_overview.png)

---

## 0. Global Layout, Scaling & Bilingual Rules

### 0.1 Viewport Scaling (`1080p` & `1440p`)

| Resolution | Godot `stretch/mode` | `content_scale_factor` | Effective Logical Grid | Minimum Visible Map (Drawer + Compact Inspector) |
| :--- | :--- | :-: | :--- | :-: |
| `1920 × 1080` (baseline) | `canvas_items` (`expand`) | `1.00` | `1920 × 1080` | **65.4%** (`1,356,336 px²` map) |
| `2560 × 1440` (high-res) | `canvas_items` (`expand`) | `1.25` (default) or `1.00` (Dense) | `2048 × 1152` (at `1.25`) | **69.2%** (`1.25×`) · **78.8%** (`1.00×`) |
| `3840 × 2160` (4K) | `canvas_items` (`expand`) | `2.00` | `1920 × 1080` | **65.4%** |

- **Fixed-width chrome:** Top Bar (`44 px`), Left Rail (`56 px`), Primary Drawer (`420 px` max), Location Inspector (`320 px`), Map Mode Bar (`176 × 44 px`), Ticker (`30 px`). Extra horizontal/vertical pixels on ultrawide or `1440p` always expand the 3D/2D map canvas, never stretching panels.
- **UI Scale user override:** `Settings → Display → UI Scale`: `90% | 100% | 115% | 125% | 150%`. At `> 115%` on `1080p`, Inspector auto-collapses when a Left Tab opens to protect the `>= 65%` map invariant.

### 0.2 Global Shortcuts

| Key | Action | Context |
| :--- | :--- | :--- |
| `Space` | Pause / Resume simulation | In-game (blocked if `LineEdit` focused) |
| `+` / `-` or `Numpad +/-` | Speed up / slow down (`1–5`) | In-game |
| `Q` / `W` / `E` / `R` | Toggle Left Tabs 1–4 (press active key to close) | In-game |
| `1` / `2` / `3` | Switch Map Mode: `Political` / `Terrain` / `Supply` | In-game |
| `Esc` | Close active modal → close active drawer → open Pause Menu | Global |
| `F1` | Toggle Jomini-Style Debug Console | Global (Phase 0+) |
| `F5` / `F9` | Quick Save (`.kurosave`) / Quick Load | In-game |
| `L` | Toggle News & Event Log in Inspector slot | In-game |
| `WASD` / Arrows / MMB drag | Pan map; Mouse Wheel zooms 3D Globe ↔ 2D Map | In-game & Bloc Select |

### 0.3 String Budgets & Bilingual Expansion Guards (`EN` → `ES` +20%)

Every interactive control reserves `+20%` width over English copy. No button clips single-line text; primary/event CTAs wrap up to 2 lines cleanly.

| Control Class | EN Max Chars | ES Max Chars | Min Width (`1080p`) |
| :--- | :-: | :-: | :-: |
| Primary Nav / Tab Title | 18 | 22 | `180 px` (drawer header) |
| Primary CTA Button | 18 | 22 | `184 px` |
| Compact Action Button | 12 | 15 | `112 px` |
| Segmented Law Option | 12 | 15 | `124 px` |
| Top Bar Resource Tooltip Label | 20 | 24 | `auto` (min `220 px`) |
| Map Mode Pill | 10 | 12 | `54 px` (icon + keycap) |

---

## 1. Desktop Launcher

Reference: [`concept_launcher_desktop.png`](../../design/brand-kit/concepts/concept_launcher_desktop.png). Fixed window `1280 × 760` (resizable down to `1080 × 680`). Information architecture follows Paradox Launcher v2 stripped of store bloat: fastest possible path to `PLAY` / `RESUME` with Playset & EraPack clarity.

```
┌─────────────────────────── 1280 × 760 ────────────────────────────┐
│ [App Icon 24] TOTAL HORIZON LAUNCHER      [EN | ES] [v0.1.0] [— ×]│ 40
├──────────────┬────────────────────────────────────────────────────┤
│ LEFT RAIL    │ HERO BANNER (launcher_hero_banner.png · 1040×340)  │
│ (240 px)     │  [total_horizon_logo_hero · left safe zone]        │
│              │  Playset: Vanilla Mexico v0.1  · Checksum a4f9c210 │
│ ● Home       │  [ ▶ PLAY (brass 200×44) ] [ ↻ RESUME (180×44) ]   │
│ ○ Playsets   ├────────────────────────────────────────────────────┤
│ ○ EraPacks   │ TWO-COLUMN LOWER DECK                              │
│ ○ News       │ [Latest Devand Dispatch]   │ [Active EraPacks]     │
│ ○ Settings   │  2 news cards (read-only)  │  ● 1900–2100 Base     │
│              │                            │  ○ 2100+ Mod Pack     │
├──────────────┴────────────────────────────────────────────────────┤
│ [Devand mark 72w]  [Powered by Kuro Engine 112w]     [Logs / Dir] │ 36
└───────────────────────────────────────────────────────────────────┘
```

- **States:** `Idle` (Play + Resume enabled if `.kurosave` exists), `No Save` (Resume disabled with muted tooltip), `Mod Checksum Mismatch` (amber warning badge next to Playset), `Launching` (Play switches to brass progress bar `Launching Kuro Engine...` / `Iniciando Kuro Engine...`).
- **Shortcuts:** `Enter` launches `PLAY`, `Ctrl+R` triggers `RESUME`, `Alt+1..5` switches launcher rail pages.

| Key | EN | ES |
| :--- | :--- | :--- |
| `launcher.play` | PLAY | JUGAR |
| `launcher.resume` | RESUME (1936-04-12) | CONTINUAR (1936-04-12) |
| `launcher.nav.home` | Home | Inicio |
| `launcher.nav.playsets` | Playsets & Mods | Colecciones y Mods |
| `launcher.nav.erapacks` | EraPacks (1900–2100+) | Paquetes de Era (1900–2100+) |
| `launcher.nav.news` | Devand News | Noticias de Devand |
| `launcher.nav.settings` | Settings | Configuración |

---

## 2. Main Menu (Live 3D Globe)

Reference: [`concept_main_menu_globe.png`](../../design/brand-kit/concepts/concept_main_menu_globe.png). Live Godot `Node3D` dark-relief globe centered on Mexico occupies the right `74%` of the viewport with slow camera drift (`0.6°/s`, disabled under Reduced Motion).

```
┌──────────────────────────── 1920 × 1080 ────────────────────────────┐
│ [obsidian gradient scrim 0..520px]                                  │
│                                                                     │
│  [total_horizon_logo_hero · 380w]          LIVE 3D GLOBE            │
│  1900 — 2100+                              (Mexico centered,        │
│  ─────────────────────────────              antique brass grid &    │
│  [ Continue · Northeast 1936 ] (Brass CTA)  subtle terrain relief)  │
│  [ New Campaign              ]                                      │
│  [ Load Game                 ]                                      │
│  [ EraPacks & Mods           ]                                      │
│  [ Settings                  ]                                      │
│  [ Quit                      ]                                      │
│                                                                     │
│  [EN | ES]                                                          │
│  v0.1.0 · BLAKE3 8f31c9a2                  [Powered by Kuro Engine] │
└─────────────────────────────────────────────────────────────────────┘
```

- **Left menu column:** `360 px` wide, anchored `64 px` from left, vertically centered. Buttons `360 × 44 px`, `8 px` vertical gap.
- **States:** `Continue` highlights the last `.kurosave` bloc emblem (`24 px`), bloc name, and `SimDate` in `Telemetry_SM`. If no save exists, `New Campaign` becomes the primary brass CTA and `Continue` is hidden (never dead gray chrome).
- **Shortcuts:** `Up/Down` navigate menu, `Enter` activate, `F1` debug console.

| Key | EN | ES |
| :--- | :--- | :--- |
| `menu.continue` | Continue | Continuar |
| `menu.new_campaign` | New Campaign | Nueva Campaña |
| `menu.load_game` | Load Game | Cargar Partida |
| `menu.erapacks` | EraPacks & Mods | Paquetes y Mods |
| `menu.settings` | Settings | Configuración |
| `menu.quit` | Quit | Salir |

---

## 3. Scenario & 8-Bloc Selection Screen

Reference: [`concept_bloc_selection.png`](../../design/brand-kit/concepts/concept_bloc_selection.png). Interactive Mexico 3D/2D map occupies left `~70%` (`1340 px` at `1080p`); right-side Dossier Card (`480 px`, `panel_frame_9slice`) updates immediately on clicking any Mexican bloc on the map or in the bottom 8-emblem quick strip.

```
┌───────────────────────────────── 1920 × 1080 ─────────────────────────────────┐
│ [← Back]   SCENARIO: FRAGMENTED MEXICO (1936)  [v0.1]       [1 Pol][2 Ter]    │ 48
├─────────────────────────────────────────────┬─────────────────────────────────┤
│                                             │ BLOC DOSSIER (480 px)           │
│                                             │ [Emblem 96px] NORTHEAST         │
│       INTERACTIVE MEXICO MAP                │               Capital: Monterrey│
│       (8 CVD-verified bloc fills,           │ ─── Identity Trait (.ron) ───── │
│        hover outline #F2C26B,               │ ▲ +15% Military Factory Output  │
│        capital stars, state names)          │ ─── Starting Snapshot ───────── │
│                                             │ States: 2  · Locations: ~5      │
│                                             │ Pop: 1.42M · Mil Factories: 4   │
│                                             │ ─── Campaign Rules ──────────── │
│                                             │ [ ] Ironman   [ ] Observer Mode │
│ [1][2][3][4][5][6][7][8] 8-Bloc Quick Strip │ [ START CAMPAIGN (Brass 44px) ] │
└─────────────────────────────────────────────┴─────────────────────────────────┘
```

- **States:** `Unselected` (default selects `Northeast` so Start Campaign is 1 click away), `Hover` (map polygon brightens +12% luminance + tooltip with Bloc Name & Trait), `Observer Mode ON` (Start CTA reads `START AS OBSERVER` / `INICIAR COMO OBSERVADOR` and bypasses bloc lock).
- **Shortcuts:** `1–8` select Regional Blocs 1–8 directly; `Enter` starts campaign; `Esc` returns to Main Menu.

| Key | EN | ES |
| :--- | :--- | :--- |
| `setup.scenario_title` | Fragmented Mexico | México Fragmentado |
| `setup.trait_header` | Starting Identity Trait | Rasgo de Identidad Inicial |
| `setup.ironman` | Ironman Mode | Modo Ironman |
| `setup.observer` | Observer Mode | Modo Observador |
| `setup.start` | Start Campaign | Iniciar Campaña |

---

## 4. Pause, Save (`.kurosave`) & Settings Modals

All three use [`modal_frame_ornate_9slice.png`](../../design/brand-kit/ui-kit/modal_frame_ornate_9slice.png) centered over a `45%` `#0D1117` scrim, auto-pausing simulation while open.

- **Pause Modal (`380 × 360 px`):** Resume (`Esc`), Save Game, Load Game, Settings, Return to Main Menu, Quit to Desktop. Displays current `SimDate` and `BLAKE3` checksum (`Telemetry_SM`) in footer.
- **Save / Load Modal (`620 × 480 px`):** Displays the `v0.1` slots (1 manual `.kurosave` slot + 1 annual autosave slot, extensible list for `v0.2`) with bloc emblem (`32 px`), bloc name, `SimDate`, real timestamp, file size (`KB`), and checksum badge. Atomic write completes in `< 40 ms` (`NFR-04`); shows a non-blocking `Saved (18 ms)` confirmation toast. Overwriting prompts inline 2-click confirm (`Confirm Overwrite` / `Confirmar Sobrescritura`).
- **Settings Modal (`720 × 540 px`, 4 tabs):**
  1. `Display`: Resolution, Window Mode, UI Scale (`90%–150%`), VSync, Reduced Motion toggle.
  2. `Map & Accessibility`: Bloc Border Hatch Patterns (CVD helper), Terrain Relief Strength, Label Font Size, Auto-pause on P0 Alerts.
  3. `Audio`: Master, UI, Warfare, News Dispatch sliders (dB / `0–100%`, ready for `v0.3`).
  4. `Language & Debug`: Live `English / Español` switcher (instant relayout), Show FPS/Tick Telemetry toggle, `F1` Console Enabled toggle.

| Key | EN | ES |
| :--- | :--- | :--- |
| `modal.pause.title` | Campaign Paused | Campaña en Pausa |
| `modal.save.title` | Save Campaign (.kurosave) | Guardar Campaña (.kurosave) |
| `modal.save.manual` | Manual Save Slot | Ranura Manual |
| `modal.save.autosave` | Annual Autosave | Autoguardado Anual |
| `modal.settings.title` | Settings | Configuración |

---

## 5. In-Game Top Bar

Full viewport width, `44 px` height, `panel_base` (`#151A22`, `94%`) + `1 px` bottom `hairline_panel`. Every numeric field is a fixed-width `Telemetry_LG` / `Telemetry_SM` slot (`tnum`, right-aligned) obeying `ADR-011` anti-reflow rules.

```
┌─────────────────────────────────────────── 1920 × 44 ───────────────────────────────────────────┐
│ [Emblem 32] [Money 96w] [IndMat 96w] [Manpwr 96w] [Stab 76w] [PolPwr 76w] │ [Date 112w] [⏸ 1 2 3 4 5] │ [FPS/ms 96w] [Hash 72w] [⚙] │
└─────────────────────────────────────────────────────────────────────────────────────────────────┘
```

| Slot | Min Width (`1080p`) | Format (`tnum`) | Click Action |
| :--- | :-: | :--- | :--- |
| Bloc Emblem + Name tooltip | `44 px` | `32 × 32 px` shield | Opens Tab 1 (`Country & Laws`) |
| **Money** | `116 px` | `1,420` `+18.4` (`positive`/`danger`) | Opens Tab 1 Economy section |
| **Industrial Material** | `116 px` | `640` `+9.2` | Opens Tab 2 Production section |
| **Manpower** | `104 px` | `84.2K` `+410` | Opens Tab 4 Army section |
| **Stability** | `80 px` | `78%` | Opens Tab 1 Laws section |
| **Political Power** | `80 px` | `145` `+2.1` | Opens Tab 1 Laws section |
| **SimDate** | `124 px` | `1936-04-12` (ISO `YYYY-MM-DD`) | Toggles Pause (`Space`) |
| **Speed Control** | `152 px` | `[⏸]` + 5 pips `1–5` (active pip brass `#D99B38`) | Sets speed; paused state adds `2 px` amber top hairline on clock cluster |
| **Perf Telemetry** | `112 px` | `120 FPS · 0.14ms` (toggleable) | Opens `F1` console summary |
| **Checksum** | `78 px` | `a4f9c210` (`text.muted`) | Copies full `BLAKE3` hash to clipboard |

- **Speed 5 Pause cue:** when paused, the clock cluster border shifts to `warning #E5A93B` and a subtle `PAUSED` / `PAUSA` Micro chip sits directly beneath the date (`18 px` height, centered).

---

## 6. The Four MVP Primary Left Tabs (Single Primary Left-Panel Rule)

Reference: [`concept_ingame_hud_overview.png`](../../design/brand-kit/concepts/concept_ingame_hud_overview.png).
- **Left Icon Rail:** `56 px` wide, docked below Top Bar (`y = 44..1080`), hosting 4 `44 × 44 px` tab buttons (`Q/W/E/R`) + `1` collapse button at bottom. Active tab shows a `2 px` left brass bar (`#D99B38`) and `brass_wash` fill.
- **Primary Drawer:** `420 px` max width (`x = 56..476`), `panel_frame_9slice`. **At most ONE tab open at a time.** Opening Tab B closes Tab A immediately (`180 ms` open, instant content swap when switching tabs). Hidden tabs unsubscribe from `UiStore` redraws (`ADR-011`).

### 6.1 Tab 1 — Country & Laws (`Q`) · `≤ 2` Clicks

```
┌────────────────────── 420 px ──────────────────────┐
│ COUNTRY & LAWS · NORTHEAST                     [×] │
├────────────────────────────────────────────────────┤
│ NATIONAL LAWS (1 click · 50 Political Power each)  │
│  Taxes:        [ Low ] [● Balanced ] [ High ]      │
│  Conscription: [ Vol ] [● Conscript] [ Total ]     │
│  Economy:      [ Civ ] [● Mixed    ] [ War  ]      │
├────────────────────────────────────────────────────┤
│ CONSTRUCTION QUEUE (4 Buildings · State/Location)  │
│  [Civ Factory] [Mil Factory] [Rail/Infra] [Fort]   │
│  1. Nuevo Leon · Mil Factory   [██████░░ 72% · 14d]│
│  2. Tamaulipas · Rail Lv.3     [██░░░░░░ 24% · 41d]│
├────────────────────────────────────────────────────┤
│ TERRITORIAL CONTROL (States < 100% pinned top)     │
│  Coahuila (Annexed)  Control: 42% (+3.1%/mo)       │
│  Nuevo Leon          Control: 100% · Pop 820K      │
└────────────────────────────────────────────────────┘
```

- **3-Click guarantee:** `Q` (or click icon) → click new law segment (confirm inline if Political Power sufficient; disabled with red cost chip if not) = **2 clicks**. Click building button → click map State/Location to queue = **3 clicks**.

| Key | EN | ES |
| :--- | :--- | :--- |
| `tab.country` | Country & Laws | País y Leyes |
| `law.taxes` | Taxes (Low / Balanced / High) | Impuestos (Bajos / Equilibrados / Altos) |
| `law.conscription` | Conscription (Volunteer / Conscription / Total) | Reclutamiento (Voluntario / Servicio / Total) |
| `law.economy` | Economy (Civilian / Mixed / War) | Economía (Civil / Mixta / Guerra) |

### 6.2 Tab 2 — Weapons & Tech (`W`) · `≤ 3` Clicks

Sub-tabs inside drawer header: `[ Designer & Production ]` `[ Tech Tree (10) ]`.

**Sub-view A — 3-Axis Weapon Designer & Production Lines:**
- **Family selector:** 3 segmented tabs (`Infantry` / `Artillery` / `Armor`) with icons from `tactical_icons_core_sheet.png`.
- **3-Axis Designer Card (`panel_elevated`):**
  - Editable model name (`LineEdit`, e.g. `Jaguar Mk.I`).
  - Design Points budget (`6 / 6 DP` in `Telemetry_SM`).
  - 3 tactile horizontal sliders (`0–5` ticks each, keyboard `Left/Right` supported):
    1. `Attack` (`Ataque`)
    2. `Defense / Armor` (`Defensa / Blindaje`)
    3. `Mass Production` (`Producción en Masa` — reduces Industrial Material cost)
  - Live computed stat bar (`Soft/Hard Attack`, `Defense`, `Unit Cost`) + brass `[ Save Model ]` CTA.
- **Production Lines & Anti-Bloat Stockpile:**
  - Active lines per family with factory assignment `[-][ 3 ][+]` and `Line Efficiency` progress bar (`40% → 100%` over 90 days, `#3DB87A` fill).
  - Consolidated `stockpile[Family][TierBucket]` summary row (3 fixed cells, zero per-variant clutter).

**Sub-view B — 10-Node Tech Tree (`3 × 3 + 1` Repeatable `2100+`):**
- Vertical 3-column grid (zero horizontal scroll at `420 px`, each node `122 × 74 px`):
  - Column 1: `Infantry` (`Gen I → Gen II → Gen III`)
  - Column 2: `Artillery & Armor` (`Gen I → Gen II → Gen III`)
  - Column 3: `Industry & Logistics` (`Gen I → Gen II → Gen III`)
- Bottom full-width node (`382 × 78 px`) styled with `semantic.frontier` (`#DFCFA6` platinum-gold hairline + `#2B281E` fill): **Frontier Horizon (`2100+`, `repeatable: true`)** showing `Level N` counter and incremental bonus chip.
- Node states: `Locked` (muted border, prerequisite line `#384557`), `Available` (crisp `#45546B`, hover brass), `Researching` (`intel #4E9AD6` progress bar + days remaining), `Completed` (`positive #3DB87A` check badge).

| Key | EN | ES |
| :--- | :--- | :--- |
| `tab.weapons_tech` | Weapons & Tech | Armas y Tecnología |
| `designer.attack` | Attack | Ataque |
| `designer.defense` | Defense / Armor | Defensa / Blindaje |
| `designer.mass_prod` | Mass Production | Producción en Masa |
| `tech.frontier` | Horizon Frontier (Repeatable) | Frontera Horizonte (Repetible) |

### 6.3 Tab 3 — Diplomacy & Market (`E`) · `≤ 3` Clicks

Sub-tabs: `[ Regional Blocs (7) ]` `[ External Market ]`.

- **Regional Blocs list:** Compact rows (`52 px` tall) sorted by At War → Allied → Relations descending. Each row shows Bloc Emblem (`28 px`), Name, Relations (`-100..+100` in `Telemetry_SM`), Status badge (`At War`, `Allied`, `Neutral`). Expanding a row reveals 1-click actions: `Improve Relations`, `Military Alliance`, `Declare War` (`danger` confirm), or `Peace Treaty` (enabled during war).
- **War & Simple Peace Treaty Drawer Card:** Displays `Warscore (0–100%)` progress bar + `Enemy Capitals Held (X / Y — auto-capitulates at >= 75%)`. Peace Treaty view lists occupied enemy States with checkboxes (`Annex State` cost vs available Warscore) plus `[ Demand Annexation ]` and `[ White Peace ]`.
- **Off-Map External Market (`TerritoryPresence::OffMap`):** Fixed 2-row trade table (`Weapon Batches` by family, `Industrial Material`) showing current buy/sell unit price in Money (reflecting Northwest `-15%` trait or tariff event modifiers), batch selector (`×1 | ×5 | ×10`), and instant `[ Buy ]` / `[ Sell ]` buttons.

| Key | EN | ES |
| :--- | :--- | :--- |
| `tab.diplomacy` | Diplomacy & Market | Diplomacia y Mercado |
| `diplo.alliance` | Military Alliance | Alianza Militar |
| `diplo.declare_war` | Declare War | Declarar Guerra |
| `diplo.peace_treaty` | Peace Treaty | Tratado de Paz |
| `diplo.white_peace` | White Peace | Paz Blanca |
| `market.title` | External Market | Mercado Externo |

### 6.4 Tab 4 — Army (`R`) · `≤ 3` Clicks

- **Header summary:** Total Corps count, Deployed Manpower, Equipment Fulfillment `%`, Average Supply `%`.
- **Corps List:** Scrollable `64 px` rows showing Corps name (`1st Northern Corps`), 3–5 brigade micro-icons (`Infantry / Artillery / Armor`), Organization bar (`#4E9AD6`), Strength bar (`#3DB87A`), Supply `%` badge (colored via Supply ramp), and Entrenchment badge (`+0%..+25%`).
- **Action bar (selected Corps):**
  - Click row selects Corps & pans map; `Right-click` on map issues direct move/attack (`Shift+Right-click` queues).
  - Assisted Frontline toggle buttons: `[ Hold / Manual ]` `[ Frontline: Defend ]` `[ Frontline: Attack ]` (paints crisp blue/crimson war border ribbons on the map).
  - `[ Recruit Corps ]` CTA opens inline 3–5 brigade composition selector (`<= 3` clicks to queue).

| Key | EN | ES |
| :--- | :--- | :--- |
| `tab.army` | Army | Ejército |
| `army.defend` | Frontline: Defend | Frente: Defender |
| `army.attack` | Frontline: Attack | Frente: Atacar |
| `army.recruit` | Recruit Corps | Reclutar Cuerpo |

---

## 7. Location & State Inspector

Docked bottom-right above Map Mode Bar (`x = 1584..1904` at `1080p`, `320 px` wide). Uses two adaptive heights so `>= 65%` map remains visible:
- **Compact (`320 × 280 px`):** active when any Left Tab Drawer is open. Shows Location Name + Terrain badge (`Hills -15%`), Owner Bloc emblem (`20 px`) + State Control `%`, Supply `%` bar, Fortification level (`0–3`), and 1-row quick build buttons (`+Fort`, `+Rail`).
- **Full (`320 × 420 px`):** active when Left Drawer is closed. Adds State Population, all 4 Building levels (`Civ / Mil / Infra / Fort`), stationed Corps summary, and Capital Auto-Capture status if contested.
- **States:** `Hidden` (no location selected; `Esc` deselects), `Own Territory` (build actions enabled), `Foreign Territory` (build actions replaced by 1-click `[ Open Diplomacy ]` button), `Impassable Sierra Madre` (minimal `320 × 120 px` card showing terrain & impassable notice).

---

## 8. Hover Combat Forecast Card (*Panzer Corps* Clarity)

Floating hover card (`296 px` wide, `panel_elevated`, `1 px` semantic border) triggered ONLY when a player Corps is selected and cursor hovers an adjacent hostile location. Powered by the exact pure `evaluate_combat_modifiers()` function (`FR-02`).

```
┌────────────────── 296 px ──────────────────┐
│ ▲ CLEAR ADVANTAGE              Ratio 1.84x │  ← semantic fill tint + glyph + ratio
├────────────────────────────────────────────┤
│ 1st Corps (Monterrey) → Saltillo (North)   │
│ Top Modifiers:                             │
│  ▲ Flanking (2 directions)          +15%   │  ← Telemetry_SM right-aligned
│  ▼ Terrain: Hills                   -15%   │
│  ▼ Enemy Entrenchment (6d)          -15%   │
├────────────────────────────────────────────┤
│ Est. Supply: 92% · Right-click to attack   │
└────────────────────────────────────────────┘
```

| Forecast Verdict | Threshold | Color + Non-Color Glyph | EN / ES |
| :--- | :--- | :--- | :--- |
| **Clear Advantage** | `ratio >= 1.25` | `positive #3DB87A` + `▲` | Clear Advantage / Ventaja Clara |
| **Contested** | `0.80 <= ratio < 1.25` | `warning #E5A93B` + `◆` | Contested / Disputado |
| **Disadvantage** | `ratio < 0.80` | `danger #EB6C63` + `▼` | Disadvantage / Desventaja |

- Anchors `16 px` offset from cursor, clamping inside viewport bounds. Zero hover delay (`0 ms` — instant tactical clarity). Shows strictly the **top 3 modifiers by absolute magnitude** (remaining modifiers accessible in locked tooltip in `v0.3`).

---

## 9. Map Mode Bar & 3D Globe ↔ 2D Zoom Gauge

Docked bottom-right (`x = 1728..1904`, `y = 1020..1064`, above the `30 px` ticker).

- **3 Map Mode Buttons (`56 × 40 px` each, `4 px` gap):**
  1. `[1]` **Political** (`map_modes_and_alerts_icons.png` r0c0)
  2. `[2]` **Terrain** (`r0c1`)
  3. `[3]` **Supply** (`r0c2`)
  - Active button gets `2 px` brass border (`#D99B38`) and warm ivory keycap. Clicking an active mode or hovering displays a compact horizontal legend bar (`260 × 28 px`) directly to the left of the cluster (e.g., Supply `0% → 25% → 50% → 75% → 100%` color ramp).
- **3D Globe ↔ 2D Zoom Gauge:** Slim vertical pill (`12 × 72 px`) docked right of the Map Mode Bar showing `zoom_progress` (`0.0` Globe icon at top → `1.0` Flat Map icon at bottom) with a `4 px` brass tick indicator. Clicking top/bottom icons smoothly tweens zoom (`240 ms`) to strategic globe or tactical flat map.

---

## 10. Lockable Nested Tooltip Contract (Progressive `v0.3` Spec)

`v0.1` ships clean single-layer standard tooltips (`panel_elevated`, `1 px` `#45546B`, `max-width 320 px`, `350 ms` hover dwell). To avoid refactoring UI copy when `v0.3` activates CK3/EU5 lockable nested tooltips (`ADR-011`), ALL UI markup conforms to this contract from Day 1:

1. **Upfront-First Rule:** Decision-critical numbers (cost, total modifier, verdict) ALWAYS render in the main UI or Layer 0 tooltip — never buried behind a nested link.
2. **Concept Markup:** Game terms in localization tables use `[concept:supply]Supply[/concept]` tags. In `v0.1` they render as plain `intel #4E9AD6` text; in `v0.3` they become hoverable nested anchors.
3. **Locking Mechanics (`v0.3`):**
   - **Middle-click** OR **hold `Alt`** OR **dwell-lock timer (`800 ms` circular brass ring on header, configurable)** locks the tooltip in place.
   - Locked tooltip border shifts from `#45546B` to `brass_primary #D99B38` with a `[Pin]` icon and `[×]` button.
   - Moving cursor into a locked tooltip never dismisses it; hovering a `[concept:...]` spawns Layer `N+1` anchored to the right (flips left on viewport edge) up to a hard **max depth of 4**.
   - `Esc` or clicking outside all locked tooltips dismisses the entire stack.

---

## 11. `F1` Jomini-Style Debug Console

Active from Phase 0 (`ADR-011`, `FR-08`). Non-blocking top-anchored drop-down overlay (`width 760 px`, `height 340 px`, anchored `x = 580, y = 44`), `track_recessed #0C1016` at `96%` opacity, `1 px` `brass_muted #6E5020` border. Exclusively `JetBrains Mono` (`Telemetry_SM 12 px`).

```
┌────────────────────────────── 760 × 340 (F1) ──────────────────────────────┐
│ KURO ENGINE DEBUG CONSOLE · v0.1 · BLAKE3 a4f9c210 · [100% EN]         [×] │
├────────────────────────────────────────────────────────────────────────────┤
│ > dump_checksum                                                            │
│   tick=13140 date=1936-04-12 blake3=a4f9c2108e7d4b21... (1==2==4==8 OK)    │
│ > ping                                                                     │
│   sim_worker pong: 0.14 ms/day (p99 0.18 ms) · snapshot_v=4821             │
├────────────────────────────────────────────────────────────────────────────┤
│ > _                                          [Tab: autocomplete · ↑↓ hist] │
└────────────────────────────────────────────────────────────────────────────┘
```

- **Built-in commands (`ADR-011` / `FR-08`):** `help`, `observe`, `reload_data`, `dump_checksum`, `speed <1-5>`, `pause`, `ping`, `give_resources <money> <mat> <manpower>`, `fire_event <event_id>`, `pick <loc_id>`, `toggle_debug_ids`.
- **Behavior:** Prefix autocomplete via `Tab`; `Up/Down` 64-entry ring history; `Ctrl+L` clears output; `F1` or `Esc` closes and restores map keyboard focus. Always English (engineering tool, `ADR-014`).
