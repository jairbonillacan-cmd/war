# South America Historical & Geopolitical Dossier (`americas_south`, 1900–2100+)

- **Region / Shard ID:** `americas_south`
- **Off-Map Power Group (`v0.2`):** `offmap_latam` (`country:BRA` promoted at `V02OffMapPower`; remaining 11 states promoted at `V10WorldOnMap`)
- **Assigned ISO-A3 Countries (12):** `ARG`, `BOL`, `BRA`, `CHL`, `COL`, `ECU`, `GUY`, `PER`, `PRY`, `SUR`, `URY`, `VEN`
- **Temporal Rigor Contract:** All `1900–2025` entries are cross-checked against historical records and tagged `VerifiedHistorical` with `verification_note`. All `2026–2100+` entries are tagged `Projected` and grounded in documented lithium/copper reserves, Amazon basin hydrology, offshore Guiana energy developments, and maritime corridor trends.

---

## 1. Strategic Overview & Regional Structure

South America occupies a distinct geopolitical geometry defined by three mega-systems:
1. **The Rio de la Plata & Southern Cone (`BRA`, `ARG`, `URY`, `PRY`, `CHL`):** Transitioned from early twentieth-century armored-cruiser and dreadnought naval arms races and 1970s–1980s military dictatorships (`Operation Condor`, the 1982 Falklands/Malvinas War) into nuclear-safeguarded bilateral alignment (`ABACC`), hydropower integration (`Itaipu`), and the `Mercosur` customs union (1991), while controlling the `chokepoint:magellan_drake_passage` corridor.
2. **The Andean & Pacific Rim (`CHL`, `PER`, `BOL`, `ECU`, `COL`):** Dominated by high-altitude mineral wealth (world-leading copper and the `Lithium Triangle` across Chile, Argentina, and Bolivia), unresolved post-War of the Pacific landlocked transit politics (`BOL`–`CHL`–`PER`), intense dependence on `chokepoint:panama_canal`, Pacific Alliance open regionalism (2011), China's deepwater `Chancay` port gateway (2024), and counterinsurgency / transnational narco-port security dynamics (`COL` 2016 peace accord; `ECU` 2024 internal armed conflict decree).
3. **The Orinoco–Guiana–Amazon Basin (`VEN`, `GUY`, `SUR`, plus Amazonian `BRA`, `COL`, `PER`, `BOL`, `ECU`):** Anchored globally by the Amazon carbon and hydrological engine (`ACTO`), Venezuela's historic OPEC petroleum weight and post-2015 economic collapse (triggering >7 million regional migrants), and the rapid emergence of the Atlantic Guiana offshore petroleum province (`GUY` Stabroek Block 2015/2019; `SUR` Block 58 GranMorgu FID 2024) juxtaposed with the Essequibo territorial dispute.

---

## 2. Country Profiles & Promotion Tiers (`nodes_countries_americas_south.ron`)

| ISO-A3 | `world_key` | Promotion Tier | `ai_posture` | Base Power (`bp`) | Core Strategic Identity |
| :--- | :--- | :--- | :--- | ---: | :--- |
| `BRA` | `country_brazil` | `V02OffMapPower` | `RegionalHegemon` | 7900 | Continental anchor, Amazon steward, pre-salt deepwater oil, global soy/iron superpower, Mercosur & BRICS founder |
| `ARG` | `country_argentina` | `V10WorldOnMap` | `PragmaticBalancer` | 6100 | Agro-industrial exporter, Vaca Muerta shale gas, Lithium Triangle brines, South Atlantic sovereignty claimant |
| `CHL` | `country_chile` | `V10WorldOnMap` | `MercantileTrader` | 5800 | Global copper leader, Atacama lithium PPP, Strait of Magellan controller, Pacific Alliance & APEC anchor |
| `COL` | `country_colombia` | `V10WorldOnMap` | `FrontlineDefender` | 5600 | Bi-oceanic Caribbean-Pacific gateway, NATO Global Partner, post-FARC peace implementation, Venezuelan diaspora host |
| `PER` | `country_peru` | `V10WorldOnMap` | `PragmaticBalancer` | 5200 | Major copper/zinc producer, Pacific Alliance & APEC hub, COSCO Chancay deepwater megaport gateway |
| `VEN` | `country_venezuela` | `V10WorldOnMap` | `RevisionistChallenger` | 4700 | OPEC co-founder with largest proven heavy crude reserves, institutional/sanctions crisis, Essequibo claimant |
| `URY` | `country_uruguay` | `V10WorldOnMap` | `MercantileTrader` | 4300 | High-trust constitutional democracy, Mercosur Secretariat seat, >90% renewable wind-hydro electricity grid |
| `ECU` | `country_ecuador` | `V10WorldOnMap` | `FragileSurvivor` | 3700 | Dollarized oil and agro exporter, Galapagos maritime zone, frontline against transnational Pacific narco-ports |
| `BOL` | `country_bolivia` | `V10WorldOnMap` | `ResourceRentier` | 3400 | Landlocked Andean state holding Salar de Uyuni lithium, declining gas export corridor, full Mercosur accession (2024) |
| `GUY` | `country_guyana` | `V10WorldOnMap` | `FrontlineDefender` | 3300 | CARICOM headquarters, Stabroek offshore oil boom (Liza-1 2015, first oil 2019), ICJ Essequibo defense |
| `PRY` | `country_paraguay` | `V10WorldOnMap` | `NonAlignedHedger` | 3200 | Landlocked Parana-Paraguay river state, Itaipu clean hydropower surplus exporter, Mercosur founder |
| `SUR` | `country_suriname` | `V10WorldOnMap` | `NonAlignedHedger` | 2700 | Carbon-negative Guiana forest nation, GranMorgu Block 58 offshore FID (Oct 2024), Dutch diaspora & CARICOM ties |

---

## 3. Six-Era Historical & Projected Arc (`1900–2100+`)

### Era 1: `industrial_empires` (1900–1918) — VerifiedHistorical
- **1902-05-28 (`evt_sa_pactos_de_mayo_1902`):** Argentina and Chile sign the *Pactos de Mayo* in Santiago, enacting one of the earliest naval arms limitation conventions and British border arbitration.
- **1903-11-17 (`evt_sa_petropolis_acre_1903`):** Brazil and Bolivia sign the Treaty of Petropolis after the Acre rubber conflict, transferring Acre to Brazil in exchange for £2 million and construction of the Madeira-Mamore Railway.
- **1904-10-20 (`evt_sa_chile_bolivia_1904_treaty`):** Chile and Bolivia sign the Treaty of Peace and Friendship formalizing Chilean sovereignty over Antofagasta while building the Arica-La Paz rail link and guaranteeing perpetual commercial transit.

### Era 2: `total_war` (1919–1945) — VerifiedHistorical
- **1929-06-03 (`evt_sa_treaty_of_lima_1929`):** Peru and Chile divide the post-War of the Pacific provinces under the Treaty of Lima (Tacna to Peru, Arica to Chile, plus a complementary third-party cession veto protocol).
- **1932-06-15 → 1938-07-21 (`evt_sa_chaco_pitiantuta_1932` → `evt_sa_chaco_buenos_aires_peace_1938`):** Chain 1 tracks Bolivia's seizure of Lake Pitiantuta, full-scale Chaco War attrition (armistice June 12, 1935), and the July 21, 1938 Buenos Aires Peace Treaty awarding most of the Gran Chaco to Paraguay.
- **1939-12-13 (`evt_sa_river_plate_graf_spee_1939`):** Battle of the River Plate off Uruguay ends with neutral Montevideo enforcing the 72-hour Hague rule and the scuttling of *Admiral Graf Spee* on December 17, 1939.
- **1942-01-29 (`evt_sa_ecuador_peru_rio_1942`):** Following the 1941 war, Ecuador and Peru sign the Rio Protocol backed by Argentina, Brazil, Chile, and the United States (with ambiguities later sparking the 1981 Paquisha and 1995 Cenepa clashes until the October 26, 1998 Brasilia Presidential Act).
- **1942-08-22 (`evt_sa_brazil_wwii_1942`):** After German U-boat attacks on Brazilian coastal shipping, Brazil declares war on the Axis, provides Northeast air bases, and deploys the ~25,000-strong Brazilian Expeditionary Force (*FEB*) to Italy.

### Era 3: `cold_war` (1946–1991) — VerifiedHistorical
- **1952-04-09 / 1952-10-31 (`evt_sa_bolivia_revolution_1952`):** Bolivia's MNR National Revolution institutes universal suffrage, agrarian reform, and tin-mine nationalization under COMIBOL.
- **1966-05-26 (`evt_sa_guyana_independence_1966`) & 1975-11-25 (`evt_sa_suriname_independence_1975`):** Decolonization of the Guianas unfolds alongside the February 17, 1966 Geneva Agreement framework over Essequibo and Suriname's post-independence turbulence (including the February 25, 1980 Sergeants' Coup).
- **1973-04-26 (`evt_sa_itaipu_treaty_1973`):** Brazil and Paraguay sign the Itaipu Binational Hydropower Treaty (with Annex C surplus power terms reaching their 50-year renegotiation threshold in 2023).
- **1975-11-28 → 1982-04-02 (`evt_sa_condor_santiago_1975` → `evt_sa_falklands_malvinas_1982`):** Chain 2 connects the Santiago founding of Operation Condor (following the 1964 Brazilian, June 27, 1973 Uruguayan, and September 11, 1973 Chilean coups) with the ten-week 1982 South Atlantic War (April 2 – June 14, 1982), which fractured military rule and catalyzed redemocratization alongside the November 29, 1984 Beagle Channel Treaty.
- **1991-03-26 (`evt_sa_mercosur_asuncion_1991`):** Argentina, Brazil, Paraguay, and Uruguay sign the Treaty of Asuncion creating Mercosur, ending decades of Southern Cone geopolitical rivalry.

### Era 4: `modern_era` (1992–2025) — VerifiedHistorical
- **1994–2007 Macroeconomic & Energy Shifts:** Brazil's *Plano Real* (July 1, 1994) defeats hyperinflation; Argentina's December 2001 *corralito* and default (`evt_sa_argentina_corralito_2001`) spills into Uruguay; Petrobras confirms the giant Tupi ultra-deepwater pre-salt field on November 8, 2007 (`evt_sa_brazil_presalt_tupi_2007`), followed by Law No. 12.351 on December 22, 2010.
- **2011–2024 Trade & Port Realignment:** Chile, Colombia, Mexico, and Peru launch the Pacific Alliance on April 28, 2011 (`evt_sa_pacific_alliance_2011`); Bolivia promulgates Mercosur accession Law No. 1567 on July 4, 2024, deposits its ratification instrument at the July 8, 2024 Asuncion Summit, and becomes a full State Party on August 7, 2024; Peru and China inaugurate the COSCO-operated Chancay deepwater megaport on November 14, 2024 (`evt_sa_chancay_megaport_2024`); the EU and Mercosur conclude their political trade agreement in Montevideo on December 6, 2024 (`evt_sa_eu_mercosur_montevideo_2024`).
- **2015–2024 Guianas Oil Surge & Venezuelan Crisis:** Chain 3 links ExxonMobil's Liza-1 offshore discovery in Guyana (`evt_sa_liza_oil_discovery_2015`, May 20, 2015; first oil Dec 20, 2019), Venezuela's Essequibo referendum (`evt_sa_essequibo_referendum_2023`, Dec 3, 2023, following the ICJ's Dec 18, 2020 jurisdiction judgment and Mercosur's Aug 5, 2017 Ushuaia suspension), and the Argyle Declaration (`evt_sa_argyle_deescalation_2023`, Dec 14, 2023). Concurrent milestones cover Venezuela's disputed July 28, 2024 election (`evt_sa_venezuela_election_crisis_2024`) and Suriname's October 1, 2024 $10.5B GranMorgu Block 58 FID (`evt_sa_suriname_granmorgu_2024`).
- **Andean Peace, Security & Minerals:** Colombia signs the revised Teatro Colon FARC-EP peace agreement on November 24, 2016 (`evt_sa_colombia_farc_peace_2016`); Chile unveils its National Lithium Strategy on April 20, 2023 (`evt_sa_chile_lithium_strategy_2023`, culminating in the May 31, 2024 Codelco-SQM definitive contract); Ecuador declares an internal armed conflict via Executive Decree No. 111 on January 9, 2024 (`evt_sa_ecuador_armed_conflict_2024`).

### Era 5: `near_future` (2026–2100) — Projected
- **Lithium Triangle Industrial Sovereignty (`sit_sa_lithium_triangle_green_minerals`, `evt_sa_lithium_refining_pact_2031`):** Grounded in USGS reserve distributions, direct lithium extraction (DLE) water-reinjection curves, and US/EU/China cathode-chain competition across Chile, Argentina, and Bolivia.
- **Austral Green Hydrogen (`evt_sa_patagonia_green_hydrogen_2038`):** High-capacity-factor wind resources in Magallanes, Tierra del Fuego, and Uruguay supporting green ammonia bunkering along `chokepoint:magellan_drake_passage`.
- **Amazon Hydrological Tipping Point (`sit_sa_amazon_climate_tipping_point`, `evt_sa_amazon_savannization_alert_2048`):** Grounded in peer-reviewed Amazon moisture-recycling models and the August 8, 2023 Belem ACTO Summit baseline; models mega-drought shocks to Brazilian/Andean hydropower and global soybean supply (`CHN`–`BRA`).

### Era 6: `endless_horizon` (2101+) — Projected
- **Atacama-Altiplano Orbital Solar Downlink (`evt_sa_andean_orbital_solar_2115`):** Uses Earth's clearest high-altitude skies to synchronize space-based solar receivers with continental ultra-high-voltage DC (UHVDC) trunklines.
- **South Atlantic & Cryosphere Stewardship Charter (`evt_sa_south_atlantic_biosphere_charter_2140`):** Post-2100 multilateral governance of the Drake Passage, oceanic carbon sanctuaries, and Antarctic ice-shelf monitoring anchored from Montevideo, Punta Arenas, and Ushuaia.

---

## 4. Dynamic Situations & Multi-Step Event Chains

### Dynamic Situations (`regional_situations_americas_south.ron` — 6 Situations)
1. `sit_sa_chaco_southern_cone_rivalries` (`industrial_empires`, `total_war`) — Border wars, naval parity, and Chaco arbitration.
2. `sit_sa_condor_debt_crisis` (`cold_war`) — Authoritarian coordination, 1980s debt stress, and democratic return.
3. `sit_sa_mercosur_andean_integration` (`cold_war`, `modern_era`) — Competing regional blocs, Chancay logistics, and EU-Mercosur trade.
4. `sit_sa_venezuela_collapse_essequibo` (`modern_era`) — Petrostate collapse, regional migration corridors, and Guiana offshore oil flashpoints.
5. `sit_sa_lithium_triangle_green_minerals` (`near_future`, `Projected`) — Critical mineral refining sovereignty vs. aquifer depletion.
6. `sit_sa_amazon_climate_tipping_point` (`near_future`, `endless_horizon`, `Projected`) — Flying-river hydrological resilience vs. southern basin savannization.

### Multi-Step `ScheduleEvent` Chains (3 Chains · 4 Follow-up Links)
- **Chain 1 (`total_war`):** `evt_sa_chaco_pitiantuta_1932` → `evt_sa_chaco_buenos_aires_peace_1938`
- **Chain 2 (`cold_war`):** `evt_sa_condor_santiago_1975` → `evt_sa_falklands_malvinas_1982`
- **Chain 3 (`modern_era`):** `evt_sa_liza_oil_discovery_2015` → `evt_sa_essequibo_referendum_2023` → `evt_sa_argyle_deescalation_2023`
- **Decoupled `near_future` Climate Trigger:** `evt_sa_amazon_savannization_alert_2048` triggers independently via its `2048-09-12` date threshold and `sit_sa_amazon_climate_tipping_point` milestone 1 rather than chaining off `evt_sa_lithium_refining_pact_2031`.

---

## 5. Geopolitical Graph Architecture (`edges_americas_south.ron` — 63 Edges)

- **Rivalries & Territorial Disputes (11 edges):** `ARG`–`GBR` (Falklands/Malvinas), `BOL`–`CHL` (Pacific access), `CHL`–`PER` (Tacna-Arica), `BOL`–`PRY` (Chaco), `ECU`–`PER` (Rio/Cenepa), `COL`–`PER` (Leticia), `VEN`–`GUY` (Essequibo), `COL`–`VEN` (border rivalry), `ARG`–`CHL` (Beagle/Andes), `BRA`–`ARG` (historical rivalry transitioning to `DiplomaticAlignment` in `modern_era`), `SUR`–`GUY` (Tigri).
- **Institutional Memberships & Axes (22 edges):** `org:mercosur` (`BRA`, `ARG`, `URY`, `PRY`, `BOL`), `org:pacific_alliance` (`CHL`, `COL`, `PER`), `org:brics` (`BRA`), `org:opec` (`VEN`), `org:caricom` (`GUY`, `SUR`), `org:commonwealth` (`GUY`), `org:apec` (`CHL`, `PER`), `org:oas` (`BRA`, `COL`), `org:celac` (`BRA`, `VEN`), `org:un` (`BRA`, `ARG`), plus `BRA`–`ARG` Mercosur axis.
- **Intra-Regional Energy, Finance, Migration & Infrastructure (10 edges):** `BRA`–`PRY` Itaipu power & infrastructure, `BRA`–`BOL` GASBOL, `ARG`–`BOL` reversed northern gas trunklines, `URY`–`ARG` financial exposure, `VEN`→`COL` and `VEN`→`PER` migration corridors, `COL`→`ECU` cross-border security spillover, `BRA`–`PER` bi-oceanic corridor, `ARG`–`CHL` Andean passes.
- **Chokepoint Control & Exposure (8 edges):** `CHL` and `ARG` control and direct maritime exposure on `chokepoint:magellan_drake_passage`; `CHL`, `PER`, `ECU`, and `COL` exposure to `chokepoint:panama_canal`.
- **Global & Hemispheric Linkages (12 edges):** `CHN` food/critical-mineral dependency on `BRA`, `CHL`, and `PER`; `USA` security supply to `COL`, sanctions on `VEN`, energy ties to `GUY`, and projected lithium ties to `ARG`; `FRA` Block 58 energy link to `SUR` and `SUR`–`NLD` historical tie; `BRA`–`MEX` and `COL`–`MEX` Latin American manufacturing/trade bridges; projected `org:eu`–`org:mercosur` trade partnership.

---

## 6. Kuro-AI & Simulation Hooks

- **Mexico MVP (`v0.1`) → `v0.2` Off-Map Bridge:** In `v0.2`, `country:BRA` anchors `offmap_latam` as a `V02OffMapPower`, exporting agricultural/industrial inputs and mediating hemispheric trade via `BRA`–`MEX` and `COL`–`MEX` edges.
- **Chokepoint Ripple Integration:** Disruptions to `chokepoint:panama_canal` propagate immediately to `CHL`, `PER`, `ECU`, and `COL` via `ChokepointExposure` edges, increasing the utility of the `dec_sa_chancay_bioceanic_rail` decision and rerouting cargo toward `chokepoint:magellan_drake_passage`.
- **Supply-Shock Propagation:** Amazon drought shocks (`evt_sa_amazon_savannization_alert_2048`) and Lithium Triangle policy shifts propagate backwards along `FoodDependency` (`CHN` → `BRA`) and `CriticalMineralDependency` (`CHN` → `CHL`/`PER`, `USA` → `ARG`) edges using fixed-point basis-point decay rules (`SCHEMA_SPEC.md` §6–7).
