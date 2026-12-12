# 06 — Estructura del Proyecto, Pipeline GIS, Extensibilidad Post-2100 y Modding

> **Principio de estructura:** El motor Rust no sabe qué es "Francia", qué es "1939" ni qué es un "Dron". El motor solo conoce **Localizaciones, Grafos, Cohortes, Bienes, Dominios, Formaciones, Bloques de Poder, Organizaciones Internacionales y Situaciones**. Todo contenido histórico (1900–2026), futuro cercano (2026–2100) y extensión infinita (2100→∞) vive en **paquetes de datos y mods**.

---

## 1. Estructura Recomendada del Monorepo

Esta estructura funciona tanto si eliges **Godot 4.6/4.7 (`gdext`)** como cliente principal como si luego agregas un cliente alternativo (**Bevy 0.20** o **`wgpu` custom**):

```text
war/                                # Repositorio oficial: Total Horizon (Devand · Kuro Engine)
├── Cargo.toml                      # Workspace Rust unificado de Kuro Engine
├── README.md                       # Índice maestro del proyecto
├── docs/                           # Documentación oficial (PROPUESTA, PRD, ADRs y guías)
│
├── crates/                         # Kuro Engine — 100% Rust puro (núcleo agnóstico del motor gráfico)
│   ├── kuro-types/                 # IDs densos (LocationId, StateId, NationId), Fx64, fechas i64, comandos
│   ├── kuro-map/                   # Grafo CSR, HPA* jerárquico, supply/control incremental
│   ├── kuro-data/                  # Esquemas de datos (RON/TOML -> binario compilado), cargador de mods
│   ├── kuro-core/                  # WorldState SoA, scheduler multi-frecuencia, combate, economía, POPs, política
│   ├── kuro-ai/                    # Utility AI jerárquica, mapas de influencia, planificador de teatros
│   ├── kuro-script/                # Compilador de triggers a bytecode + runtime Luau (`mlua`) / WASM
│   ├── kuro-net/                   # Protocolo Lockstep, sincronización de comandos y checksums BLAKE3
│   ├── kuro-save/                  # Serialización ultrarrápida (`rkyv`/`postcard` + `zstd`) + timelapse
│   ├── kuro-headless/              # Binario CLI: benchmarks de rendimiento, observer mode, tests IA
│   └── kuro-godot/                 # Crate GDExtension (`gdext`) que expone KuroBridge (Snapshot, LUT y CommandQueue)
│
├── client-godot/                   # Cliente 3D/2D y UI de Total Horizon (Godot 4.6+ Forward+)
│   ├── project.godot
│   ├── shaders/                    # map_surface.gdshader, border_sdf_jfa.glsl, water_3d.gdshader
│   ├── scenes/
│   │   ├── map/                    # Cámara estratégica 3D↔2D, plano del mundo, MultiMesh de Cuerpos y rutas
│   │   └── ui/                     # HUD superior, paneles de Política/Construcción/Armamento/Tech/Diplomacia/Eventos
│   └── themes/                     # Diseño visual limpio de alta legibilidad
│
├── data/                           # Contenido base 100% data-driven (mismo formato que un mod)
│   ├── maps/mexico/                # Datos compilados del MVP México (INEGI + CEM/SRTM)
│   ├── maps/world/                 # Expansión v1.0 Mapa Mundial (CShapes 2.1 + Natural Earth + GEBCO)
│   ├── eras/                       # era_01_1900.ron ... era_05_2026.ron, era_06_frontier_2100.ron
│   ├── domains/                    # land.ron, sea.ron, air.ron, nuclear.ron, cyber.ron, orbital.ron
│   ├── weapons/                    # Familias de armamento, módulos de diseño y doctrinas
│   ├── goods/                      # Recursos y cadenas industriales por era
│   ├── politics/                   # Leyes, Bloques de Poder, Gabinete, tipos de IOs
│   ├── tech/                       # Grafo tecnológico + nodos repetibles/extensibles
│   ├── events/mexico/              # Catálogo de las 8 categorías de eventos de México
│   ├── scenarios/                  # Escenarios MVP México + Bookmarks globales (1900, 1936, 1950, 1991, 2026, 2060)
│   └── localization/               # es/, en/, etc. (formato Fluent `.ftl` para gramática limpia)
│
├── mods/                           # Carpeta de mods y extensiones del usuario (ej. era_2100_2300_cislunar/)
│
└── tools/                          # Herramientas de autoría y pipeline de datos
    ├── map-compiler/               # CLI Rust: GIS (INEGI/CEM o CShapes/Natural Earth) -> mapa binario + SDF
    └── balance-runner/             # Ejecuta simulaciones headless y genera reportes CSV/gráficas
```

---

## 2. Cómo Funciona la Extensibilidad Infinita (1900 → 2100 → 2300 → ∞)

Para que el usuario pueda **extender el juego más allá de 2100 sin tocar el código fuente del motor**, aplicamos 4 reglas estrictas de diseño de datos:

### Regla 1: Ningún Límite ni Regla Hardcodeada por Año
- **Prohibido:** `if world.year >= 1945 { enable_nukes(); }`
- **Correcto:** Las mecánicas se activan por **Capacidades Tecnológicas e Institucionales** (`CapabilityFlag`) definidas en datos. Si un jugador acelera su ciencia y logra fisión nuclear en 1938 o drones autónomos en 2015, el motor activa esas mecánicas orgánicamente; y si un mod añade "Propulsión de Fusión Orbital" en 2140, funciona con exactamente el mismo mecanismo.

### Regla 2: Definición Declarativa de Eras (`data/eras/*.ron`)
Un modder o el propio usuario puede crear `mods/mi_siglo_xxiii/eras/era_07_2150.ron`:

```ron
EraDefinition(
    id: "era_07_cislunar_horizon",
    display_name: "Era VII: Horizonte Cislunar",
    suggested_start_year: 2140,
    // Se activa dinámicamente cuando suficientes potencias alcanzan estos requisitos
    activation_condition: AnyOf([
        GlobalTechShare(tech: "commercial_fusion_drive", min_major_powers: 2),
        CalendarYearAtLeast(2150),
    ]),
    unlocked_domains: ["cislunar_orbit"],
    unlocked_goods: ["helium3", "orbital_alloys"],
    global_modifiers: [
        ("logistics_range_mult", 1.35),
        ("automation_labor_ratio", 0.65),
    ],
    crisis_pool: ["orbital_monopoly_war", "ai_sovereignty_schism", "climate_geoengineering_dispute"],
)
```

### Regla 3: Grafo Tecnológico Abierto + Nodos de Frontera Repetibles
- El árbol tecnológico es un **DAG (Grafo Acíclico Dirigido)** por categorías (*Militar, Energía/Industria, Computación/IA, Sociedad/Gobernanza, Espacio*).
- Al llegar a las tecnologías finales de 2100 (o de cualquier mod instalado), el motor expone **Tecnologías de Frontera Iterativas** (`repeatable: true`, costo exponencial suave y bonificación logarítmica decreciente) para que la inversión en I+D nunca quede muerta en partidas largas.

### Regla 4: Reglas de Estabilidad Numérica para Siglos Extra
- Todos los acumuladores económicos y demográficos usan `Fx64` (`i64` con aritmética saturada) y mantenimiento progresivo de infraestructura/administración.
- La población sigue curvas demográficas realistas (transición demográfica: mayor educación/riqueza reduce tasa de natalidad), evitando poblaciones absurdas de 500,000 millones en el año 2200.

---

## 3. Pipeline Real de Datos Históricos (GIS → Mapa del Juego)

Construir a mano 12,000 provincias y sus fronteras históricas de 1900, 1936, 1950, 1991 y 2026 tomaría años. En 2026 podemos **automatizar el 80% de la creación del mapa** usando datasets abiertos y académicos de primer nivel mediante nuestra herramienta `tools/map-compiler`:

```mermaid
flowchart LR
    CS["CShapes 2.1 (ETH Zurich)\nFronteras + Colonias 1886–2023\n(GeoJSON/Shapefile)"] --> MC["tools/map-compiler\n(CLI en Rust)"]
    NE["Natural Earth + GADM\nCostas, Ríos, Lagos, Subregiones"] --> MC
    GEB["GEBCO / SRTM\nElevación, Topografía, Batimetría"] --> MC
    HYDE["HYDE / Maddison Project\nPoblación y PIB histórico 1900–2025"] --> MC

    MC --> B1["map_ids.bin / R16UI\n(Textura 8192x4096 de IDs)"]
    MC --> B2["map_graph.csr\n(Adyacencias, ríos, estrechos, HPA*)"]
    MC --> B3["scenarios/*.bin\n(Dueños, colonias y POPs iniciales\npor año: 1900, 1936, 1950, 1991, 2026)"]
```

### Cómo se generan las ~12,000 Localizaciones
1. Partimos de subdivisiones administrativas reales (nivel NUTS-3 / condados / distritos de Natural Earth + GADM), recortadas por las fronteras históricas de **CShapes 2.1** (para garantizar que fronteras clave de 1900/1914/1936/1945/1991 existan limpiamente como uniones exactas de localizaciones, como Alsacia-Lorena, Prusia Oriental, Corea del Norte/Sur o el Canal de Suez).
2. `map-compiler` rasteriza los polígonos a una textura `R16UI` de `8192×4096`, extrae automáticamente todas las adyacencias terrestres/marítimas, detecta ríos y estrechos estratégicos, precalcula los ~300 clústeres de **HPA\*** y genera el archivo binario listo para cargar en **< 150 ms** al iniciar el juego.
3. Los valores iniciales de población y desarrollo de 1900, 1936, 1950, 1991 y 2026 se siembran automáticamente cruzando los polígonos con **HYDE / Maddison** (y luego se ajustan a mano solo los detalles de balance de juego).

---

## 4. Sistema de Modding de 3 Capas (Potencia Paradox sin Lag de Scripts)

Uno de los secretos del éxito longevo de HOI4 y EU5 es su comunidad de mods. Sin embargo, los scripts interpretados de Paradox son muy lentos. Nosotros implementamos **3 capas ordenadas de menor a mayor complejidad**:

| Capa | Formato | Qué permite hacer | Costo de CPU |
| :--- | :--- | :--- | :--- |
| **Capa 1: Datos Declarativos** | `.ron` / `.toml` | Añadir/editar naciones, eras, tecnologías, bienes, unidades, ideologías, escenarios, mapas y traducciones. | **0 ms extra** (se compila a tablas SoA nativas al arrancar). |
| **Capa 2: Triggers y Efectos (DSL)** | Reglas declarativas compiladas a **Bytecode propio** | Crear Situaciones Dinámicas, eventos, decisiones, reglas de IOs y condiciones de crisis. | **Nanosegundos** (VM de pila sobre índices `u32`, sin hashing de strings en runtime). |
| **Capa 3: Scripts Avanzados** | **Luau** (`mlua`) y/o **WASM** (`wasmtime`) | Mods de conversión total con mecánicas completamente nuevas (ej. un mod de 2100–2500 con colonización de Marte o economía alternativa). | **Muy bajo y acotado** (determinismo forzado + límite de presupuesto/fuel por tick para evitar mods que cuelguen el juego). |

- **Orden de carga y validación:** Un manifiesto `mod.ron` declara dependencias y versión del esquema; al cargar, el motor valida todos los IDs y muestra errores exactos con archivo y línea antes de entrar a la partida (nada de crasheos misteriosos al escritorio).

---

## 5. Formato de Guardado (*Savegames*) y *Timelapses*

- **Problema típico en GSG:** Guardar cada mes en modo *Ironman* congela el juego 1–2 segundos (escribiendo decenas de MB de texto plano tipo Paradox).
- **Nuestra solución:**
  - `WorldState` se serializa como snapshot binario contiguo con `postcard` / `rkyv` + compresión rápida **`zstd` nivel 3** desde un hilo secundario sobre una copia del *Snapshot* (~26 MB sin comprimir → **~4–7 MB comprimido**, escrito en **< 40 ms sin pausa perceptible**).
  - En paralelo se guarda un registro compacto de **Deltas Históricos** (solo cambios de dueño de localización, guerras, tratados y PIB mensual) para reproducir al final de una campaña de 200+ años un **Timelapse mundial interactivo completo** de 1900 a 2150+.
