# ADR-002: Simulación Orientada a Datos (SoA), Punto Fijo `Fx64` y Paralelismo Determinista

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Relacionado con:** [PRD.md](../PRD.md) (`NFR-01`, `NFR-03`, `NFR-04`, `NFR-05`)

---

## Contexto

Los motores tradicionales de Grand Strategy (HOI4 en Clausewitz, Victoria 3 y el *late game* de EU5) sufren caídas severas de velocidad cuando crecen las entidades y los siglos jugados, principalmente por:
- *Pointer chasing* en memoria (objetos dispersos en el heap → fallos constantes de caché L1/L2/L3).
- Bucles de simulación mono-hilo por miedo a romper el determinismo.
- Divergencias de punto flotante (`f32`/`f64`) entre CPUs/compiladores y *overflow* numérico en partidas largas más allá de 2100.

---

## Opciones Consideradas

### Opción 1: Tablas Planas SoA + Índices Densos + `Fx64` + `rayon` con Doble Buffer (ELEGIDA)
- **Pros:** Máxima densidad de caché (estado caliente mundial < 30 MB; MVP México < 1 MB), auto-vectorización SIMD, determinismo bit a bit en 1 o 32 hilos, serialización binaria instantánea y cero *overflow* en timelines `1900 → ∞`.
- **Contras:** Requiere pensar en tablas/columnas planas en lugar de objetos OOP clásicos.

### Opción 2: ECS genérico dentro del núcleo (`hecs` / `bevy_ecs`)
- **Pros:** Composición dinámica cómoda.
- **Contras:** Las relaciones densas típicas de un GSG (`Localización ↔ Estado ↔ Nación ↔ Frente ↔ Mercado`) se vuelven verbosas con consultas ECS, y agregar/quitar componentes mueve arquetipos fragmentando la memoria.

### Opción 3: OOP estándar en Rust (`Vec<Struct>` AoS + `f64`)
- **Pros:** Más simple al inicio.
- **Contras:** Desperdicia líneas de caché en bucles calientes y `f64` rompe determinismo multiplataforma (orden de sumas en paralelo, NaN, FMA).

---

## Decisión

1. **Almacenamiento SoA (*Structure of Arrays*) con Separación *Hot / Warm / Cold* (*Project Alice* / *Mike Acton*):**
   - Toda entidad usa identificadores enteros densos (`LocationId(u32)`, `StateId(u16)`, `NationId(u16)`, `CorpsId(u32)`).
   - **Hot (acceso diario):** `LocationHot` (`owner`, `controller`, `supply`, `control_bp`), `CorpsHot` y `ActiveCombatTable` (compacta con `swap_remove`).
   - **Warm (acceso mensual / bajo cambio):** `StateTable`, `NationTable`, `NationModifiers`/`StateModifiers` cacheados con *dirty flags*.
   - **Cold (inmutable en partida):** `Arc<MapStaticData>` (`MapGraphCsr`, `map_ids.r16ui`, `heightmap`, metadatos) compartido sin locks entre `SimWorkerThread` y `KuroBridge::pick_location_at_uv`.
   - **Prohibiciones explícitas DOD en bucles calientes:** Cero ECS genérico (`HOPE`/Bevy), cero polimorfismo dinámico (`Box<dyn Trait>`), cero `HashMap`, cero `f32`/`f64`, y cero intrínsecos de *software prefetching* manual (innecesarios con SoA contiguo).
2. **Aritmética Determinista de Punto Fijo (`Fx64`):**
   - `pub struct Fx64(pub i64)` con escala fija de `10_000` (4 decimales) y operaciones saturadas (`saturating_add/sub/mul`).
   - **Prohibido usar `f32`/`f64` y `std::collections::HashMap` dentro de `crates/kuro-core`, `kuro-map` y `kuro-ai`.** Para mapas asociativos ordenados se usa `BTreeMap` o `Vec` indexado por ID; para aleatoriedad se usa PRNG determinista (`ChaCha8Rng` / `SmallRng` con semilla explícita derivada del tick y el ID de entidad).
3. **Planificador Multi-Frecuencia Progresivo:**
   - **En MVP `v0.1` (3 Cadencias Limpias):**
     - *Diario:* Movimiento de Cuerpos activos, `ActiveCombatTable`, producción militar, auto-captura de Capital Estatal y logística incremental (*dirty regions*).
     - *Mensual:* Ingresos/gastos (3 recursos), población/manpower, construcción, Control Territorial, Tecnología, Eventos, IA estratégica.
     - *Anual:* Autosave automático, estadísticas y transiciones de Era.
   - **En `v0.2+`:** Se activa la cadencia *Semanal* para comercio multi-mercado, operaciones de Gabinete y evaluación diplomática táctica.
4. **Paralelismo Determinista (*Gather-Compute-Scatter*) con Umbral (`PAR_THRESHOLD`):**
   - Cada fase pesada lee `&WorldState` inmutable en paralelo con `rayon`, escribe deltas en ranuras indexadas por ID (`Vec<Delta>`), y una fase secuencial veloz aplica los deltas en orden ascendente `0..N`.
   - Para evitar overhead de *fork-join* en mapas pequeños (`v0.1` ~80 locs), se usa un umbral `const PAR_THRESHOLD: usize = 256` (sobrescribible a `1` en tests de determinismo).
5. **Optimizaciones de Alto Retorno (Lecciones de Factorio, Vic3 DD #76 y Mike Acton/Fabian):**
   - **Sleep States / Active Lists (Existence-Based Processing):** `active_combats: Vec<ActiveCombat>` (`swap_remove`), `moving_corps: Vec<CorpsId>` y `dirty_supply_regions: BitSet` para que las localizaciones en paz o sin cambios duerman y consuman `0` ciclos en el tick diario.
   - **Modificadores Cacheados con *Dirty Flags*:** `NationModifiers` y `StateModifiers` se almacenan precalculados y solo se recomputan cuando `dirty_modifiers[id]` se activa (cambio de ley, edificio, tecnología o evento), evitando sumar bonos cada día.
   - **Asignador Global `mimalloc`:** Activado en binarios independientes (`kuro-headless`, `tools/map-compiler`) para acelerar asignaciones en Windows (~3–5% extra gratis). **No** se coloca como `#[global_allocator]` dentro del `cdylib` recargable `kuro-godot` en Windows porque el `DllMain` de `mimalloc` provoca `0xC0000005` al descargar la GDExtension en Godot Editor.
6. **Verificación Automática:**
   - Checksum `BLAKE3` sobre los arreglos calientes de `WorldState` verificado en tests automáticos con **`RAYON_NUM_THREADS=1 == 2 == 4 == 8`** (lección *Factorio FFF #415*).

---

## Consecuencias

- **Positivas:**
  - En MVP México la simulación corre en **< 0.25 ms/día**; al escalar al mapa mundial (15,000 localizaciones) mantiene **< 1.5 ms/día**.
  - Habilita gratis replays, pruebas automáticas de 200 años en segundos, guardado binario `zstd` (< 40 ms) y futuro multijugador Lockstep sin reescritura.
- **Negativas / Costos:**
  - Los desarrolladores y la IA deben respetar las reglas de `Fx64` y tablas SoA (se refuerza con lints de Clippy `float_arithmetic` en `kuro-core` para que el compilador rechace cualquier `f32`/`f64` accidental).
