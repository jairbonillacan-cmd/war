# South & Southeast Asia Historical and Geopolitical Dossier (`1900–2100+`)

- **Shard / Region Key:** `south_se_asia`
- **Assigned Countries:** 19 sovereign actors (`AFG`, `BGD`, `BRN`, `BTN`, `IDN`, `IND`, `KHM`, `LAO`, `LKA`, `MDV`, `MMR`, `MYS`, `NPL`, `PAK`, `PHL`, `SGP`, `THA`, `TLS`, `VNM`)
- **Off-Map Promotion Anchor (`v0.2`):** `country:IND` (`V02OffMapPower`, group `offmap_eurasia_asia`); remaining 18 actors promote directly to `V10WorldOnMap` (`offmap_eurasia_asia`, with global maritime/financial nodes `SGP` and `MDV` mapped to `offmap_global_markets`)
- **Schema Compliance:** `schema_version: 1`, integer basis points (`0..=10000` / `-10000..=10000`), 100% bilingual EN/ES localization parity, strict temporal separation between `VerifiedHistorical` (`1900–2025`) and `Projected` (`2026–2100+`)

---

## 1. Strategic Geography and Chokepoint Architecture

South and Southeast Asia span the world's highest continental water tower (the Hindu Kush–Himalaya–Tibetan Plateau) and its busiest maritime highway (the Indian Ocean through the Strait of Malacca, Sunda, Lombok, and the South China Sea). More than 2.6 billion people and over one-third of global seaborne commerce pass through or depend upon this theater.

```mermaid
flowchart LR
    HORMUZ["chokepoint:strait_of_hormuz"] --> IND["country:IND\n(Andaman & Nicobar)"]
    HORMUZ --> PAK["country:PAK\n(Gwadar / CPEC)"]
    PAK --- CHN["country:CHN"]
    IND <-->|"Rivalry / LoC / Indus"| PAK
    IND <-->|"LAC / Brahmaputra"| CHN
    IND --> MALACCA["chokepoint:strait_of_malacca"]
    SGP["country:SGP"] --> MALACCA
    MYS["country:MYS"] --> MALACCA
    IDN["country:IDN"] --> MALACCA
    IDN --> LOMBOK["chokepoint:lombok_sunda_straits"]
    MALACCA --> SCS["South China Sea Seam\nPHL · VNM · MYS · BRN · IDN"]
    SCS <-->|"UNCLOS / Nine-Dash Line"| CHN
    PHL["country:PHL"] <-->|"1951 MDT / EDCA"| USA["country:USA"]
```

### Core Structural Axes
1. **Himalayan Watershed and Nuclear Dyad:** The Indus, Ganges, Brahmaputra, and Mekong river systems originate on the Tibetan Plateau and Hindu Kush, tying hydrological security directly to border deterrence among `IND`, `PAK`, `BGD`, `NPL`, `BTN`, `AFG`, and `CHN`.
2. **Malacca and Archipelagic Bypass Seam:** `SGP`, `MYS`, and `IDN` govern the Strait of Malacca while `IND`'s Andaman and Nicobar Command overlooks its western Six Degree Channel approach. `IDN` exclusively governs the deep-draft `chokepoint:lombok_sunda_straits` bypass; `THA` intermittently explores a southern Kra Landbridge alternative.
3. **ASEAN Centrality vs. Great-Power Pull:** Expanded to all eleven Southeast Asian states with Timor-Leste's admission on 26 October 2025, `org:asean` preserves consensus neutrality (`NonAlignedHedger` / `PragmaticBalancer`) despite sharp divergence between US treaty allies (`PHL`, `THA`), China-linked mainland economies (`KHM`, `LAO`, `MMR`), and trade/semiconductor hubs (`SGP`, `MYS`, `VNM`, `IDN`).
4. **Multi-Aligned Subcontinental Power:** `IND` simultaneously anchors `org:quad` (maritime Indo-Pacific deterrence), `org:brics` (Global South finance, joined by `IDN` on `2025-01-06`), `org:sco` (joined alongside `PAK` on 9 June 2017), and `org:commonwealth`.

---

## 2. Historical Chronology (`1900–2025`, `VerifiedHistorical`)

### 2.1 Industrial Empires (`1900–1918`)
- **Insular and Imperial Consolidation:** US President Theodore Roosevelt proclaimed the formal end of the Philippine-American War on `1902-07-04`, establishing civil colonial governance in Manila while provincial insurgency persisted.
- **Partition of Bengal and Swadeshi Awakening:** Viceroy Lord Curzon partitioned the Bengal Presidency on `1905-10-16`, sparking mass Swadeshi boycotts and modern Indian nationalism. Sustained agitation forced King George V at the Delhi Durbar (`1911-12-12`) to annul the partition and shift the imperial capital from Calcutta to Delhi.
- **Siamese Buffer Diplomacy:** Under the Anglo-Siamese Treaty (`1909-03-10`), Siam ceded suzerainty over Kedah, Kelantan, Perlis, and Terengganu to Britain, preserving independence as the sole uncolonized state in Southeast Asia.
- **WWI Wartime Strain:** Over one million Indian soldiers served across imperial theaters; the Singapore Mutiny (`1915-02-15`) exposed anti-colonial fractures inside garrison ranks.

### 2.2 Total War and Colonial Collapse (`1919–1945`)
- **Amritsar and Afghan Sovereignty:** The Jallianwala Bagh massacre (`1919-04-13`) radicalized Indian mass politics. Weeks later (`1919-05-06`), Emir Amanullah Khan launched the Third Anglo-Afghan War; the Treaty of Rawalpindi (`1919-08-08`) recognized full Afghan foreign-policy independence while reaffirming the Durand Line.
- **Mass Civil Disobedience and Siamese Constitutionalism:** Mahatma Gandhi's Salt March (`1930-03-12` to `1930-04-06`) mobilized the subcontinent; on `1932-06-24`, the Khana Ratsadon ended Siam's absolute monarchy without bloodshed.
- **Shattering of European Empire:** Lt. Gen. Arthur Percival surrendered Singapore to Japanese Gen. Tomoyuki Yamashita on `1942-02-15`, ending the myth of European military invincibility in Asia. Congress passed the Quit India resolution on `1942-08-08`. Two days after Japan's surrender, Sukarno and Mohammad Hatta proclaimed Indonesian independence in Jakarta on `1945-08-17`.

### 2.3 Cold War Decolonization, Partition, and Regionalism (`1946–1991`)
- **Partition and the Kashmir Fault Line:** Following US recognition of Philippine independence (`1946-07-04`), British India dissolved into Pakistan (`1947-08-14`) and India (`1947-08-15`), displacing 10–20 million people. Tribal irregulars entered Jammu and Kashmir on `1947-10-22`; Maharaja Hari Singh signed the Instrument of Accession on `1947-10-26`, initiating the First Kashmir War until the `1949-01-01` UN ceasefire line.
- **Himalayan Treaties and Indus Water Sharing:** India signed Friendship Treaties with Bhutan (`1949-08-08`, updated `2007-02-08`) and Nepal (`1950-07-31`), and concluded the World Bank-brokered Indus Waters Treaty with Pakistan in Karachi (`1960-09-19`). The Sino-Indian War (`1962-10-20` to `1962-11-21`) shattered non-aligned assumptions and cemented Beijing–Islamabad alignment.
- **Indochina Wars and ASEAN Creation:** Viet Minh victory at Dien Bien Phu (`1954-05-07`) and the Geneva Accords (`1954-07-21`) divided Vietnam; the Bandung Conference (`1955-04-18` to `1955-04-24`) birthed Afro-Asian non-alignment. After Singapore separated from Malaysia (`1965-08-09`), Indonesia, Malaysia, the Philippines, Singapore, and Thailand founded ASEAN via the Bangkok Declaration (`1967-08-08`).
- **1971 Bangladesh Liberation and Indochina Upheaval:** Following Operation Searchlight and Bangladesh's declaration of independence (`1971-03-26`), Indian intervention forced 93,000 Pakistani personnel to surrender in Dhaka on `1971-12-16`. India conducted its Smiling Buddha nuclear test on `1974-05-18`. In April 1975 Phnom Penh (`1975-04-17`) and Saigon (`1975-04-30`) fell; Vietnam's intervention in Cambodia (`1978-12-25`) triggered the Sino-Vietnamese War (`1979-02-17`).
- **Afghan Jihad and Market Pivots:** Soviet troops intervened in Kabul on `1979-12-24`, drawing US, Pakistani, and Gulf support for the mujahideen until the Geneva Accords (`1988-04-14`) and final Soviet withdrawal (`1989-02-15`). Vietnam launched Doi Moi reforms (December 1986), India dismantled the Licence Raj (`1991-07-24`), and the Paris Peace Agreements (`1991-10-23`) settled Cambodia's conflict.

### 2.4 Modern Era (`1992–2025`)
- **ASEAN Enlargement and Financial Shock:** Brunei (`1984-01-07`), Vietnam (`1995-07-28`), Laos and Myanmar (`1997-07-23`), and Cambodia (`1999-04-30`) expanded ASEAN to ten members; Thailand's float of the baht (`1997-07-02`) triggered the Asian Financial Crisis and ended Suharto's New Order in Indonesia. Timor-Leste voted for independence (`1999-08-30`), became sovereign on `2002-05-20`, and was formally admitted as ASEAN's 11th member on `2025-10-26`.
- **Overt Nuclearization and Himalayan Friction:** India's Pokhran-II tests (`1998-05-11/13`) and Pakistan's Chagai-I response (`1998-05-28`) preceded the high-altitude Kargil War (ended `1999-07-26`). Nepal abolished its monarchy on `2008-05-28`; Sri Lanka defeated the LTTE on `2009-05-18`. China launched CPEC in Islamabad (`2015-04-20`), leased Sri Lanka's Hambantota Port for 99 years (December 2017), and clashed fatally with India in Ladakh's Galwan Valley (`2020-06-15`).
- **Catastrophe, Coups, Defaults, and Maritime Disputes:** The `2004-12-26` Indian Ocean tsunami killed roughly 230,000 people and catalyzed the Aceh Helsinki peace MoU (`2005-08-15`). On `2016-07-12`, an UNCLOS tribunal invalidated China's nine-dash line in *Philippines v. China*. US forces invaded Afghanistan (`2001-10-07`) and departed before the Taliban recaptured Kabul (`2021-08-15`). Myanmar's military staged a coup on `2021-02-01`; Sri Lanka defaulted on external debt (`2022-04-12`); student protests ousted Bangladesh's Sheikh Hasina (`2024-08-05`, interim adviser Muhammad Yunus sworn in `2024-08-08`).
- **2025 Inflection Points:** Indonesia joined BRICS as a full member on `2025-01-06`. After the `2025-04-22` Pahalgam massacre, India placed the 1960 Indus Waters Treaty in abeyance (`2025-04-23`) and executed Operation Sindoor strikes (`2025-05-07`) ahead of a `2025-05-10` DGMO ceasefire. On `2025-07-19`, Chinese Premier Li Qiang inaugurated construction of the massive lower Yarlung Tsangpo hydropower cascade near Medog/Nyingchi, raising transboundary water security to a tier-one strategic fault line.

---

## 3. Projected Strategic Horizons (`2026–2100+`, `Projected`)

All content dated `>= 2026` in `data/lore/**` is strictly tagged `historical_status: Projected` and models structurally grounded trends:

1. **Himalayan Water Stress & Glacier Depletion (`sit_sse_himalayan_water`):** Impoundment of the Yarlung Tsangpo cascade meets the unresolved Indus Waters Treaty abeyance and progressive Hindu Kush–Himalaya glacier retreat, forcing choices between counter-reservoirs (Upper Siang), canal brinkmanship, and Pan-Himalayan telemetry treaties.
2. **Bay of Bengal & Coral Atoll Climate Adaptation:** Compound cyclones and storm-surge salinization across the Ganges-Brahmaputra delta (`BGD`, `IND`, `MMR`) alongside existential sea-level pressure on `MDV` and `LKA` accelerate elevated reef engineering and managed regional climate migration compacts.
3. **Malacca Bypass & Archipelagic Competition (`sit_sse_scs_malacca`):** Insurance freezes or grey-zone collisions in the Strait of Malacca amplify `IDN`'s deep-draft Lombok/Sunda bypass role, `IND`'s Andaman naval gatekeeping, `PHL`'s EDCA deterrence, and `THA`'s proposed Kra Landbridge corridor.
4. **Indian Ocean Multipolarity & Manufacturing Shift (`sit_sse_indian_ocean_multipolar`):** India's industrial scale, Vietnam and Malaysia's semiconductor/electronics corridors, Indonesia's battery-mineral downstreaming, and Singapore's autonomous maritime finance shift the global economic center of gravity into the Indian Ocean rim—extending past `2100` (`endless_horizon`) into equatorial ocean-platform orbital launch consortia and continent-scale monsoon water authorities.

---

## 4. Complete 19-Country Geopolitical Registry

| ISO-A3 | `world_key` | Tier (`v0.2` / `v1.0`) | Off-Map Group | AI Posture | Base Power (`bp`) | Strategic Role |
| :--- | :--- | :--- | :--- | :--- | ---: | :--- |
| `IND` | `country_india` | `V02OffMapPower` | `offmap_eurasia_asia` | `RegionalHegemon` | 9100 | Subcontinental great power; nuclear triad; Quad/BRICS/SCO balancer; Malacca western approach |
| `IDN` | `country_indonesia` | `V10WorldOnMap` | `offmap_eurasia_asia` | `NonAlignedHedger` | 7600 | Archipelagic ASEAN anchor; Malacca/Sunda/Lombok guardian; nickel refining & BRICS (2025) |
| `PAK` | `country_pakistan` | `V10WorldOnMap` | `offmap_eurasia_asia` | `FrontlineDefender` | 6900 | Nuclear Indus Basin power; CPEC/Gwadar corridor; Kashmir deterrence & Gulf finance |
| `VNM` | `country_vietnam` | `V10WorldOnMap` | `offmap_eurasia_asia` | `PragmaticBalancer` | 6500 | Electronics manufacturing engine; bamboo diplomacy; South China Sea claimant |
| `SGP` | `country_singapore` | `V10WorldOnMap` | `offmap_global_markets` | `MercantileTrader` | 6400 | Global container transshipment & finance hub; Malacca eastern throat; NEWater resilience |
| `THA` | `country_thailand` | `V10WorldOnMap` | `offmap_eurasia_asia` | `PragmaticBalancer` | 5900 | Mainland ASEAN industrial core; US treaty ally & China investor hub; Kra Isthmus |
| `MYS` | `country_malaysia` | `V10WorldOnMap` | `offmap_eurasia_asia` | `MercantileTrader` | 5800 | Malacca littoral guardian; Penang OSAT semiconductor hub; LNG & SCS hedger |
| `PHL` | `country_philippines` | `V10WorldOnMap` | `offmap_eurasia_asia` | `FrontlineDefender` | 5400 | First Island Chain US treaty ally; 2016 UNCLOS standard-bearer; EDCA frontline |
| `BGD` | `country_bangladesh` | `V10WorldOnMap` | `offmap_eurasia_asia` | `MercantileTrader` | 4700 | Apparel manufacturing giant; Ganges-Brahmaputra delta climate & river frontline |
| `MMR` | `country_myanmar` | `V10WorldOnMap` | `offmap_eurasia_asia` | `FortressIsolationist` | 4100 | Kyaukpyu Bay of Bengal pipeline corridor; rare earths; post-2021 civil war seam |
| `LKA` | `country_sri_lanka` | `V10WorldOnMap` | `offmap_eurasia_asia` | `PragmaticBalancer` | 3600 | Colombo east-west transshipment hub; post-2022 default balancing between `IND` & `CHN` |
| `KHM` | `country_cambodia` | `V10WorldOnMap` | `offmap_eurasia_asia` | `PragmaticBalancer` | 3100 | Lower Mekong kingdom; Ream naval & BRI alignment inside ASEAN |
| `AFG` | `country_afghanistan` | `V10WorldOnMap` | `offmap_eurasia_asia` | `FragileSurvivor` | 2900 | Hindu Kush crossroads; Durand Line friction; post-2021 Emirate & mineral frontier |
| `NPL` | `country_nepal` | `V10WorldOnMap` | `offmap_eurasia_asia` | `NonAlignedHedger` | 2800 | Himalayan watershed republic; 1950 open Indian border & trans-Himalayan hedging |
| `BRN` | `country_brunei` | `V10WorldOnMap` | `offmap_eurasia_asia` | `ResourceRentier` | 2400 | Borneo LNG exporter; ASEAN & Commonwealth member facing South China Sea |
| `LAO` | `country_laos` | `V10WorldOnMap` | `offmap_eurasia_asia` | `FragileSurvivor` | 2400 | Landlocked Mekong hydropower hub; Boten-Vientiane rail & debt exposure |
| `BTN` | `country_bhutan` | `V10WorldOnMap` | `offmap_eurasia_asia` | `NonAlignedHedger` | 1900 | Carbon-negative Himalayan hydro exporter; 1949/2007 India treaty & Doklam seam |
| `MDV` | `country_maldives` | `V10WorldOnMap` | `offmap_global_markets` | `FragileSurvivor` | 1800 | Central Indian Ocean coral atoll state; climate-adaptation & maritime watchpoint |
| `TLS` | `country_timor_leste` | `V10WorldOnMap` | `offmap_eurasia_asia` | `ResourceRentier` | 1700 | Youngest Southeast Asian state; 11th ASEAN member (`2025-10-26`); Timor Sea gas |

---

## 5. Lore Dataset Coverage Summary

| Artifact File | Count | Scope & Key Highlights |
| :--- | ---: | :--- |
| `data/lore/situations/regional_situations_south_se_asia.ron` | 6 | Partition & Kashmir Flashpoint; Indochina & ASEAN Formation; Afghan Graveyard; SCS & Malacca Competition; Projected Himalayan Water Stress; Projected Indian Ocean Multipolarity |
| `data/lore/events/south_se_asia.ron` | 48 | All 6 eras (`4` Industrial Empires, `7` Total War, `15` Cold War, `15` Modern Era, `5` Near Future, `2` Endless Horizon — covering all 8 categories and 19 `ScheduleEvent` links across 8 multi-step chains) |
| `data/lore/decisions/south_se_asia_decisions.ron` | 14 | 1991 Reforms, Andaman Command, CPEC/Gwadar, Nickel Downstreaming, NEWater, EDCA, Doi Moi, Timor ASEAN Admission, Mekong Compact, Himalayan Hydro Grid, plus 4 Projected (`2035–2045`) megaprojects |
| `data/lore/news/south_se_asia_news.ron` | 25 | Breaking Flash/Urgent/Bulletin/Feature dispatches linked to verified historical events (`1905–2025`) and projected crises (`2034–2115`) |
| `data/lore/graph/nodes_countries_south_se_asia.ron` | 19 | Exact 100% ISO-A3 coverage with 6-era `EraSnapshot` progressions for every nation |
| `data/lore/graph/edges_south_se_asia.ron` | 88 | All 11 ASEAN memberships, Quad/BRICS/SCO/Commonwealth/UN/APEC ties, Malacca/Lombok/Hormuz/Taiwan/Bab el-Mandeb chokepoints, rivalries, arms, trade, energy, mineral, migration, and finance corridors |
| `data/lore/localization/{en,es}/south_se_asia.ron` | 463 / 463 | Complete English and natural Spanish strings covering 100% of referenced `*_key` entries with zero orphans |
