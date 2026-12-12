# 01 — Mexico Flagship Historical & Geopolitical Dossier (`1900–2100+`)

- **Shard:** `mexico` (Flagship MVP Playable Region — `v0.1` On-Map Core → `v1.0` Continental Pillar)
- **Owner:** `mexico-lead`
- **Canonical Nodes:** `country:MEX` (`world_key: country_mexico`, `promotion_tier: MvpOnMap`) + `8` Regional Blocs (`bloc:bloc_*`) + `32` Federal Entities (`state:state_*`) = `41` Graph Nodes
- **Data Artifacts:**
  - [`data/lore/graph/nodes_countries_mexico_blocs.ron`](../../data/lore/graph/nodes_countries_mexico_blocs.ron)
  - [`data/lore/graph/edges_mexico.ron`](../../data/lore/graph/edges_mexico.ron)
  - [`data/lore/situations/mexico_situations.ron`](../../data/lore/situations/mexico_situations.ron)
  - [`data/lore/events/mexico_flagship.ron`](../../data/lore/events/mexico_flagship.ron)
  - [`data/lore/decisions/mexico_decisions.ron`](../../data/lore/decisions/mexico_decisions.ron)
  - [`data/lore/news/mexico_news.ron`](../../data/lore/news/mexico_news.ron)
  - [`data/lore/localization/en/mexico.ron`](../../data/lore/localization/en/mexico.ron) & [`data/lore/localization/es/mexico.ron`](../../data/lore/localization/es/mexico.ron)

---

## 1. Strategic Geography & Structural Paradox

Mexico sits on one of the most consequential geopolitical hinges on Earth: a 3,145-kilometer land border with the world's largest economy (`country:USA`), maritime frontages on both the Pacific Ocean and the Gulf of Mexico/Caribbean Sea, the 300-kilometer land bridge of the **Isthmus of Tehuantepec** (`chokepoint:tehuantepec_isthmus`), and the southern migration and hydrological frontier with Central America (`country:GTM`, `country:BLZ`).

Three enduring structural tensions govern Mexican grand strategy across all six Total Horizon eras (`1900 → 2100+`):

1. **Continental Proximity vs. Sovereign Autonomy:** Over three quarters of Mexican merchandise exports flow north across overland corridors led by Laredo–Nuevo Laredo (`chokepoint:laredo_border_corridor`), and full-year 2023 U.S. Census data confirmed Mexico overtook China as the #1 U.S. goods trading partner (~USD 798.8 billion). Yet the memory of U.S. interventions (`1914` Veracruz occupation, `1916–1917` Punitive Expedition), resource nationalism (`1917` Article 27, `1938` oil expropriation, `1960` electricity nationalization, `2022` lithium reserve), and tariff coercion (`2025` 25% tariff brinkmanship) keeps sovereign hedging central to Mexican statecraft.
2. **North–South Economic Divergence & Federal Cohesion:** Mexico's rugged topography — bifurcated by the **Sierra Madre Occidental**, **Sierra Madre Oriental**, **Trans-Mexican Volcanic Belt**, and **Sierra Madre del Sur** — creates sharply distinct regional economies. The export-integrated northern and Bajío industrial belts contrast with energy-rich yet historically underinvested southern highlands (`Oaxaca`, `Guerrero`, `Chiapas`). This exact physical and fiscal geography underpins Total Horizon's playable **8-Regional-Bloc MVP scenario** (`data/scenarios/mexico_blocks.ron`).
3. **Physical Ceilings (Water, Energy & Security):** Industrial growth in Monterrey, the Bajío, and the Valley of Mexico runs directly into overdrawn aquifers (`2022` Monterrey reservoirs below 5%; `2024-06-21` Cutzamala record low at 26.01%), cross-border natural gas exposure (`2021-02-15` Texas Winter Storm Uri blacking out up to 4.7 million northern Mexican users), and entrenched territorial competition among non-state armed organizations since `2006`.

---

## 2. Historical Arc by Canonical Era (`1900–2025` Verified Historical; `2026+` Projected)

### 2.1 `industrial_empires` (`1900–1918`) — *VerifiedHistorical*
- **Porfirian Industrialization & Rupture:** The founding of **Compañía Fundidora de Fierro y Acero de Monterrey** (`1900-05-05`; first blast furnace lit `1903-02-07`) created Latin America's first integrated steel mill, while President Porfirio Díaz inaugurated the **Tehuantepec National Railway** (`1907-01-23`) linking Coatzacoalcos and Salina Cruz seven years before the Panama Canal opened (`1914`). Labor repression at **Cananea** (`1906-06-01`, Sonora) and **Río Blanco** (`1907-01-07`, Veracruz) exposed the brittleness of export-led authoritarian modernization.
- **Mexican Revolution & the 1917 Charter:** Francisco I. Madero's **Plan de San Luis** triggered national insurrection (`1910-11-20`), toppling Díaz via the **Treaty of Ciudad Juárez** (`1911-05-21`). Emiliano Zapata's **Plan de Ayala** (signed `1911-11-25`, proclaimed `1911-11-28`) split agrarian demands from moderate constitutionalism, and General Victoriano Huerta's **Decena Trágica** coup (`1913-02-09` to `1913-02-19`) ignited multi-front civil war. The U.S. **Occupation of Veracruz** (`1914-04-21`) and Pancho Villa's decisive **Battle of Zacatecas** (`1914-06-23`) broke Huerta, followed by factional war between Constitutionalists and Conventionists. Venustiano Carranza rejected Imperial Germany's **Zimmermann Telegram** (`1917-01-16`) and promulgated the **Constitution of Querétaro** (`1917-02-05`), pioneering **Article 27** (national subsoil/land ownership) and **Article 123** (social labor rights).

### 2.2 `total_war` (`1919–1945`) — *VerifiedHistorical*
- **Sonoran Dynasty, Cristero War & Party Institutionalization:** The **Plan de Agua Prieta** (`1920-04-23`) brought the Sonoran generals (Obregón, De la Huerta, Calles) to power to centralize post-revolutionary rule. Strict enforcement of anticlerical Article 130 under the **Calles Law** (`1926-07-31`) suspended public Catholic worship and ignited the three-year **Cristero War** across Jalisco, Michoacán, Colima, and Guanajuato. After President-elect Álvaro Obregón's assassination, Plutarco Elías Calles founded the **National Revolutionary Party (PNR)** (`1929-03-04`) to replace military coups with party succession. U.S. Ambassador Dwight Morrow helped mediate the **Arreglos** (`1929-06-21`) restoring worship and granting Cristero amnesty while retaining secular law.
- **Cardenismo, Oil Sovereignty & World War II:** President Lázaro Cárdenas executed sweeping ejido agrarian reform (including La Laguna in `1936` and Yucatán's henequén estates on `1937-08-08`) and signed the **Oil Expropriation Decree** (`1938-03-18`), establishing **Petróleos Mexicanos (Pemex)** (`1938-06-07`) amid British diplomatic rupture and international tanker boycotts. After German U-564 torpedoed the Mexican tanker *Potrero del Llano* (`1942-05-13`), Congress declared war on the Axis (`1942-05-22`). Wartime alignment produced the **Bracero Labor Agreement** (`1942-08-04`), the **U.S.–Mexico Water Treaty** (`1944-02-03`), and **Escuadrón Aéreo 201** combat operations in Luzon (`1945`).

### 2.3 `cold_war` (`1946–1991`) — *VerifiedHistorical*
- **The Mexican Miracle (*Desarrollo Estabilizador*):** Reorganized as the **PRI** (`1946-01-18`), the civilian single-party state delivered three decades of rapid import-substituting industrialization and stable exchange rates. President Adolfo López Mateos nationalized the **electricity industry** under CFE (`1960-09-27`), President Gustavo Díaz Ordaz launched the **Border Industrialization Program** (`1965`) — birthing the *maquiladora* model after the U.S. ended the Bracero Program in `1964` — and automotive and electronics plants took root in Puebla (`1967-10-23`, Volkswagen) and Guadalajara (`1968–1975`).
- **Independent Diplomacy vs. Domestic Fracture:** Mexico refused to break ties with Cuba (`1964`) and led the **Treaty of Tlatelolco** (`1967-02-14`), creating the world's first populated nuclear-weapon-free zone (Alfonso García Robles, 1982 Nobel Peace Prize). Domestically, the **Tlatelolco student massacre** (`1968-10-02`) shattered single-party legitimacy.
- **Oil Boom, Debt Collapse & Civic Awakening:** **Cantarell** offshore production (`1979-06`) fueled massive sovereign borrowing until falling crude prices and U.S. interest-rate hikes forced Finance Minister Jesús Silva-Herzog's **August 20, 1982 debt moratorium** and President José López Portillo's **September 1, 1982 bank nationalization**. The catastrophic **September 19, 1985 Mexico City earthquake** catalyzed independent civil society, and Mexico pivoted decisively to trade opening by entering **GATT** (`1986-08-24`).

### 2.4 `modern_era` (`1992–2025`) — *VerifiedHistorical*
- **NAFTA, Zapatismo, Tequila Shock & Democracy:** On **January 1, 1994**, **NAFTA** entered force on the same morning the **EZLN** launched its indigenous uprising in Chiapas. Months later, the **December 20, 1994 peso devaluation** (*El Error de Diciembre*) sparked the Tequila Crisis and a U.S./IMF stabilization package. On **July 2, 2000**, Vicente Fox (PAN) won the presidency, peacefully ending 71 years of continuous PRI executive rule.
- **Security Crisis & Constitutional Oscillations:** President Felipe Calderón launched **Operación Conjunta Michoacán** (`2006-12-11`), initiating an enduring militarized conflict against fractured cartels (Sinaloa, CJNG, Gulf/Northeast splinters). Energy and security institutions swung across administrations: the **2013 Energy Reform** (`2013-12-20`) opened oil and electricity to private capital; the **National Guard** constitutional reform (`2019-03-26`, deployed `2019-06-30`) centralized federal policing; the **April 20, 2022 Mining Law** reserved lithium to the State (**LitioMx**, `2022-08-23`); and **2024** brought Mexico's first woman president, **Claudia Sheinbaum** (elected `2024-06-02`, inaugurated `2024-10-01`), alongside the **September 15, 2024** constitutional judicial reform.
- **USMCA Nearshoring & Climate/Energy Shocks:** **USMCA** (signed `2018-11-30`, in force `2020-07-01`) accelerated manufacturing relocation into Nuevo León, the Bajío, and the borderlands, lifting Mexico to #1 U.S. goods trading partner (full-year `2023`, confirmed `2024-02-07`). Simultaneously, **Winter Storm Uri** (`2021-02-15`), the **Monterrey water emergency** (`2022-06`), **Category 5 Hurricane Otis** destroying Acapulco (`2023-10-25`, strongest Eastern Pacific landfall on record), the **Cutzamala record low** (`2024-06-21`), and **March 2025 U.S. tariff brinkmanship** (**Plan México** unveiled `2025-01-13`; 25% IEEPA tariffs effective `2025-03-04`; USMCA exemption executive order signed `2025-03-06`, effective `2025-03-07`) exposed structural bottlenecks, while the **Tren Maya** (`2023-12-15`) and **Interoceanic Corridor Line Z** (`2023-12-22`) reshaped southern logistics.

### 2.5 `near_future` (`2026–2100`) & `endless_horizon` (`2101+`) — *Projected*
All post-2025 lore entries are explicitly tagged `historical_status: Projected` and grounded in observable structural trajectories rather than historical assertions:
- **USMCA Joint Review Cycle (`2026+`):** Mandatory Article 34.7 review pressures North America toward tighter non-regional rules of origin, external steel/EV tariff coordination, and automated customs perimeters.
- **Hydrological & Grid Ceilings (`2026–2050`):** Compound El Niño droughts threaten Valley of Mexico and Rio Bravo allocations simultaneously, forcing national desalination, Cutzamala overhaul, underground natural gas storage, and **Sonoran gigawatt solar-storage HVDC exports** northward.
- **Demographic Aging & Value-Chain Climbing (`2030–2075`):** With fertility below replacement, Mexico must shift from labor-cost arbitrage to semiconductor packaging, photonics, aerospace, and automated logistics across Monterrey, Querétaro, Guadalajara, and the Isthmus.
- **Endless Horizon (`2101+`):** Autonomous maglev freight across Tehuantepec, low-latitude Caribbean/Gulf orbital launch infrastructure, and closed-loop lacustrine restoration in the Valley of Mexico demonstrate ADR-006's unbounded timeline design.

---

## 3. Regional Bloc Architecture & Full 32-State Registry

Total Horizon's MVP map (`data/scenarios/mexico_blocks.ron`) divides Mexico into **8 Regional Blocs** spanning all **32 Federal Entities**. Every bloc and state exists as a first-class `GraphNode` in `nodes_countries_mexico_blocs.ron` and participates in internal/external graph edges in `edges_mexico.ron`.

| Regional Bloc (`bloc:*`) | AI Posture | Base Power (`bp`) | Constituent States (`state:*`) | Strategic Identity & Core Dependencies |
| :--- | :--- | ---: | :--- | :--- |
| **`bloc:bloc_northeast`** (Northeast) | `RegionalHegemon` | `6800` | `state_nuevo_leon`, `state_tamaulipas` | Monterrey steel, finance & nearshoring epicenter; Laredo trade gate (`chokepoint:laredo_border_corridor`); acute water & Texas gas exposure; fiscal friction with Mexico City. |
| **`bloc:bloc_central_highlands`** (Central Highlands) | `RegionalHegemon` | `8000` | `state_cdmx`, `state_edomex`, `state_puebla`, `state_hidalgo`, `state_morelos`, `state_tlaxcala` | Federal political/financial command, 20M+ Valle de México megalopolis, Puebla–Tlaxcala German auto belt, Tula refining, Cutzamala aquifer deficit, seismic hazard. |
| **`bloc:bloc_gulf_south`** (Gulf & South) | `ResourceRentier` | `5400` | `state_veracruz`, `state_tabasco`, `state_oaxaca`, `state_guerrero`, `state_chiapas` | Pemex oil/petrochemicals (Veracruz, Tabasco/Dos Bocas), Grijalva hydropower, Isthmus dry canal (`chokepoint:tehuantepec_isthmus`), southern migration frontier (`country:GTM`), hurricane/flood risk. |
| **`bloc:bloc_north`** (North) | `FrontlineDefender` | `5200` | `state_chihuahua`, `state_coahuila`, `state_durango`, `state_zacatecas` | Ciudad Juárez maquilas, Saltillo–Ramos Arizpe auto/coal/steel, La Laguna cross-state metropolis, Zacatecas silver, 1944 Rio Conchos water-treaty flashpoint. |
| **`bloc:bloc_west`** (West) | `PragmaticBalancer` | `5600` | `state_jalisco`, `state_nayarit`, `state_colima`, `state_michoacan` | Guadalajara electronics ("Silicon Valley of Mexico"), Manzanillo & Lázaro Cárdenas Pacific container gateways, Michoacán avocados, Cristero heritage & cartel contestation. |
| **`bloc:bloc_bajio`** (Bajío) | `MercantileTrader` | `5800` | `state_guanajuato`, `state_queretaro`, `state_aguascalientes`, `state_slp` | Continental automotive, aerospace (Querétaro/Safran) & logistics spine along Highway 57; Japanese & German OEM hubs; 1917 Constitutional capital; highway security friction. |
| **`bloc:bloc_northwest`** (Northwest) | `MercantileTrader` | `5000` | `state_bc`, `state_bcs`, `state_sonora`, `state_sinaloa` | Cali-Baja aerospace/maquilas, Sonora copper/lithium/solar (`Plan Sonora`), Sinaloa irrigated breadbasket & trafficking hub, isolated BCS grid, Colorado River treaty tie. |
| **`bloc:bloc_yucatan`** (Yucatan Peninsula) | `PragmaticBalancer` | `4400` | `state_campeche`, `state_yucatan`, `state_qroo` | Highest internal stability (`state_yucatan`), Campeche offshore crude (Cantarell/KMZ), Cancún–Riviera Maya tourism, Tren Maya loop, gas pipeline bottleneck & sea-level exposure. |

---

## 4. External Geopolitical Linkages & Chokepoints

`data/lore/graph/edges_mexico.ron` encodes **83 typed weighted edges** connecting all 41 Mexican nodes (zero isolated states, single connected component) with global partners and chokepoints:

- **North American Core (`country:USA`, `country:CAN`, `org:usmca`):** Bidirectional `TradeDependency` (`9200 bp` with USA), `MigrationCorridor` (`8800 bp`), directed `EnergyDependency` on U.S. pipeline gas (`8000 bp`), `ArmsSupply` (`6000 bp`), Canadian mining `FinancialExposure` (`5400 bp`), and historical `Rivalry` (`1900–1945`), complementing the bilateral `DiplomaticAlignment` edge hosted in `americas_north`.
- **Chokepoints:** Sovereign `ChokepointControl` over `chokepoint:tehuantepec_isthmus` (`9400 bp`) and `chokepoint:laredo_border_corridor` (`9000 bp`), balanced against `ChokepointExposure` to `chokepoint:panama_canal` (`6200 bp`) and bilateral `Rivalry` (`5000 bp`) between Tehuantepec and Panama.
- **Latin America & Caribbean (`country:GTM`, `country:BLZ`, `country:CUB`, `country:BRA`, `country:COL`, `country:VEN`, `country:ARG`, `org:oas`, `org:celac`, `org:pacific_alliance`):** Southern border migration corridor via Chiapas (`state:state_chiapas -> country:GTM`, `8000 bp`) alongside bilateral `TradeDependency` (`4800 bp`), unbroken diplomatic ties with Cuba (`6400 bp`), Pacific Alliance trade alignment with Colombia (`5800 bp`), and regional leadership competition with Brazil (`3800 bp`).
- **Europe & Indo-Pacific (`country:ESP`, `country:GBR`, `country:FRA`, `country:DEU`, `country:CHN`, `country:JPN`, `org:un`, `org:apec`):** Spanish retail banking `FinancialExposure` (`6400 bp`), German auto (`5600 bp`) and French aerospace (`3800 bp`) ties, Japanese OEM assembly (`5800 bp`), and Chinese intermediate-component `SupplyChainDependency` (`7000 bp`) shifting into projected `near_future` tariff friction (`4200 bp`).

---

## 5. Simulation & Narrative Hook Index

- **7 Dynamic Situations (`mexico_situations.ron`):** `sit_mx_revolution_constitution`, `sit_mx_cristero_consolidation`, `sit_mx_oil_miracle`, `sit_mx_debt_democratic_transition`, `sit_mx_security_nearshoring`, `sit_mx_isthmus_corridor`, and `sit_mx_water_grid_integration_2026`.
- **49 Events (`mexico_flagship.ron`):** Covering all 6 eras, all 8 `Category` variants, and all 8 regional blocs, linked by **8 `ScheduleEvent` chains** (10 scheduled links), ensuring every `is_chain_followup: true` event fires cleanly from its predecessor.
- **16 Decisions (`mexico_decisions.ron`):** Spanning infrastructure mega-projects, energy/water security, National Guard reform, fiscal compacts, and three regional-bloc unification acts culminating in `dec_mx_reconstitute_federal_republic`.
- **33 News Dispatches (`mexico_news.ron`):** National, Regional, and World breaking dispatches synchronized to major events across `1900–2108`.
