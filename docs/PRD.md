# PRD — Product Requirements Document (v3.1 — Lean MVP Definitivo)
## Total Horizon — Base Sólida Jugable (México) → Expansión Progresiva 1900–2100+

| Campo | Valor |
| :--- | :--- |
| **Nombre del Juego** | **Total Horizon** |
| **Desarrolladora** | **Devand** |
| **Motor** | **Kuro Engine** (`crates/kuro-*` en Rust DOD/SoA + Cliente Godot 4.6/4.7 3D/2D vía `KuroBridge`) |
| **Repositorio** | [`war`](https://github.com/jairbonillacan-cmd/war) (GitHub público) |
| **Versión del PRD** | `3.1` (**Lean MVP Definitivo**, integrado con las 15 referencias técnicas de [09-analisis-referencias-y-mejoras-kuro.md](09-analisis-referencias-y-mejoras-kuro.md)) |
| **Equipo objetivo** | 1 Desarrollador (**Devand**) + Asistentes de IA |
| **Horizonte del MVP `v0.1`** | **~10–12 semanas** (5 Fases · 22 Tareas atómicas pulibles una por una en [PLAN-FASES-Y-TAREAS.md](PLAN-FASES-Y-TAREAS.md)) |
| **Visión Final del Juego** | **1900 – 2100+** extensible indefinidamente, escalable de México al Mapa Mundial sin reescribir **Kuro Engine** |

---

## 1. Filosofía del Producto: Ritmo Ágil + Profundidad Militar + Cero *Bloat*

Combinamos lo mejor comprobado de la industria evitando explícitamente los errores que hunden proyectos indie y juegos AAA del género:
- **De HOI4 y *Old World Blues* (México):** Frentes tácticos, bolsas, producción militar con eficiencia, diseño de armamento y **facciones regionales de México con identidad propia** (pocos Cuerpos pero memorables, ritmo ágil).
- **De *Europa Universalis V*:** Mapa híbrido 3D ↔ 2D, jerarquía limpia (`Localización → Estado → Macrorregión → Nación`), impasables coloreables y **auto-captura de Estado al tomar su Capital Estatal**.
- **De *Age of History 3*, *Civilization* y *Panzer Corps*:** Interfaz limpia sin "fatiga de menús", **vista previa cristalina de combate antes de atacar**, ritmo rápido y comprensión en < 10 minutos — pero **evitando** el defecto de *AoH3* (países sin alma) mediante rasgos regionales y eventos de México.
- **De *Project Alice*, *OpenVic*, *Imperator/Intel*, *Vic3 DD #76* y *Factorio*:** Motor nativo SoA en Rust + Godot 4 GDExtension, *sleep states*, modificadores cacheados con *dirty flags*, indirección GPU en 2 texturas, determinismo multi-núcleo (`1==2==4==8`) y consola debug `F1` estilo Jomini.
- **Qué rechazamos explícitamente:** El *bloat* de scripts/microeconomía de *Millennium Dawn*, el *division spam* de HOI4 y la microgestión quincenal de agentes de *Terra Invicta*.

---

## 2. Presupuesto Exacto de Contenido del Lean MVP `v0.1`

Para que el alcance sea 100% medible y cero ambiguo, **Total Horizon `v0.1`** contiene exactamente:

| Elemento | Cantidad Exacta en `v0.1` | Expansión Modular Posterior |
| :--- | :---: | :--- |
| **Mapa** | `1` Mapa de México: **32 Estados**, **~80 Localizaciones tácticas**, **~4 Impasables** (Sierra Madre) | `v0.2`: ~195 locs + 30 zonas marítimas · `v1.0`: Mundo (~15k locs) |
| **Escenario jugable** | `1` Escenario pulido: ***México Fragmentado (8 Bloques Regionales con rasgo propio)*** | `v0.2`: *México Unido*, *Revolución 1910*, *32 Estados* |
| **Modos de Mapa** | `3` (*Político, Terreno, Suministro*) | `v0.2`: `6` (+ *Control, Economía, Población*) |
| **Dominio Militar** | `1` (*Guerra Terrestre* pulida al 100%) | `v0.3`: + *Aéreo* y *Naval Costero* · `v1.0`: *Nuclear/Ciber/Órbita* |
| **Familias de Armamento** | `3` (*Infantería, Artillería, Blindados*) + Diseñador de `3` ejes | `v0.2`: + Módulos y 4 Doctrinas · `v0.3`: `6` familias |
| **Recursos / Edificios / Leyes** | `3` Recursos · `4` Edificios · `3` Leyes Nacionales | `v0.2`: `6` Recursos · `10` Edificios · `6` Leyes · `5` Bloques · `4` Ministros |
| **Árbol Tecnológico** | `3` Ramas × `3` Generaciones + `1` Nodo Repetible `2100+` (**10 nodos totales**) | `v0.2`: `6` Ramas completas `1900–2100` · `v1.0+`: `EraPacks 2100→∞` |
| **Política Internacional** | Diplomacia en mapa + `1` **Mercado Internacional** (`OffMap`) | `v0.2`: `5` Potencias Externas (*EE.UU., Europa, Asia, LatAm, ONU*) |
| **Eventos de México** | **`18` Eventos curados** (`6` categorías × `3` eventos, incl. `3` cadenas de 2 pasos) | `v0.2`: `80–120` eventos + Fluent `.ftl` + Luau opcional |
| **Pestañas UI / Saves** | `4` Pestañas limpias + Consola Debug `F1` + `.kurosave` atómico | `v0.2/v0.3`: `6` Pestañas + Tooltips bloqueables + Audio + *Timelapse* |

---

## 3. Bucle Jugable Central del MVP `v0.1`

```mermaid
flowchart LR
    DEV["1. Administrar País\n(32 Estados · 4 Edificios\n3 Leyes · 3 Recursos)"] --> ARM["2. Investigar y Armar\n(10 Techs · 3 Familias\nDiseñador 3 Ejes · Fábricas)"]
    ARM --> DIPLO["3. Diplomacia y Eventos\n(Alianzas · Mercado Externo\n18 Eventos de México)"]
    DIPLO --> WAR["4. Guerra Terrestre\n(Cuerpos · Preview Combate\nLogística · Auto-Captura EU5)"]
    WAR --> PEACE["5. Paz e Integración\n(Anexar Estados · Subir Control\nPreparar Siguiente Ofensiva)"]
    PEACE --> DEV
```

---

## 4. Diseño del Mapa y los 8 Bloques Regionales de México (`v0.1`)

### 4.1 Jerarquía EU5 Simplificada y Generación Orgánica
- **4 Niveles:** `~80 Localizaciones tácticas` → `32 Estados (Provincias)` → `8 Macrorregiones` → `Nación`.
- **Generación Limpia (*Red Blob Games*):** `tools/map-compiler` parte de los **32 polígonos estatales reales del INEGI** y subdivide cada Estado mediante **Voronoi sembrado en ciudades/capitales reales + 1–2 pasadas de *Lloyd Relaxation*** recortado al límite estatal y respetando crestas impasables de la Sierra Madre desde INEGI CEM / SRTM. Cero municipios diminutos deformes, grafo CSR + polilíneas de frontera automáticas.
- **Regla EU5 de Auto-Captura por Capital Estatal:** Conquistar la Capital de un Estado sin fortificaciones activas captura automáticamente sus localizaciones vacías restantes en **10 días**.

### 4.2 Identidad Única de los 8 Bloques Regionales (*Lección Old World Blues vs. AoH3*)
Cada bloque del escenario principal tiene un **rasgo de identidad nacional en `.ron`** (0 código extra: usa `NationModifiers` cacheados) para que jugar con cada región se sienta distinto desde el minuto 1:

| # | Bloque Regional (`v0.1`) | Estados incluidos | Locs aprox. | Identidad Estratégica y Rasgo Inicial (`.ron`) |
| :-: | :--- | :--- | :-: | :--- |
| **1** | **Noreste** (*Monterrey*) | Nuevo León, Tamaulipas | ~5 | Potencia siderúrgica compacta · **`+15%` producción de armas y fábricas militares**. |
| **2** | **Altiplano Central** (*CDMX*) | CDMX, Edomex, Puebla, Hidalgo, Morelos, Tlaxcala | ~10 | Mayor población y ciencia · **`+20%` velocidad de I+D y `+10%` manpower**. |
| **3** | **Golfo y Sur** (*Veracruz*) | Veracruz, Tabasco, Oaxaca, Guerrero, Chiapas | ~15 | Riqueza energética y terreno defensivo · **`+20%` Material Industrial y `+10%` defensa en selva/montaña**. |
| **4** | **Norte** (*Chihuahua*) | Chihuahua, Coahuila, Durango, Zacatecas | ~13 | Espacios abiertos, acero y ferrocarril · **`+15%` velocidad de Cuerpos/Blindados en llanura**. |
| **5** | **Occidente** (*Guadalajara*) | Jalisco, Nayarit, Colima, Michoacán | ~9 | Industria equilibrada y expansión rápida · **`+15%` velocidad de construcción civil/militar**. |
| **6** | **Bajío** (*Querétaro/León*) | Guanajuato, Querétaro, Aguascalientes, SLP | ~7 | Corazón manufacturero central · **`+15%` eficiencia inicial de líneas de producción y logística**. |
| **7** | **Noroeste** (*Hermosillo/Tijuana*) | BC, BCS, Sonora, Sinaloa | ~11 | Comercio fronterizo y maniobra · **`-15%` precios en el Mercado Internacional y `+10%` alcance logístico**. |
| **8** | **Península de Yucatán** (*Mérida*) | Campeche, Yucatán, Quintana Roo | ~8 | Alta cohesión y economía estable · **`+15%` ganancia de Estabilidad/Control y `+10%` ingresos fiscales**. |

---

## 5. Requisitos Funcionales del Lean MVP `v0.1` (`FR-01` a `FR-08`)

### `FR-01` — Mapa Híbrido 3D/2D Base de México (Godot 4 + Indirección GPU Imperator/Intel)
- Escena `Node3D` en Godot 4 con relieve 3D suave (`heightmap` real INEGI/CEM) que se aplana progresivamente a mapa 2D cartográfico (`zoom_progress: 0 → 1`).
- **Indirección GPU en 2 texturas** ([ADR-004](adr/ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md)): `map_ids.r16ui` (`Nearest`) → `Color LUT` dinámica de 3 filas (*Color Primario dueño*, *Color Secundario ocupación*, *Flags de borde/resaltado*) + **SDF de fronteras precalculado** (`fwidth()`).
- **Picking O(1) en Rust** (`KuroBridge::pick_location_at_uv`, patrón *OpenVic*) + *raymarch* sobre heightmap en vista 3D inclinada.
- **3 Modos de Mapa instantáneos (Teclas `1`, `2`, `3`):** `1. Político`, `2. Terreno`, `3. Suministro`.
- **Etiquetas de Facción Cacheadas (lección Vic3 DD #76):** Las posiciones de texto en el mapa solo se recalculan cuando cambia la propiedad territorial (`labels_version`), jamás cada frame.

### `FR-02` — Guerra Terrestre Pulida, Vista Previa de Combate y Logística
- **Cuerpos Operacionales (`CorpsId`):** 3 tipos de brigadas (`Infantería`, `Artillería`, `Blindada`), de 3 a 5 brigadas por Cuerpo (~4–18 Cuerpos por bloque regional).
- **Vista Previa de Combate al Pasar el Cursor (*Lección Panzer Corps*):** Con uno o más Cuerpos seleccionados, al pasar el ratón sobre un enemigo adyacente aparece un indicador compacto limpio (`Ventaja / Reñido / Desventaja`) listando los 3 modificadores principales antes de ordenar el ataque.
- **Combate Transparente (Tarjeta de Batalla):**
  - *Terreno:* Llanura `0%`, Colina `-15%`, Bosque/Selva `-25%`, Urbano `-30%`, Montaña `-40%`.
  - *Atrincheramiento:* `+2.5%/día` quieto hasta `+25%` defensa. *Fortificación:* `+15%/nivel` (1–3). *Flanqueo:* `+15%` por dirección extra.
  - *Suministro:* Desde Capital o nodo conectado (escalado por Infraestructura). `< 50%` penaliza combate hasta `-50%`; `0%` (cortado) reduce organización diaria hasta **rendición por embolsamiento** (entregando `35%` del armamento al vencedor).
- **Control Directo + Frente Asistido:** Clic derecho para mover/atacar (`Shift` encadena) o asignar Cuerpos a una frontera enemiga en postura `Defender` / `Atacar`, con cinta visual clara de frontera en guerra.

### `FR-03` — Desarrollo Armamentístico y Producción Base
- **3 Familias Terrestres** en `.ron`: `Infantry`, `Artillery`, `Armor`.
- **Diseñador Simple de 3 Ejes:** Al investigar una generación tecnológica creas tu **Modelo Nacional con nombre propio** (ej. *"Tanque Jaguar Mk.I"*, *"Fusil Mondragón-36"*) repartiendo Puntos de Diseño en: `Ataque`, `Defensa/Blindaje` y `Producción en Masa` (menor costo).
- **Líneas de Producción Militar:** Fábricas Militares asignadas a modelos con eficiencia progresiva (`40% → 100%` en 90 días), *stockpile* consolidado anti-bloat ([ADR-005](adr/ADR-005-guerra-cuerpos-y-desarrollo-armamentistico.md)) y refuerzo automático de tropas.

### `FR-04` — País, Construcción, Leyes y Tecnología Base
- **3 Recursos:** `Dinero`, `Material Industrial` y `Manpower`.
- **4 Edificios:** `Fábrica Civil`, `Fábrica Militar`, `Infraestructura/Ferrocarril` (nivel Estado) y `Fortificación` (nivel Localización).
- **3 Leyes Nacionales (1 clic con Poder Político):** `Impuestos` (Bajo/Normal/Alto), `Reclutamiento` (Voluntario/Obligatorio/Total) y `Economía` (Civil/Mixta/Guerra).
- **Control Territorial (`0–100%`):** Estados anexados inician al `30%` y convergen mensualmente a `100%` según Infraestructura y Estabilidad (modificando impuestos y manpower).
- **Árbol Tecnológico de 10 Nodos (`data/tech/*.ron`):** 3 ramas (*Infantería*, *Artillería y Blindados*, *Industria y Logística*) × 3 generaciones + **1 nodo repetible `repeatable: true`** (demuestra arquitectura `1900 → 2100+`).

### `FR-05` — Diplomacia Base y Mercado Internacional Simple
- **En Mapa:** Relaciones (`-100` a `+100`), `Alianza Militar`, `Declarar Guerra`, `Warscore (0–100%)`, capitulación automática al perder `>= 75%` de Capitales Estatales y **Tratado de Paz Simple** (anexar Estados ocupados o Paz Blanca).
- **Mercado Internacional Simple (`OffMap` base):** Comprar lotes de armas o Material Industrial pagando Dinero, o vender excedentes — mismo contrato `TerritoryPresence::OffMap` que en `v0.2` se expande a las 5 Potencias Externas ([ADR-007](adr/ADR-007-diplomacia-internacional-y-actores-externos-mvp.md)).

### `FR-06` — Motor de Eventos de México (`18` Eventos Curados en `v0.1`)
- Motor `.ron` + triggers compilados a Bytecode en `kuro-script`, con `cooldown_days`, cadenas `ScheduleEvent` y *Event Pacing Director* (promedio 1 evento cada 3–5 meses, cero spam).
- **`18` eventos iniciales de México** en `6` áreas (`3` por categoría, con `3` cadenas de 2 pasos):
  1. *Políticos (3):* Reforma Fiscal Regional, Pacto de Gobernadores, Crisis de Gabinete.
  2. *Militares y Armamento (3):* Prototipo de Arma Nacional *(cadena)*, Academia Militar, Lealtad de Mandos.
  3. *Económicos (3):* Auge Siderúrgico/Industrial, Descubrimiento Energético, Huelga Ferroviaria.
  4. *Desastres Naturales (3):* Sismo Mayor *(cadena de reconstrucción)*, Huracán en Costas, Sequía Regional.
  5. *Infraestructura (3):* Corredor Ferroviario Estratégico *(cadena)*, Modernización de Carreteras, Ampliación de Fábricas.
  6. *Diplomacia Externa (3):* Oferta de Lote de Armas Extranjero, Inversión Comercial Externa, Presión Arancelaria Fronteriza.

### `FR-07` — Utility AI Funcional de 2 Niveles (Patrón Dave Mark)
- Motor `utility.rs` en `Fx64` (~120 LOC: consideraciones con veto `0`, 4 curvas de respuesta, factor de compensación y **Momentum `+12%`** para evitar ejércitos oscilando, [ADR-008](adr/ADR-008-ia-jerarquica-y-arquitectura-para-solo-dev-con-ia.md)).
- *Estratega Mensual:* Construye fábricas, investiga, actualiza modelos de armas, recluta Cuerpos y evalúa guerra/paz/alianza.
- *Táctico Diario (en guerra):* Cubre fronteras con enemigos, ataca cuando tiene ventaja y protege su capital sin hacer trampas invisibles.

### `FR-08` — UI Reactiva de 4 Pestañas, Consola `F1` y Guardado `.kurosave`
- **Barra Superior:** Dinero (`+saldo`), Material Industrial, Manpower, Estabilidad, Poder Político, Fecha y Velocidad (`Espacio`, `1–5`).
- **4 Pestañas Únicas (solo 1 abierta, refresco solo si visible):** `1. País y Leyes`, `2. Armamento y Tech`, `3. Diplomacia y Mercado`, `4. Ejército`.
- **Inspector de Estado/Localización**, **Tarjeta de Combate**, **Modal de Evento** y **Consola Debug `F1`** (estilo Jomini: `observe`, `reload_data`, `fire_event`, `give_resources`, `toggle_debug_ids`, `dump_checksum`).
- **Guardar/Cargar `.kurosave`:** Binario atómico (`postcard + zstd` < 40 ms) + 1 autosave anual.

---

## 6. Requisitos No Funcionales (`NFR-01` a `NFR-08`)

| ID | Requisito Cuantitativo Verificable |
| :--- | :--- |
| **NFR-01** | **Rendimiento:** `p99 < 0.20 ms/día` en MVP México (`~80` locs) y `< 1.5 ms/día` en benchmark sintético mundial (`15,000` locs) en 8 núcleos, con *sleep states* + modificadores cacheados + `mimalloc`. |
| **NFR-02** | **Fluidez Gráfica:** `>= 60 FPS` mínimo / `120 FPS` objetivo en Godot 4 a Velocidad 5 (`SimWorkerThread` + `ArcSwap` lock-free; 0 recálculo por frame de textos/UI inactiva). |
| **NFR-03** | **Determinismo Multi-Núcleo (*Factorio FFF #415*):** Checksum `BLAKE3` idéntico con `RAYON_NUM_THREADS=1 == 2 == 4 == 8` y `correr seguido == save + load + continuar`. |
| **NFR-04** | **Persistencia:** Guardado/carga `.kurosave` atómico en `< 40 ms`. |
| **NFR-05** | **Extensibilidad `1900 → ∞`:** Calendario `i64` ilimitado y prueba *headless* de 150 años sin *overflow* ni caída de velocidad. |
| **NFR-06** | **100% Data-Driven:** Mapa, escenario, rasgos regionales, armas, edificios, leyes, tech y eventos en `data/*.ron` sin lógica hardcodeada por país o año. |
| **NFR-07** | **Confiabilidad (1 Dev + IA):** `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]` en `kuro-core`; 0 crashes en corridas de 20 años. |
| **NFR-08** | **Iteración Rápida (Estilo Jomini):** Consola Debug `F1` con `reload_data`, `observe` y `fire_event` operativa desde Fase 0/4. |

---

## 7. Criterio de Aceptación del MVP `v0.1` (*Definition of Done*)

**Total Horizon `v0.1`** está **TERMINADO Y PULIDO** cuando:
1. El mapa 3D/2D de México (32 Estados / ~80 localizaciones orgánicas + 4 impasables) corre a >= 60–120 FPS con 3 modos de mapa y *picking* exacto en O(1).
2. Cada uno de los **8 Bloques Regionales** se siente distinto gracias a su geografía y rasgo inicial; puedes construir los 4 edificios, cambiar las 3 leyes, investigar los 10 nodos tech (incl. el repetible `2100+`) y **diseñar + fabricar tus propias armas**.
3. Al atacar ves la **vista previa de combate**, ejecutas embolsamientos cortando suministro, ves la **auto-captura EU5 de Estados** al tomar su capital, negocias en el Mercado Externo, resuelves los **18 eventos de México** y firmas paz anexando Estados.
4. La **Utility AI** (con Momentum anti-*strobing*) compite de forma creíble durante 20 años seguidos sin hacer trampa ni atascarse.
5. `tools/verify.ps1` pasa al 100%: `clippy`, tests unitarios, determinismo `1==2==4==8`, `save+load`, benchmark `< 0.20 ms/día` y corrida de 150 años sin *overflow*.
