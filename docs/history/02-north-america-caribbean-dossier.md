# Regional Historical & Geopolitical Dossier: North America, Central America & the Caribbean (`americas_north`)

- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Shard ID / Region ID:** `americas_north` (23 Sovereign & Self-Governing Entities; Mexico `country:MEX` is covered separately in [01-mexico-flagship-dossier.md](01-mexico-flagship-dossier.md))
- **Timeline Coverage:** `1900–2025` (`VerifiedHistorical`) and `2026–2100+` (`Projected`)
- **Related Data Shards:**
  - `data/lore/graph/nodes_countries_americas_north.ron` (23 `GraphNode` entries)
  - `data/lore/graph/edges_americas_north.ron` (109 typed, weighted `GraphEdge` entries)
  - `data/lore/situations/regional_situations_americas_north.ron` (6 Dynamic Situations)
  - `data/lore/events/americas_north.ron` (45 ADR-006 `EventDef` entries with multi-step `ScheduleEvent` chains)
  - `data/lore/decisions/americas_north_decisions.ron` (12 `DecisionDef` entries)
  - `data/lore/news/americas_north_news.ron` (28 `NewsDispatchDef` entries)
  - `data/lore/localization/en/americas_north.ron` and `data/lore/localization/es/americas_north.ron`

---

## 1. Strategic Overview & Actor Roster (23 Entities)

This theater spans three tightly coupled strategic sub-regions orbiting the continental superpower (`country:USA`):

1. **Continental & Arctic North America (`USA`, `CAN`, `GRL`):** Deep aerospace integration (Ogdensburg 1940, NORAD 1958), integrated energy and automotive manufacturing (NAFTA 1994, USMCA 2020), critical minerals, and emerging Arctic sovereignty stakes across the GIUK Gap (`chokepoint:giuk_gap`), Pituffik Space Base (formerly Thule), and Canada's Northwest Passage claim.
2. **Central America & the Isthmus (`PAN`, `GTM`, `HND`, `SLV`, `NIC`, `CRI`, `BLZ`):** Defined by the Panama Canal (`chokepoint:panama_canal`), Cold War counterinsurgency and proxy conflicts (1954–1996), Costa Rica's 1948 demilitarization, Belize's territorial dispute with Guatemala, SICA integration, PRC–Taiwan diplomatic shifts, and northbound migration through Mexico toward the Laredo/US border corridor.
3. **Greater & Lesser Antilles (`CUB`, `HTI`, `DOM`, `JAM`, `TTO`, `BHS`, `BRB`, `ATG`, `DMA`, `GRD`, `KNA`, `LCA`, `VCT`):** Defined by Cuba's 1959 revolution and Cold War brinkmanship, post-colonial Commonwealth independence waves (1962–1983), CARICOM regionalism (1973), Trinidadian hydrocarbon exports, Hispaniola's security and border divergence, and acute hurricane and debt exposure.

### Canonical 23-Actor Promotion & Off-Map Mapping

| ISO-A3 | `world_key` | Sub-Region | Promotion Tier | `offmap_power_group` | Base AI Posture |
| :---: | :--- | :--- | :--- | :--- | :--- |
| `USA` | `country_united_states` | North America | `V02OffMapPower` | `offmap_usa` | `HegemonicGuarantor` |
| `CAN` | `country_canada` | North America | `V10WorldOnMap` | `offmap_usa` | `PragmaticBalancer` |
| `GRL` | `country_greenland` | North America (Arctic) | `V10WorldOnMap` | `offmap_usa` | `ResourceRentier` |
| `CUB` | `country_cuba` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `FortressIsolationist` |
| `PAN` | `country_panama` | Central America | `V10WorldOnMap` | `offmap_latam` | `MercantileTrader` |
| `GTM` | `country_guatemala` | Central America | `V10WorldOnMap` | `offmap_latam` | `PragmaticBalancer` |
| `HND` | `country_honduras` | Central America | `V10WorldOnMap` | `offmap_latam` | `FragileSurvivor` |
| `SLV` | `country_el_salvador` | Central America | `V10WorldOnMap` | `offmap_latam` | `PragmaticBalancer` |
| `NIC` | `country_nicaragua` | Central America | `V10WorldOnMap` | `offmap_latam` | `RevisionistChallenger` |
| `CRI` | `country_costa_rica` | Central America | `V10WorldOnMap` | `offmap_latam` | `NonAlignedHedger` |
| `BLZ` | `country_belize` | Central America | `V10WorldOnMap` | `offmap_latam` | `FrontlineDefender` |
| `HTI` | `country_haiti` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `FragileSurvivor` |
| `DOM` | `country_dominican_republic` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `MercantileTrader` |
| `JAM` | `country_jamaica` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `MercantileTrader` |
| `TTO` | `country_trinidad_and_tobago` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `ResourceRentier` |
| `BHS` | `country_bahamas` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `MercantileTrader` |
| `BRB` | `country_barbados` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `NonAlignedHedger` |
| `ATG` | `country_antigua_and_barbuda` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `FragileSurvivor` |
| `DMA` | `country_dominica` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `FragileSurvivor` |
| `GRD` | `country_grenada` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `FragileSurvivor` |
| `KNA` | `country_saint_kitts_and_nevis` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `FragileSurvivor` |
| `LCA` | `country_saint_lucia` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `FragileSurvivor` |
| `VCT` | `country_saint_vincent_and_the_grenadines` | Caribbean | `V10WorldOnMap` | `offmap_latam` | `FragileSurvivor` |

---

## 2. Verified Historical Trajectory (`1900–2025`)

All dates and treaties below are verified historical anchors tagged `VerifiedHistorical` in `.ron` data.

### Era I — Industrial Empires (`1900–1918`)
- **Panama Canal Creation:** Panama separated from Colombia on **1903-11-03** with US naval backing; the **Hay–Bunau-Varilla Treaty** (**1903-11-18**) granted Washington perpetual control over a 10-mile Canal Zone. Ten years of excavation culminated when *SS Ancon* opened the waterway on **1914-08-15**, transforming US naval mobility and global shipping.
- **Caribbean Protectorates & "Banana Wars":** Washington secured Guantanamo Bay under the 1903 lease and launched prolonged US Marine interventions across the canal approaches: **Nicaragua (1912–1933)**, **Haiti (1915-07-28 to 1934-08-01)**, and the **Dominican Republic (1916–1924)**.
- **Canada's Atlantic War Effort:** As a British Dominion, Canada mobilized massively for World War I; on **1917-12-06**, the munitions collision of *SS Mont-Blanc* and *SS Imo* caused the **Halifax Explosion** (~2,000 killed, ~9,000 injured), the largest pre-nuclear man-made blast.

### Era II — Total War (`1919–1945`)
- **Dominion Sovereignty & Continental Defense:** The **Statute of Westminster (1931-12-11)** codified Canada's legislative independence. As Nazi Germany conquered Western Europe, President Franklin D. Roosevelt and Prime Minister W. L. Mackenzie King signed the **Ogdensburg Agreement (1940-08-18)**, creating the Permanent Joint Board on Defense, followed by the US–UK **Destroyers-for-Bases Agreement (1940-09-02)** granting American bases across the Bahamas, Jamaica, Trinidad, Antigua, and Saint Lucia.
- **Greenland Strategic Entry:** After Germany occupied Denmark in April 1940, Danish Ambassador Henrik Kauffmann signed the **Agreement Relating to the Defense of Greenland (1941-04-09)** with Secretary Cordell Hull, authorizing US airfields and weather stations across the island.
- **Caribbean Autocracies:** Rafael Trujillo consolidated power in the Dominican Republic (ordering the October 1937 Parsley Massacre along the Haitian border), while the Somoza dynasty consolidated control in Nicaragua following the 1933 Marine withdrawal.

### Era III — Cold War (`1946–1991`)
- **Hemispheric & Arctic Institutions:** The **OAS Charter** was adopted on **1948-04-30**, NATO formed on **1949-04-04**, the **Defense of Greenland Agreement (1951-04-27)** enabled Thule Air Base (now Pituffik Space Base), and **NORAD** was formally signed on **1958-05-12**. On **1948-12-01**, Costa Rica abolished its standing military (Article 12 of the 1949 Constitution), creating a durable democratic exception.
- **Cuba & Nuclear Brinkmanship:** Fulgencio Batista fled Havana on **1959-01-01**. Following the failed CIA-backed **Bay of Pigs invasion (1961-04-17 to 1961-04-20)** and **Proclamation 3447 (1962-02-03)** formalizing the US embargo, Soviet medium-range nuclear missiles in Cuba triggered the **Cuban Missile Crisis (1962-10-16 to 1962-10-28)**. Subsequent US Cold War interventions included **Operation Power Pack** in the Dominican Republic (**1965-04-28**), **Operation Urgent Fury** in Grenada (**1983-10-25**), and **Operation Just Cause** in Panama (**1989-12-20**).
- **Central American Civil Wars & Peace:** Operation PBSuccess toppled Guatemalan President Jacobo Arbenz on **1954-06-27**. El Salvador and Honduras fought the 100-hour **Football War (1969-07-14 to 1969-07-18)**. The **Sandinista Revolution (1979-07-19)** ignited the 1980s Contra war and intensified civil wars in El Salvador and Guatemala. Regional mediation culminated in **Esquipulas II (1987-08-07)** and the **Tegucigalpa Protocol (1991-12-13)** founding SICA.
- **Caribbean Decolonization & Canal Diplomacy:** Commonwealth Caribbean nations achieved independence between 1962 and 1983 (`JAM` 1962-08-06, `TTO` 1962-08-31, `BRB` 1966-11-30, `BHS` 1973-07-10, `GRD` 1974-02-07, `DMA` 1978-11-03, `LCA` 1979-02-22, `VCT` 1979-10-27, `BLZ` 1981-09-21, `ATG` 1981-11-01, `KNA` 1983-09-19) and created **CARICOM** via the **Treaty of Chaguaramas (1973-07-04)**. On **1977-09-07**, the **Torrijos–Carter Treaties** scheduled the return of the Panama Canal under permanent neutrality.

### Era IV — Modern Era (`1992–2025`)
- **Central American Peace, Disasters & Security:** The **Chapultepec Peace Accords (1992-01-16)** ended El Salvador's civil war and the **Firm and Lasting Peace Accord (1996-12-29)** ended Guatemala's 36-year conflict. **Hurricane Mitch (October 1998)** killed ~7,000 in Honduras (11,000+ region-wide), cementing northbound migration and remittances. El Salvador adopted a sweeping **state of exception (2022-03-27)** under President Nayib Bukele to dismantle MS-13 and Barrio 18.
- **North American Trade & Industrial Policy:** **NAFTA (1994-01-01)** and **USMCA (2020-07-01)** integrated US–Canada–Mexico manufacturing, reinforced by the **CHIPS and Science Act (2022-08-09)**. However, on **2025-03-04**, Washington invoked IEEPA to impose **25% tariffs on most Canadian imports (10% on energy)**, sparking Canadian retaliation and testing continental integration ahead of the 2026 USMCA review.
- **Panama Canal Sovereignty, Drought & Great-Power Competition:** Panama assumed full canal sovereignty on **1999-12-31** and inaugurated the Third Set of Locks on **2016-06-26**. Severe **El Nino drought (2023–2024)** depleted Gatun Lake, slashing daily slots from 36+ to as low as 22–24/day and Neopanamax draft from 50 ft to 44 ft. After Panama (2017-06-13), El Salvador (2018), Nicaragua (2021-12-09), and Honduras (2023-03-26) recognized Beijing, US pressure led Panama to serve **BRI withdrawal notice in February 2025**, followed by CK Hutchison's **2025-03-04** in-principle deal to sell its Balboa and Cristobal terminal stakes to a BlackRock-led consortium.
- **Caribbean Resilience, Cuban Thaw & Haiti's Collapse:** Washington and Havana announced diplomatic normalization on **2014-12-17** (reopening embassies **2015-07-20**) before renewed sanctions returned in the late 2010s. Haiti's **2010-01-12** magnitude 7.0 earthquake and the **2021-07-07** assassination of President Jovenel Moise culminated in gang dominance and the arrival of the Kenya-led **Multinational Security Support mission (2024-06-25)**. Elsewhere, Hurricane Maria devastated Dominica (**2017-09-18**), while **Barbados became a republic (2021-11-30)** and championed climate-debt reform.
- **Greenland & Arctic Diplomacy:** Greenland moved from Home Rule (**1979-05-01**) to the **Self-Government Act (2009-06-21)**. Canada, Denmark, and Greenland resolved the **Hans Island ("Whisky War")** dispute on **2022-06-14**, creating a shared land border. On **2025-03-11**, Demokraatit (led by Jens-Frederik Nielsen) won Greenland's general election amid heightened US rhetoric, followed by Vice President JD Vance's **2025-03-28** visit to Pituffik Space Base.

---

## 3. Projected Geopolitical Horizon (`2026–2100+`)

All content dated `2026` onward is strictly tagged `Projected` and models plausible structural pressures rather than fixed historical determinism:

1. **Panama Canal Water Security vs. Interoceanic Alternatives (`2026–2060`):** Recurring El Nino cycles turn the proposed **Rio Indio reservoir** into an existential choice for Panama (`evt_an_rio_indio_reservoir`). Failure to secure dry-season freshwater drives LNG and container shippers toward Mexico's Tehuantepec rail corridor (`chokepoint:tehuantepec_isthmus`) or long-haul diversions.
2. **North American AI Compute, HVDC Grids & Critical Minerals (`2026–2055`):** Gigawatt-scale AI data centers strain US regional grids (`evt_an_ai_grid_crunch`). Players choose between continental integration (Canadian hydropower + critical minerals + US nuclear/SMRs + Mexican solar) or tariff-walled domestic rationing (`sit_an_north_america_ai_energy_canal_stress`).
3. **Greenlandic Statehood & Ice-Free Northwest Passage (`2030–2075`):** Under the 2009 Self-Government Act, Greenlandic voters face a referendum balancing Danish fiscal transfers, rare-earth offtake agreements, and Pituffik/NATO security guarantees (`evt_an_greenland_referendum`). Retreating late-summer sea ice opens commercial bulk shipping through Canada's archipelago (`evt_an_northwest_passage_season`), testing Ottawa's internal-waters claim against US and Asian transit demands.
4. **Caribbean Super-Seasons & Mesoamerican Dry Corridor (`2035–2080`):** Warmer Atlantic basins raise the frequency of rapid-intensification Category 5 storms (`evt_an_hurricane_superseason`), raising Caribbean debt-pause clauses and CARICOM insurance pooling. Prolonged Central American Dry Corridor droughts (`evt_an_climate_exodus`) force either regional labor-mobility compacts or hardened frontiers.
5. **Endless Horizon (`2101+`):** Three projected events model long-horizon regional governance: `evt_an_hemispheric_charter` (`2112`) tests continental infrastructure and climate federation; `evt_an_arctic_transpolar_compact` (`2122`) models joint Nunavut–Nuuk polar transit rules versus unilateral Arctic tolls; and `evt_an_caribbean_adaptation_trust` (`2134`) pits a capitalized CARICOM–isthmian coastal adaptation trust against selective bilateral port hardening.

---

## 4. Knowledge Graph & Kuro-AI Integration Hooks

- **Chokepoint Cascades:** `chokepoint:panama_canal` links directly to `country:PAN` (`ChokepointControl`), `country:USA` (`ChokepointControl` 1903–1999, `ChokepointExposure` post-1999), `country:CHN` (`ChokepointExposure`), and projects spillover risk onto `chokepoint:tehuantepec_isthmus`. `chokepoint:giuk_gap` anchors `country:GRL`, while `chokepoint:laredo_border_corridor` binds `country:USA` to `country:MEX`.
- **Six Dynamic Situations:** Track multi-decade arcs (`sit_an_us_hegemony_panama_canal`, `sit_an_cuban_missile_caribbean_cw`, `sit_an_central_america_wars_migration`, `sit_an_arctic_greenland_nw_passage`, `sit_an_caribbean_fragility_climate`, `sit_an_north_america_ai_energy_canal_stress`) with milestone events, breaking news dispatches, and graph edge-delta resolutions.
- **Eight Multi-Step `ScheduleEvent` Chains:** Canal Zone → Opening; Torrijos–Carter → Handover → 2023 Drought → Rio Indio; Cuban Revolution → Bay of Pigs → Missile Crisis; Sandinista Victory → Esquipulas II → Chapultepec → Guatemala Peace; 1941 Greenland Pact → 1951 Thule Base; 2025 Greenland Pressure → 2034 Referendum → 2042 Northwest Passage; NAFTA → USMCA → 2025 Tariffs → 2031 AI Grid Crunch; Haiti 2010 Quake → 2024 MSS Mission.
