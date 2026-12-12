# 06a. Middle East & North Africa (MENA) Historical & Geopolitical Dossier (`1900–2100+`)

- **Shard / Region:** `mena` (`data/lore/*mena*`)
- **Coverage:** 23 ISO-A3 polities across the Maghreb, Nile Valley, Levant, Anatolia, Persian Gulf, and Arabian Peninsula
- **Timeline Scope:** 6 canonical eras (`industrial_empires` 1900–1918, `total_war` 1919–1945, `cold_war` 1946–1991, `modern_era` 1992–2025, `near_future` 2026–2100, `endless_horizon` 2101+)
- **Epistemic Tagging:** All 1900–2025 entries are tagged `VerifiedHistorical` with dated verification notes. All 2026–2100+ entries are tagged `Projected` and grounded in observable energy, desalination, maritime-security, and hydrological trajectories.

---

## 1. Strategic Geography & Five Global Chokepoints

MENA links the Atlantic, Mediterranean, Black Sea, Red Sea, Persian Gulf, and Indian Ocean. Five of Total Horizon's nineteen global maritime chokepoints sit on or along MENA shorelines, giving regional crises immediate worldwide trade and energy ripples:

| Chokepoint Node | Controlling / Littoral MENA Actors | Primary Systemic Role |
|---|---|---|
| `chokepoint:suez_canal` | `country:EGY` (preceded by `country:GBR` until 1956-07-26) | Europe–Asia container and hydrocarbon artery; primary hard-currency toll source for Egypt. |
| `chokepoint:strait_of_hormuz` | `country:IRN`, `country:OMN` | Single maritime exit for Saudi, Kuwaiti, Qatari, Iraqi, Bahraini, and partial Emirati oil and LNG (~20% of global petroleum liquids). |
| `chokepoint:bab_el_mandeb` | `country:YEM` (contested from Hodeidah coast) | Southern gate of the Red Sea; disruption forces mass Cape of Good Hope rerouting and collapses Suez tolls and Eilat traffic. |
| `chokepoint:turkish_straits` | `country:TUR` (1936-07-20 Montreux Convention) | Sole maritime outlet of the Black Sea; Article 19 empowers Ankara to bar belligerent warships (invoked 2022-02-28). |
| `chokepoint:strait_of_gibraltar` | `country:MAR` (co-custodian via Tanger Med & southern littoral) | Western entrance to the Mediterranean; Atlantic container hub and North Africa–Europe energy/migration corridor. |

Overland bypass infrastructure (`dec_mena_hormuz_bypass_pipelines`, East-West Petroline to Yanbu, Habshan–Fujairah pipeline opened July 2012, and the Kirkuk–Ceyhan line resumed `2025-09-27` after the March 2023–September 2025 halt) and projected corridors (`are_ind_imec`, continental European HVDC links plus a revived 2040s `mar_gbr_power` cable after the UK's June 2025 CfD rejection of Xlinks, and `sau_egy_grid`) partially hedge — but cannot replace — open passage through Hormuz, Bab el-Mandeb, and Suez.

---

## 2. Assigned 23 MENA Polities (`nodes_countries_mena.ron`)

All 23 nodes carry `promotion_tier: V10WorldOnMap`. Cyprus (`CYP`) and Turkey (`TUR`) map to `offmap_europe`; the remaining 21 polities map to `offmap_global_markets`.

| ISO-A3 | `world_key` | Off-Map Group | AI Posture | Base Power (`bp`) | Structural Role |
|---|---|---|---|---:|---|
| `ARE` | `country_united_arab_emirates` | `offmap_global_markets` | `MercantileTrader` | 4300 | Gulf trade/aviation/SWF hub; OPEC, GCC, BRICS (2024), Abraham Accords (2020). |
| `BHR` | `country_bahrain` | `offmap_global_markets` | `FrontlineDefender` | 1800 | First Gulf oil strike (1932); US Fifth Fleet host; GCC; Abraham Accords (2020). |
| `CYP` | `country_cyprus` | `offmap_europe` | `FrontlineDefender` | 1600 | Independent 1960; divided since 1974-07-20; EU member (2004-05-01); East Med gas node. |
| `DZA` | `country_algeria` | `offmap_global_markets` | `NonAlignedHedger` | 4200 | Independent 1962-07-05; OPEC (1969); Transmed gas exporter to Italy; Sahel anchor. |
| `EGY` | `country_egypt` | `offmap_global_markets` | `PragmaticBalancer` | 5600 | Suez custodian; Arab League HQ (1945); Camp David peace (1978/1979); BRICS (2024); Nile downstream. |
| `IRN` | `country_iran` | `offmap_global_markets` | `RevisionistChallenger` | 5400 | OPEC founder (1960); Islamic Republic (1979-02-11, proclaimed 1979-04-01); SCO (2023) & BRICS (2024); Hormuz & proxy reach. |
| `IRQ` | `country_iraq` | `offmap_global_markets` | `FragileSurvivor` | 3600 | OPEC founder (Baghdad, 1960-09-14); scarred by 1980, 1991, and 2003 wars; downstream Tigris–Euphrates. |
| `ISR` | `country_israel` | `offmap_global_markets` | `FrontlineDefender` | 5800 | Proclaimed 1948-05-14; undeclared nuclear deterrent; US QME partner; East Med gas exporter. |
| `JOR` | `country_jordan` | `offmap_global_markets` | `PragmaticBalancer` | 2000 | Hashemite buffer monarchy; 1994-10-26 peace treaty with Israel; major refugee host; acute water deficit. |
| `KWT` | `country_kuwait` | `offmap_global_markets` | `ResourceRentier` | 2600 | OPEC founder (1960); GCC founder (1981); invaded by Iraq 1990-08-02 and liberated 1991-02-28. |
| `LBN` | `country_lebanon` | `offmap_global_markets` | `FragileSurvivor` | 1300 | Confessional republic; 1975–1990 civil war; Hezbollah stronghold; post-2019 financial collapse. |
| `LBY` | `country_libya` | `offmap_global_markets` | `FragileSurvivor` | 2400 | Independent 1951; OPEC (1962); Gaddafi era (1969–2011); split Tripoli/eastern administrations since 2014. |
| `MAR` | `country_morocco` | `offmap_global_markets` | `PragmaticBalancer` | 3800 | Gibraltar co-custodian; global phosphate leader; Green March (1975-11-06); AU (2017); Abraham Accords (2020). |
| `OMN` | `country_oman` | `offmap_global_markets` | `NonAlignedHedger` | 2200 | Controls Hormuz traffic lanes off Musandam; GCC founder; quiet diplomatic mediator (US–Iran, Yemen). |
| `PSX` | `country_palestine` | `offmap_global_markets` | `FragileSurvivor` | 900 | West Bank & Gaza claimant; Oslo framework (1993-09-13); UN non-member observer state (2012-11-29). |
| `QAT` | `country_qatar` | `offmap_global_markets` | `MercantileTrader` | 3200 | North Field LNG superpower; Al Udeid CENTCOM host; left OPEC 2019-01-01; AlUla thaw (2021-01-05). |
| `SAH` | `country_western_sahara` | `offmap_global_markets` | `FragileSurvivor` | 400 | Disputed between Morocco and Polisario/SADR since 1975; MINURSO since 1991; UNSC Res. 2797 (2025-10). |
| `SAU` | `country_saudi_arabia` | `offmap_global_markets` | `RegionalHegemon` | 6000 | Unified 1932; Dammam oil (1938-03-04); OPEC swing producer; GCC lead; Vision 2030 (2016-04-25). |
| `SDN` | `country_sudan` | `offmap_global_markets` | `FragileSurvivor` | 1700 | Independent 1956; 1959 Nile agreement partner; devastating SAF–RSF civil war since 2023-04-15. |
| `SYR` | `country_syria` | `offmap_global_markets` | `FragileSurvivor` | 1900 | French mandate to Baathist rule; 2011-03-15 civil war; fall of Assad regime on 2024-12-08. |
| `TUN` | `country_tunisia` | `offmap_global_markets` | `PragmaticBalancer` | 1600 | Independent 1956; Mohamed Bouazizi spark (2010-12-17) ignited Arab Spring; central Med departure hub. |
| `TUR` | `country_turkey` | `offmap_europe` | `RegionalHegemon` | 6200 | Treaty of Lausanne (1923-07-24); Republic (1923-10-29); Montreux (1936); NATO (1952-02-18); UCAV exporter. |
| `YEM` | `country_yemen` | `offmap_global_markets` | `FragileSurvivor` | 1400 | Unified 1990; civil war since 2014; Operation Decisive Storm (2015-03-26); Houthi Red Sea campaign (2023-11-19). |

---

## 3. Six-Era Historical & Projected Arc (`1900–2100+`)

### Era 1: Industrial Empires (`1900–1918`) — `VerifiedHistorical`
Constitutional upheavals tested both remaining regional empires: Mozaffar ad-Din Shah decreed Persia's First Majlis (`1906-08-05`), and the Young Turk Revolution forced Sultan Abdul Hamid II to restore the 1876 Ottoman Constitution (`1908-07-24`). World War I fractured the Ottoman Arab provinces between secret Anglo-French partition diplomacy (Sykes-Picot Agreement, `1916-05-16`) and Sharif Hussein's Arab Revolt from Mecca (`1916-06-10`).

### Era 2: Total War (`1919–1945`) — `VerifiedHistorical`
Mustafa Kemal's nationalist victory replaced the punitive Treaty of Sèvres with the Treaty of Lausanne (`1923-07-24`), leading to the Republic of Turkey (`1923-10-29`) and sovereign control of the Turkish Straits under the Montreux Convention (`1936-07-20`). Across the Levant and Mesopotamia, League of Nations mandates forged Syria, Lebanon, Iraq, Transjordan, and Palestine. On the Arabian Peninsula, commercial oil struck at Dammam Well No. 7 (`1938-03-04`) initiated Saudi Arabia's transformation into the central swing supplier of global hydrocarbons, while the Arab League was founded in Cairo (`1945-03-22`).

### Era 3: Cold War (`1946–1991`) — `VerifiedHistorical`
Decolonization, Arab nationalism, oil sovereignty, and superpower competition collided across four decades:
- **Arab-Israeli & Suez Arc:** Israel's proclamation (`1948-05-14`), Nasser's nationalization of the Suez Canal (`1956-07-26`) and the tripartite invasion (`1956-10-29`), the Six-Day War (`1967-06-05`), the October / Yom Kippur War (`1973-10-06`), and the Camp David Accords (`1978-09-17`) and 1979 peace treaty realigned Egypt toward Washington.
- **Oil & Revolutionary Upheaval:** The US-UK coup toppling Mohammad Mossadegh (`1953-08-19`), OPEC's founding in Baghdad (`1960-09-14`), the OAPEC oil embargo (`1973-10-17`) quadrupling crude prices, the Iranian Islamic Revolution (`1979-02-11`), the eight-year Iran-Iraq War (`1980-09-22` to `1988-08-20`), and the founding of the GCC (`1981-05-25`) reshaped Gulf security.
- **Maghreb & Eastern Mediterranean:** Algerian independence after the Evian Accords (`1962-07-05`), the 1974 division of Cyprus (`1974-07-20`), and Morocco's Green March into Western Sahara (`1975-11-06`) locked in durable territorial rivalries. Iraq's invasion of Kuwait (`1990-08-02`) triggered Operation Desert Storm (`1991-01-17`) and permanent US basing across the Gulf.

### Era 4: Modern Era (`1992–2025`) — `VerifiedHistorical`
- **Oslo to Iraq War:** Mutual recognition in the Oslo I Accord (`1993-09-13`) and Israel-Jordan peace (`1994-10-26`) failed to reach final status. The US-led invasion of Iraq (`2003-03-20`) eliminated Baghdad as an eastern counterweight to Iran, fueling sectarian war and Iranian proxy influence across Iraq, Syria, and Lebanon.
- **Arab Spring & Interlocking Proxy Wars:** Mohamed Bouazizi's self-immolation in Tunisia (`2010-12-17`) triggered uprisings across Egypt, Libya, Yemen, Bahrain, and Syria (`2011-03-15`). Saudi-led intervention in Yemen (`2015-03-26`), the 2017–2021 Qatar blockade (resolved by the AlUla Declaration, `2021-01-05`), and Sudan's SAF–RSF civil war (`2023-04-15`) multiplied humanitarian and maritime risks.
- **Realignments & Direct Escalation (`2020–2025`):** The Abraham Accords (`2020-09-15`), China's Beijing-brokered Saudi-Iran restoration (`2023-03-10`), and BRICS/SCO expansion reflected multipolar hedging. Following the October 2023 Gaza war, Houthi strikes from `2023-11-19` (*Galaxy Leader*) disrupted Bab el-Mandeb (`Operation Prosperity Guardian`, `2023-12-18`), Syrian rebels toppled Bashar al-Assad (`2024-12-08`), Ethiopia inaugurated GERD (`2025-09-09`), UNSC Resolution 2797 reframed Western Sahara diplomacy (`2025-10`), Israel and Iran fought the direct Twelve-Day War (`2025-06-13` to `2025-06-24`, with US strikes on `2025-06-22`), and Phase One of the Sharm el-Sheikh Gaza ceasefire entered force (`2025-10-10`).

### Era 5: Near Future (`2026–2100`) — `Projected`
Three structural pressures dominate projected MENA gameplay:
1. **Post-Oil Fiscal Transition (`evt_mena_proj_oil_demand_plateau`, 2034):** Transport electrification and plateauing global crude demand compress rentier surpluses, forcing GCC sovereign wealth funds into high-stakes competition over AI compute, ports, minerals, and clean hydrogen.
2. **Red Sea–Hormuz Security & Overland Corridors (`evt_mena_proj_red_sea_maritime_compact`, 2038):** Littoral states and Asian energy importers pursue automated maritime escorts alongside rail-port corridors (`IMEC`) and bypass pipelines.
3. **Solar Supergrids vs. Extreme Heat-Water Stress (`evt_mena_proj_trans_saharan_supergrid`, 2048; `evt_mena_proj_wet_bulb_aquifer_crisis`, 2064):** Continental European HVDC interconnectors — joined by a revived 2040s Morocco–UK subsea link following the UK's June 2025 Xlinks CfD rejection — turn Maghreb and Gulf irradiance into export electricity, while lethal summer wet-bulb spikes and declining Nile, Tigris, and Euphrates runoff force either shared desalination treaties or upstream-downstream water conflict.

### Era 6: Endless Horizon (`2101+`) — `Projected`
In `evt_mena_proj_post_carbon_water_compact` (2112), regional states either institutionalize a continental solar and modular nuclear desalination and aquifer-governance treaty linking all three maritime basins or retreat into tariffed sovereign hydro-fortresses. In `evt_mena_proj_red_sea_med_hydrogen_corridor` (2128), Gulf, Red Sea, and Maghreb electrolysis hubs decide whether to pool green-hydrogen and ammonia export terminals under a joint clearinghouse or preserve sovereign port tariffs.

---

## 4. Dynamic Situations, Event Chains & Decisions Architecture

### Dynamic Situations (`data/lore/situations/regional_situations_mena.ron`)
1. `sit_mena_ottoman_collapse_mandates` (`industrial_empires`–`total_war`, 1916) — Mandate borders vs. Arab federal compact.
2. `sit_mena_arab_israeli_suez` (`cold_war`, 1948) — 1948 war, Suez, 1967; resolves into Camp David peace or entrenched attrition.
3. `sit_mena_oil_shock_iran_revolution` (`cold_war`, 1973) — OAPEC embargo, 1979 revolution, Iran-Iraq War; resolves into GCC deterrence or revolutionary axis.
4. `sit_mena_gulf_wars_arab_spring_proxies` (`cold_war`–`modern_era`, 1990) — Kuwait, 2003 Iraq, Arab Spring, Assad collapse; resolves into diplomatic detente or fragmented spheres.
5. `sit_mena_red_sea_hormuz_chokepoints` (`modern_era`–`near_future`, 2023) — Bab el-Mandeb blockade, Twelve-Day War; resolves into maritime compact or Cape/pipeline diversion.
6. `sit_mena_proj_post_oil_water_heat` (`near_future`–`endless_horizon`, 2032, `Projected`) — Peak oil, HVDC supergrid, wet-bulb water emergency; resolves into post-carbon water compact or hydro-conflict.

### Multi-Step `ScheduleEvent` Chains (`data/lore/events/mena.ron` — 36 Events)
- **Ottoman Partition Chain:** `evt_mena_sykes_picot_arab_revolt` -> `evt_mena_treaty_of_lausanne`
- **Suez Crisis Chain:** `evt_mena_suez_nationalization` -> `evt_mena_suez_tripartite_crisis`
- **1973–1978 Oil & Peace Chain:** `evt_mena_yom_kippur_war` -> `evt_mena_oapec_embargo` -> `evt_mena_camp_david`
- **Gulf Revolutionary Chain:** `evt_mena_iranian_revolution` -> `evt_mena_iran_iraq_war`
- **Arab Spring to Post-Assad Chain:** `evt_mena_arab_spring_tunisia` -> `evt_mena_syrian_civil_war` -> `evt_mena_assad_falls`
- **Red Sea to Direct Escalation Chain:** `evt_mena_red_sea_shipping_crisis` -> `evt_mena_twelve_day_war`
- **Post-Carbon Climate Chain (`Projected`):** `evt_mena_proj_oil_demand_plateau` -> `evt_mena_proj_trans_saharan_supergrid` -> `evt_mena_proj_post_carbon_water_compact`

### Strategic Decisions (`data/lore/decisions/mena_decisions.ron` — 12 Decisions)
Covers Kemalist modernization (`TUR`), Montreux Straits closure (`TUR`), Suez twin-lane expansion (`EGY`), Hormuz bypass pipelines (`SAU`/`ARE`), North Field LNG expansion (`QAT`), Vision 2030 (`SAU`), domestic UCAV scaling (`TUR`), multi-tier missile defense (`ISR`), Tanger Med & Noor solar hub (`MAR`), backchannel mediation (`OMN`/`QAT`), plus two `Projected` near-future compacts: solar-nuclear desalination grid and joint Red Sea escort corridor.

---

## 5. Knowledge Graph Topology (`edges_mena.ron` — 101 Typed Edges)

The MENA edge graph encodes seven interlocking structural layers:
- **Institutional Memberships (27 edges):** OPEC (`SAU`, `IRN`, `IRQ`, `KWT`, `ARE`, `DZA`, `LBY`, plus historical `QAT` until 2019), GCC (`SAU`, `ARE`, `QAT`, `KWT`, `BHR`, `OMN`), Arab League, AU (`MAR`, `EGY`), UN (`PSX`), NATO (`TUR`), EU (`CYP` member, `TUR` customs union/alignment), BRICS (`IRN`, `EGY`, `ARE`), SCO (`IRN`).
- **Chokepoint Control & Exposure (17 edges):** Direct custody over Suez, Hormuz, Bab el-Mandeb, Turkish Straits, and Gibraltar paired with quantified export exposure (`KWT`/`QAT` at `10000 bp` on Hormuz; `EGY` at `9000 bp` on Bab el-Mandeb; `ARE` hedged to `7000 bp` via Fujairah; `IRQ` at `9000 bp` via Basra despite the `2025-09-27` Kirkuk–Ceyhan resumption).
- **Rivalries & Territorial Disputes (10 edges):** `ISR–IRN`, `ISR–PSX`, `SAU–IRN`, `MAR–DZA`, `MAR–SAH`, `TUR–CYP`, `EGY–ETH` (GERD/Nile), historical `IRQ–IRN` and `IRQ–KWT`, and `QAT–SAU` (the `GRC–TUR` Aegean dispute is owned by `europe_west`).
- **Proxy & Security Networks (17 edges):** US alliances/arms (`ISR`, `SAU`, `EGY`, `BHR`, `QAT`), Abraham Accords (`ISR–ARE`, `ISR–MAR`), Turkey–Qatar defense pact (`TUR–QAT`), Iran's regional network (`LBN`, `YEM`, `IRQ`, and ended `SYR` axis), Turkish influence (`LBY`, `SYR`), and Russian arms (`DZA`, `SYR`).
- **Global Energy, Food, Finance & Migration Dependencies (23 edges):** Crude and LNG flows to `CHN`, `IND`, `JPN`, `KOR`, `ITA`, and `org:eu`; Egyptian Black Sea grain dependence (`EGY->RUS`) and Gulf financial lifelines (`EGY->ARE` Ras El-Hekma); Moroccan phosphate supply to `IND`; Syrian, Tunisian, and Algerian migration corridors into `TUR`, `ITA`, `FRA`, and `org:eu`.
- **Infrastructure & Projected Era Shifts (7 edges):** East Med power/gas (`ISR–CYP`), Jordan–Israel water (`JOR–ISR`), and `Projected` links (`ARE–IND` IMEC, revived 2040s `MAR–GBR` subsea solar link after the UK's June 2025 Xlinks CfD rejection, `SAU–EGY` HVDC grid, Gulf maritime detente, and `SAU->org:brics` era transition).

---

## 6. Pack Inventory & Verification Summary

- `docs/history/06a-mena-dossier.md` — This regional dossier
- `data/lore/graph/nodes_countries_mena.ron` — 23 MENA country `GraphNode` entries (6 eras each)
- `data/lore/graph/edges_mena.ron` — 101 typed, weighted `GraphEdge` entries
- `data/lore/situations/regional_situations_mena.ron` — 6 `SituationDef` entries (5 `VerifiedHistorical`, 1 `Projected`)
- `data/lore/events/mena.ron` — 36 `EventDef` entries across all 6 eras and 8 categories, 7 multi-step chains
- `data/lore/decisions/mena_decisions.ron` — 12 `DecisionDef` entries (10 `VerifiedHistorical`, 2 `Projected`)
- `data/lore/news/mena_news.ron` — 25 `NewsDispatchDef` entries (20 `VerifiedHistorical`, 5 `Projected`)
- `data/lore/localization/en/mena.ron` & `data/lore/localization/es/mena.ron` — 432 bilingual keys each with exact 1:1 parity and zero orphan keys
