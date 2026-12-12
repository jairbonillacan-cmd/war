# News & Events System — Total Horizon

- **Status:** v1.0 (Lean MVP `v0.1`)
- **Scope:** Player-facing presentation of news and events. Event logic (triggers, bytecode, `ScheduleEvent`, pacing) is owned by `kuro-core` per [ADR-006](../adr/) and [PRD `FR-06`](../PRD.md). Effect values shown here are illustrative presentation samples; the authoritative numbers live in `data/events/*.ron`.
- **Localization:** all strings below are candidate entries for `data/localization/en/` and `data/localization/es/`. Keys are ASCII English.
- **Related:** [UI_DESIGN_SYSTEM.md](UI_DESIGN_SYSTEM.md), [SCREEN_BLUEPRINTS.md](SCREEN_BLUEPRINTS.md), [BRAND_BIBLE.md §5](BRAND_BIBLE.md#5-era-adaptive-identity-matrix)

---

## 1. Three-Tier Model

| Tier | Surface | Blocks sim? | Frequency budget | Player action |
| :-: | :--- | :--- | :--- | :--- |
| 1 | **Breaking News Dispatch** (*The Horizon Dispatch* / *El Horizonte*) | Auto-pauses; resumes on close if it was running | ≤ 1 per 12 in-game months, plus era transitions | Read, close (`Esc` / `Enter`) |
| 2 | **Presidential Decision Event** | Auto-pauses until a choice is made | ~1 per 3–5 in-game months (Pacing Director) | Choose one option (`1`/`2`, or click) |
| 3 | **Live Ticker + Tactical Alert Pills** | Never | Rate-limited per priority (§4.3) | Glance; click to pan; dismiss |

**Escalation rule:** a fact appears in exactly one tier. A Tier 2 event that resolves a chain can promote a Tier 1 headline only once per chain; Tier 3 never duplicates an open Tier 1/2 modal.

**Queueing:** at most one modal (Tier 1 or Tier 2) is visible. Additional modals queue FIFO; Tier 2 outranks Tier 1 in the queue. Queue length is shown as a Micro badge on the modal header (`+2`).

---

## 2. Tier 1 — Breaking News Dispatch

### 2.1 Anatomy (all eras)

```
┌──────────────────────────────── 880 px (1080p) ─────────────────────────────────┐
│ [MASTHEAD]  THE HORIZON DISPATCH / EL HORIZONTE          [edition line · date]  │  72
├──────────────────────────────────────────────────────────────────────────────────┤
│ [KICKER · Micro]  NATIONAL · MEXICO                                              │  20
│ [HEADLINE · H1 display, max 2 lines]                                             │  ≤ 84
│ [DECK · H3 italic, max 2 lines]                                                  │  ≤ 52
├───────────────────────────────────────────┬──────────────────────────────────────┤
│ [ILLUSTRATION PLATE 16:9 · 520 × 292]     │ [BODY · 2 columns era I-II,          │
│                                           │  1 column era III-IV, ≤ 90 words]    │  292
│ [caption · Caption italic]                │ [SEAL / STAMP · 72 px]               │
├───────────────────────────────────────────┴──────────────────────────────────────┤
│ [effects strip: chips only if the news carries a mechanical effect]   [ CLOSE ]  │  48
└──────────────────────────────────────────────────────────────────────────────────┘
```

- Width 880 px at 1080p (1173 px at 1440p via canvas scale). Height ≤ 620 px. Centered; map dims to 55% behind a `#0D1117` 45% scrim.
- Close: `Esc`, `Enter`, `Space`, or the button. Opening animation `news_dispatch_enter` (240 ms). Audio per era (§2.2).
- Plates: [`news_era1_1915_earthquake.png`](../../design/brand-kit/news/news_era1_1915_earthquake.png), [`news_era2_1968_prototype_weapon.png`](../../design/brand-kit/news/news_era2_1968_prototype_weapon.png), [`news_era3_2030_governors_pact.png`](../../design/brand-kit/news/news_era3_2030_governors_pact.png), [`news_era4_2095_frontier_horizon.png`](../../design/brand-kit/news/news_era4_2095_frontier_horizon.png).

### 2.2 Era Layout Diffs

| Element | Era I · 1900–1949 | Era II · 1950–1999 | Era III · 2000–2049 | Era IV · 2050–2100+ |
| :--- | :--- | :--- | :--- | :--- |
| Surface | `#EAE2D0` paper, grain texture | `#DFDBD0` cable stock, halftone | `#151A22` obsidian, `panel_frame` | `#0F151E` obsidian, 1 px hairline grid |
| Ink | `#1B1917` | `#181C20` | `#E6EDF5` | `#EEF4FA` |
| Masthead | Newsreader 700, opsz 72, blackletter-weight serif, double rule | JetBrains Mono 600 tracked `+0.12 em`, single rule, `WIRE` tag | Inter 700 uppercase + brass 2 px rule | Newsreader 500 italic + platinum hairline |
| Headline | Newsreader 700, 34 px, justified, all-caps permitted | Newsreader 600, 30 px, sentence case | Inter 700, 30 px | Inter 600, 30 px, +0.01 em |
| Columns | 2, justified, hairline gutter `#5C5243` | 2, ragged-right | 1 | 1 |
| Plate treatment | Sepia, 2 px ink border, deckled corners | Desaturated, film grain, red crop marks | Full color, 1 px `#384557` border | Full color, brass corner ticks |
| Seal / stamp | Crimson wax seal (`#7E3B2B`) with medallion | Rotated −6° rubber stamp `#B83B33`: `CLASIFICADO` / `CLASSIFIED` | Live-wire tag: brass chevron + `EN VIVO` / `LIVE` | Platinum medallion hairline, `RELÉ ORBITAL` / `ORBITAL RELAY` |
| Close button | Ink outline on paper | Ink outline on paper | Brass CTA | Platinum outline |
| Audio | `news_era1_dispatch` | `news_era2_cable` | `news_era3_wire` | `news_era4_orbital` |

On paper surfaces (Era I–II) the button uses `archival_ink` text on `archival_paper_elevated` with a 1 px `archival_rule` border; hover inverts to ink fill.

### 2.3 Sample Dispatches (bilingual)

**1915 — Era I (plate: earthquake)**

| Field | EN | ES |
| :--- | :--- | :--- |
| Masthead | THE HORIZON DISPATCH | EL HORIZONTE |
| Edition | Morning Edition · 14 January 1915 · 5 centavos | Edición matutina · 14 de enero de 1915 · 5 centavos |
| Kicker | NATIONAL · OAXACA | NACIONAL · OAXACA |
| Headline | Earthquake Levels Oaxaca; Relief Trains Dispatched | Terremoto arrasa Oaxaca; parten trenes de auxilio |
| Deck | Rail lines south of Puebla cut as the Gulf & South bloc counts its losses | Las vías al sur de Puebla quedan cortadas mientras el bloque del Golfo y Sur cuenta sus pérdidas |
| Body (excerpt) | A tremor before dawn brought down the cathedral tower and two factories. Engineers estimate six months to restore the line. | Un sismo antes del alba derribó la torre de la catedral y dos fábricas. Los ingenieros estiman seis meses para restablecer la línea. |
| Seal | WAX SEAL | SELLO DE LACRE |

**1968 — Era II (plate: prototype weapon)**

| Field | EN | ES |
| :--- | :--- | :--- |
| Masthead | THE HORIZON DISPATCH · WIRE | EL HORIZONTE · CABLE |
| Edition | Wire Service · 2 October 1968 · 06:40 UTC | Servicio de cable · 2 de octubre de 1968 · 06:40 UTC |
| Kicker | DEFENSE · MONTERREY | DEFENSA · MONTERREY |
| Headline | Monterrey Foundries Unveil the Jaguar Mk.I | Las fundiciones de Monterrey presentan el Jaguar Mk.I |
| Deck | National prototype passes field trials; Northeast moves to series production | El prototipo nacional supera las pruebas de campo; el Noreste pasa a producción en serie |
| Body (excerpt) | Observers from three blocs watched the armored prototype cross the Santa Catarina riverbed under live fire. | Observadores de tres bloques vieron al prototipo blindado cruzar el lecho del río Santa Catarina bajo fuego real. |
| Stamp | CLASSIFIED | CLASIFICADO |

**2030 — Era III (plate: governors' pact)**

| Field | EN | ES |
| :--- | :--- | :--- |
| Masthead | THE HORIZON DISPATCH | EL HORIZONTE |
| Edition | Live Wire · 18 March 2030 | Señal en vivo · 18 de marzo de 2030 |
| Kicker | POLITICS · QUERETARO | POLÍTICA · QUERÉTARO |
| Headline | Governors Sign the Querétaro Pact | Los gobernadores firman el Pacto de Querétaro |
| Deck | Five blocs agree to a common tax floor and a six-month border truce | Cinco bloques acuerdan un piso fiscal común y una tregua fronteriza de seis meses |
| Body (excerpt) | The pact binds signatories to arbitration before any declaration of war. Monterrey and Hermosillo did not sign. | El pacto obliga a los firmantes a un arbitraje antes de cualquier declaración de guerra. Monterrey y Hermosillo no firmaron. |
| Tag | LIVE | EN VIVO |

**2095 — Era IV (plate: frontier horizon)**

| Field | EN | ES |
| :--- | :--- | :--- |
| Masthead | THE HORIZON DISPATCH · ORBITAL RELAY | EL HORIZONTE · RELÉ ORBITAL |
| Edition | Relay 4471 · 1 July 2095 | Relé 4471 · 1 de julio de 2095 |
| Kicker | FRONTIER · SONORA | FRONTERA · SONORA |
| Headline | Sonoran Tether Reaches the Stratosphere | El anclaje de Sonora alcanza la estratosfera |
| Deck | Frontier research crosses its third repeatable tier; launch costs fall by a third | La investigación de frontera supera su tercer nivel repetible; el costo de lanzamiento cae un tercio |
| Body (excerpt) | The tether's upper station now relays telemetry for every bloc that funds the Horizon program. | La estación superior del anclaje ya transmite telemetría para cada bloque que financia el programa Horizonte. |
| Seal | ORBITAL RELAY | RELÉ ORBITAL |

### 2.4 Tier 1 Budgets

| Field | EN max chars | ES max chars | Lines |
| :--- | :-: | :-: | :-: |
| Kicker | 24 | 28 | 1 |
| Headline | 56 | 68 | 2 |
| Deck | 96 | 116 | 2 |
| Body | 90 words | 108 words | — |
| Caption | 72 | 86 | 1 |

Headlines that exceed two lines at H1 fall back once to 28 px; if still over, the string fails localization QA.

---

## 3. Tier 2 — Presidential Decision Event

### 3.1 Anatomy

```
┌────────────────────────────── 640 px (modal_frame_ornate) ──────────────────────────────┐
│ [title band] [category icon 24]  CATEGORY · Micro        [CHAIN 1/2 badge]   [+queue]   │ 50
├──────────────────────────────────────────────────────────────────────────────────────────┤
│ [HEADER PLATE 16:9 crop · 584 × 200]                                                     │ 200
│ [TITLE · H2 Newsreader, max 2 lines]                                                     │ ≤ 60
│ [LOCATION · Caption: State · Bloc emblem 20]   [DATE · Telemetry_SM]                    │ 18
│ [NARRATIVE · Body, ≤ 70 words EN / 84 ES]                                                │ ≤ 132
│ [IMMEDIATE EFFECT strip · chips, optional]                                               │ 28
├──────────────────────────────────────────────────────────────────────────────────────────┤
│ ┌ OPTION 1 ─────────────────────────────────────────────────────────────── [1] ┐        │
│ │ Label · H4 (max 2 lines)                                                       │        │ 64
│ │ [+chip] [+chip] [−chip]                                                        │        │
│ └────────────────────────────────────────────────────────────────────────────────┘        │
│ ┌ OPTION 2 ─────────────────────────────────────────────────────────────── [2] ┐        │ 64
│ └────────────────────────────────────────────────────────────────────────────────┘        │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

- Width 640 px at 1080p; height grows with content to a 720 px cap (narrative scrolls past that).
- **Option buttons** are full-width rows, not side-by-side pills, so Spanish labels never compete for horizontal space.
- Hover on an option highlights the exact map states affected (Highlight row of the LUT).
- No default focus on option 1 for the first 400 ms after open (prevents accidental `Enter`/`Space` while the player was issuing orders).
- Hovering a chip opens a standard tooltip with the derivation (`+8% Tax Income = base 0% + reform 8%, 12 months`).

### 3.2 Budgets

| Field | EN max | ES max | Rule |
| :--- | :-: | :-: | :--- |
| Title | 30 | 36 | H2, wraps to 2 lines max |
| Option label | 26 | 32 | H4, wraps to 2 lines max |
| Chip text | 22 | 26 | `Telemetry_SM` number + `Caption` label |
| Chips per option | 3 | 3 | Overflow folds into a `+N` chip with tooltip |
| Narrative | 70 words | 84 words | — |

### 3.3 Effect Chips

| Chip | Fill | Text | Border | Glyph (non-color signal) |
| :--- | :--- | :--- | :--- | :--- |
| Positive | `#152E24` | `#3DB87A` | `#3DB87A` @ 60% | `▲` leading |
| Negative | `#331719` | `#EB6C63` | `#EB6C63` @ 60% | `▼` leading |
| Neutral / scheduled | `#142638` | `#4E9AD6` | `#4E9AD6` @ 60% | `◆` leading (chain step, timed effect) |
| Cost (resource spend) | `#331719` | `#EB6C63` | same | `▼` + resource icon 16 px |

Positive/negative is judged from the player's perspective (a Money cost is negative even when it buys something). Duration is appended in muted text: `▲ +8% Tax Income · 12 mo`.

### 3.4 Chain Progress Badge

Pill in the title band: `CADENA 1/2` / `CHAIN 1/2`. Two 8 px pips: filled brass for completed/current, hollow `#45546B` for pending. Step 1 options that continue the chain carry a neutral chip `◆ Continues in ~120 d` / `◆ Continúa en ~120 d`. Step 2 shows the step 1 choice as a Caption line: `You chose: Fund the prototype` / `Elegiste: Financiar el prototipo`.

### 3.5 Event Catalog (18 events, bilingual)

Event IDs are the localization and `.ron` keys. Character counts (EN/ES) are measured on the exact strings and checked against §3.2 budgets.

#### Political

| ID | Title EN / ES | Opt | Label EN / ES | Effect chips (illustrative) |
| :--- | :--- | :-: | :--- | :--- |
| `political_regional_fiscal_reform` | Regional Fiscal Reform (22) / Reforma Fiscal Regional (23) | 1 | Centralize tax collection (25) / Centralizar la recaudación (26) | ▲ +8% Tax Income · 12 mo · ▼ −5% Stability |
| | | 2 | Respect state autonomy (22) / Respetar la autonomía estatal (29) | ▲ +5% Stability · ▲ +25 Political Power |
| `political_governors_pact` | Governors' Pact (15) / Pacto de Gobernadores (21) | 1 | Sign the pact (13) / Firmar el pacto (15) | ▲ +10% Control Growth · 6 mo · ▼ −50 Political Power |
| | | 2 | Rule by decree (14) / Gobernar por decreto (20) | ▲ +40 Political Power · ▼ −8% Stability |
| `political_cabinet_crisis` | Cabinet Crisis (14) / Crisis de Gabinete (18) | 1 | Reshuffle the cabinet (21) / Reestructurar el gabinete (25) | ▼ −30 Political Power · ▲ +5% Stability |
| | | 2 | Back the ministers (18) / Respaldar a los ministros (25) | ▼ −6% Stability · ▲ +20 Political Power |

#### Military & Weapons

| ID | Title EN / ES | Opt | Label EN / ES | Effect chips (illustrative) |
| :--- | :--- | :-: | :--- | :--- |
| `military_prototype_weapon_1` · **CHAIN 1/2** | National Prototype Weapon (25) / Arma Prototipo Nacional (23) | 1 | Fund the prototype (18) / Financiar el prototipo (22) | ▼ −300 Money · ◆ Continues in ~120 d |
| | | 2 | Shelve the project (18) / Archivar el proyecto (20) | ▲ +100 Money · Chain ends |
| `military_prototype_weapon_2` · **CHAIN 2/2** | Prototype Field Trials (22) / Pruebas de Campo del Prototipo (30) | 1 | Adopt for production (20) / Adoptar para producción (23) | ▲ +2 Design Points · ▲ +10% Line Efficiency |
| | | 2 | Sell the design abroad (22) / Vender el diseño al exterior (28) | ▲ +400 Money |
| `military_academy` | Military Academy (16) / Academia Militar (16) | 1 | Found the academy (17) / Fundar la academia (18) | ▼ −200 Money · ▲ +5% Corps Organization |
| | | 2 | Defer the funding (17) / Aplazar el financiamiento (25) | ▼ −2% Stability |
| `military_command_loyalty` | Command Loyalty (15) / Lealtad del Mando (17) | 1 | Purge disloyal officers (23) / Purgar oficiales desleales (26) | ▲ +8% Stability · ▼ −10% Corps Organization · 90 d |
| | | 2 | Grant officer privileges (24) / Otorgar privilegios (19) | ▼ −150 Money · ▲ +20 Political Power |

#### Economic

| ID | Title EN / ES | Opt | Label EN / ES | Effect chips (illustrative) |
| :--- | :--- | :-: | :--- | :--- |
| `economic_steel_boom` | Industrial Steel Boom (21) / Auge Siderúrgico Industrial (27) | 1 | Expand the foundries (20) / Ampliar las fundiciones (23) | ▼ −100 Money · ▲ +20% Industrial Material · 180 d |
| | | 2 | Tax the windfall (16) / Gravar las ganancias (20) | ▲ +250 Money · ▼ −10 Political Power |
| `economic_energy_discovery` | Energy Discovery (16) / Descubrimiento Energético (25) | 1 | Nationalize the field (21) / Nacionalizar el yacimiento (26) | ▲ +15% Industrial Material · ▼ +10% Market Prices |
| | | 2 | License to foreign firms (24) / Licenciar a firmas extranjeras (30) | ▲ +400 Money · ▼ −5% Control (state) |
| `economic_rail_strike` | Rail Strike (11) / Huelga Ferroviaria (18) | 1 | Meet the demands (16) / Aceptar las demandas (20) | ▼ −200 Money · ▲ +4% Stability |
| | | 2 | Deploy the army (15) / Desplegar al ejército (21) | ▼ −8% Stability · ▼ −10% Corps Organization · 30 d |

Rail Strike immediate effect (shown in the effect strip before options): `▼ −25% Rail Supply` until resolved.

#### Natural Disasters

| ID | Title EN / ES | Opt | Label EN / ES | Effect chips (illustrative) |
| :--- | :--- | :-: | :--- | :--- |
| `disaster_major_earthquake_1` · **CHAIN 1/2** | Major Earthquake (16) / Gran Terremoto (14) | 1 | Fund reconstruction (19) / Financiar la reconstrucción (27) | ▼ −350 Money · ◆ Continues in ~180 d |
| | | 2 | Prioritize the front (20) / Priorizar el frente (19) | ▼ −8% Stability · ▼ −10% Control (state) · Chain ends |
| `disaster_major_earthquake_2` · **CHAIN 2/2** | Reconstruction Complete (23) / Reconstrucción Concluida (24) | 1 | Rebuild to code (15) / Reconstruir con norma (21) | ▲ +1 Civilian Factory · ▲ +6% Stability |
| | | 2 | Honor the victims (17) / Honrar a las víctimas (21) | ▲ +10% Stability · ▲ +30 Political Power |
| `disaster_coastal_hurricane` | Coastal Hurricane (17) / Huracán Costero (15) | 1 | Evacuate the coast (18) / Evacuar la costa (16) | ▼ −150 Money · ▼ −5% Manpower Growth · 60 d |
| | | 2 | Keep the ports open (19) / Mantener los puertos abiertos (29) | ▼ −1 Infrastructure (state) · ▼ −4% Stability |
| `disaster_regional_drought` | Regional Drought (16) / Sequía Regional (15) | 1 | Import grain (12) / Importar grano (14) | ▼ −250 Money |
| | | 2 | Ration supplies (15) / Racionar suministros (20) | ▼ −6% Stability · ▼ −10% Manpower Growth · 180 d |

Major Earthquake immediate effect: `▼ −1 Civilian Factory (state)` · `▼ −10% Stability`.

#### Infrastructure

| ID | Title EN / ES | Opt | Label EN / ES | Effect chips (illustrative) |
| :--- | :--- | :-: | :--- | :--- |
| `infrastructure_rail_corridor_1` · **CHAIN 1/2** | Strategic Rail Corridor (23) / Corredor Ferroviario Estratégico (32) | 1 | Survey the route (16) / Trazar la ruta (14) | ▼ −200 Money · ◆ Continues in ~150 d |
| | | 2 | Cancel the survey (17) / Cancelar el estudio (19) | ▲ +50 Money · Chain ends |
| `infrastructure_rail_corridor_2` · **CHAIN 2/2** | Corridor Construction (21) / Construcción del Corredor (25) | 1 | Lay double track (16) / Tender doble vía (16) | ▼ −400 Money · ▲ +2 Infrastructure (2 states) · ▲ +10% Supply Range |
| | | 2 | Lay single track (16) / Tender vía sencilla (19) | ▼ −200 Money · ▲ +1 Infrastructure (2 states) |
| `infrastructure_highway_modernization` | Highway Modernization (21) / Modernización de Carreteras (27) | 1 | Approve the program (19) / Aprobar el programa (19) | ▼ −250 Money · ▲ +10% Corps Speed (own territory) |
| | | 2 | Postpone the works (18) / Posponer las obras (18) | ▼ −3% Stability |
| `infrastructure_factory_expansion` | Factory Expansion (17) / Expansión Industrial (20) | 1 | Build civilian plants (21) / Construir plantas civiles (25) | ▼ −200 Money · ▲ +1 Civilian Factory |
| | | 2 | Build military plants (21) / Construir plantas militares (27) | ▲ +1 Military Factory · ▼ −4% Stability |

#### External Diplomacy

| ID | Title EN / ES | Opt | Label EN / ES | Effect chips (illustrative) |
| :--- | :--- | :-: | :--- | :--- |
| `diplomacy_foreign_arms_offer` | Foreign Arms Offer (18) / Oferta de Armas Extranjera (26) | 1 | Buy the batch (13) / Comprar el lote (15) | ▼ −300 Money · ▲ +2 Armor Batches |
| | | 2 | Decline the offer (17) / Rechazar la oferta (18) | ▲ +10 Political Power |
| `diplomacy_foreign_trade_investment` | Foreign Trade Investment (24) / Inversión Comercial Extranjera (30) | 1 | Open the market (15) / Abrir el mercado (16) | ▲ +300 Money · ▼ −4% Stability |
| | | 2 | Protect local industry (22) / Proteger la industria local (27) | ▲ +5% Stability |
| `diplomacy_border_tariff_pressure` | Border Tariff Pressure (22) / Presión Arancelaria Fronteriza (30) | 1 | Accept the tariffs (18) / Aceptar los aranceles (21) | ▼ +15% Market Prices · 365 d |
| | | 2 | Retaliate with tariffs (22) / Responder con aranceles (23) | ▼ −6% Tax Income · ▲ +20 Political Power |

**Coverage:** 6 categories × 3 events = 18 events; 3 two-step chains (`military_prototype_weapon`, `disaster_major_earthquake`, `infrastructure_rail_corridor`) = 21 modal definitions. Chain steps 2/2 count as part of their parent event.

**Header plates (v0.1):** one plate per category, reused across its three events, cropped 584 × 200 from the 16:9 era plate of the current era. Dedicated per-event plates are a `v0.2` content task.

---

## 4. Tier 3 — Live Ticker & Tactical Alert Pills

### 4.1 Ticker

- 30 px strip along the bottom edge of the map region (starts after the drawer when open). `panel_base` at 88% alpha, 1 px `hairline_panel` top border.
- Content: `[date Telemetry_SM] [icon 16] [message Caption]`, separated by a brass `·`. Scrolls right-to-left at 60 px/s at speed 1–3; at speed 4–5 items swap discretely every 2.5 s instead of scrolling (readability at high speed).
- Hover pauses the scroll. Click on an item pans the camera to its location (if any) over 240 ms and pulses the location highlight twice.
- Holds the last 50 items; `L` opens the log (Location Inspector area becomes a scrollable log list).

### 4.2 Alert Pills

Pills stack vertically at the top-right of the map region, below the Top Bar, max 3 visible (+N overflow pill). Width 280 px, height 36 px.

```
┌──────────────────────────────────────────────┐
│ ▌[icon 24]  Capital Capture · Monterrey  7 d ◔│   ← left 3 px priority bar, right countdown ring
└──────────────────────────────────────────────┘
```

| Priority | Examples | Visual | Persistence | Sim behavior |
| :-: | :--- | :--- | :--- | :--- |
| **P0** Critical | War declared on player; player capital lost; Corps encircled; capitulation threshold ≥ 75% | Danger bar `#EB6C63`, `bg_tint` danger, icon from alerts sheet | Until clicked or dismissed | Optional auto-pause (Settings → Gameplay, default ON for war declared) |
| **P1** High | Enemy capital capture countdown on player state; player capture countdown; battle lost; supply < 25% | Warning bar `#E5A93B` | Until resolved or 30 in-game days | None |
| **P2** Normal | Construction complete; research complete; law enacted; peace signed | Positive `#3DB87A` or intel `#4E9AD6` bar | 10 in-game days, then ticker only | None |
| **P3** Low | Market price change; AI diplomacy between other blocs | No pill; ticker only | — | None |

Interaction: left-click pans to the location; right-click dismisses; `Shift`+right-click dismisses all of that type. Hover shows a tooltip with full details.

### 4.3 Anti-Spam Pacing Rules

1. **Tier 2 Pacing Director:** target one Tier 2 event every 90–150 in-game days (3–5 months). Minimum gap 60 days between any two Tier 2 modals, including chain steps. If a chain step 2 comes due during the gap, it waits for the gap to end. Uses the deterministic sim RNG; UI never rolls dice.
2. **Tier 1:** at most 1 per 365 days, except era transitions and capitulations, which always fire.
3. **Pills:** merge same-type alerts within 5 days into one pill with a count (`Corps encircled ×3`). A dismissed pill type cannot re-fire for the same location for 15 days.
4. **Ticker:** max 1 P3 item per category per 10 in-game days; at speed 5, P3 items older than 3 days drop instead of queuing.
5. **Never stack modals and P0 pills from the same cause:** a war declaration that opens a Tier 1 dispatch does not also raise a P0 pill; the pill appears after the dispatch closes if the war is still active.

### 4.4 State Capital Auto-Capture Pill (EU5 rule, `FR-01`)

Rule: occupying a State capital with no enemy `Fortification >= 1` left in that State captures its uncontested locations after 10 days.

| State | Pill | Countdown | Color |
| :--- | :--- | :--- | :--- |
| Player capturing | `Capital Capture · Chihuahua · 10 d` / `Captura de capital · Chihuahua · 10 d` | Ring fills clockwise, 10 → 0 | Positive bar |
| Player losing | `Capital Falling · Monterrey · 6 d` / `Capital en riesgo · Monterrey · 6 d` | Ring drains | P1 warning bar; at ≤ 3 d becomes P0 danger |
| Blocked | `Capture Blocked · Fort Lv 1 remains` / `Captura bloqueada · Queda fuerte Nv 1` | Ring hidden | Muted text, 5 d lifetime |
| Complete | `State Captured · Chihuahua (+4 locations)` / `Estado capturado · Chihuahua (+4 ubicaciones)` | — | P2 positive; `capital_autocapture` audio |

The map shows the same countdown as a 24 px ring over the capital star in Political mode.

### 4.5 Encirclement Pill

| State | Pill EN / ES | Priority |
| :--- | :--- | :-: |
| Encircled (player) | `Encircled · 3 Corps · Supply 0%` / `Cercados · 3 cuerpos · Suministro 0%` | P0 |
| Encircling (enemy) | `Pocket Closed · 2 enemy Corps` / `Bolsa cerrada · 2 cuerpos enemigos` | P1 |
| Surrender | `Pocket Surrendered · +35% equipment captured` / `Bolsa rendida · +35% de equipo capturado` | P2 |

Click pans to the pocket centroid and switches to Supply mode (`3`) for the duration of the pan; pressing any map-mode key cancels the auto-switch.

### 4.6 Tier 3 String Budgets

| Field | EN max | ES max |
| :--- | :-: | :-: |
| Pill text (excluding countdown) | 32 | 38 |
| Ticker item | 72 | 86 |
