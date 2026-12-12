# 05 — Arquitectura del Motor de Alto Rendimiento y Optimización (Rust + DOD/SoA)

> **Objetivo de rendimiento del motor:**  
> Simular el mundo completo (**12,000–15,000 localizaciones, 250 naciones, 120,000–150,000 cohortes POP, 3,000 formaciones militares, 25 mercados dinámicos y 6+ dominios de guerra**) en **< 1.5 ms por día simulado** en un procesador moderno de 8 núcleos — equivalente a **> 600 días/segundo (> 1.6 años/segundo) en Velocidad 5**, incluso en el año **2150**, manteniendo el renderizado del mapa a **120 FPS constantes**.

---

## 1. Arquitectura General por Capas (Headless-First)

```mermaid
flowchart TB
    subgraph PRESENTATION["Capa de Presentación (Cliente Intercambiable: Godot 4 / Bevy / wgpu)"]
        GPU["Map Renderer GPU\n(ID Map R16UI + LUT + SDF Borders + Instanced Units)"]
        UI["UI Reactiva / Ledgers / Map Modes\n(Consulta solo vista activa)"]
        INPUT["Input → Command Queue\n(Comandos deterministas)"]
    end

    subgraph BRIDGE["Capa de Puente Lock-Free"]
        CMD["Command Buffer\n(Validados antes del tick)"]
        SNAP["Read-Only Frame Snapshot\n(Double Buffer + Dirty LUT Flags)"]
    end

    subgraph ENGINE["Núcleo de Simulación en Rust Puro (Headless, Determinista)"]
        SCHED["Multi-Rate Tick Scheduler\n(Horario / Diario / Semanal / Mensual / Anual)"]
        WORLD["WorldState (SoA Flat Tables)\nLocations · Pops · Nations · Formations · Markets · IOs"]
        GRAPH["sim-map (Grafo CSR + HPA* Pathfinding + Flow Fields)"]
        AI["sim-ai (IA Utilitaria y Teatros en Paralelo)"]
        SCRIPT["sim-script (Triggers Bytecode + Luau/WASM Sandboxed)"]
        NET["sim-net (Lockstep + BLAKE3 State Checksum)"]
    end

    INPUT --> CMD --> SCHED
    SCHED <--> WORLD
    SCHED <--> GRAPH
    SCHED <--> AI
    SCHED <--> SCRIPT
    SCHED <--> NET
    WORLD --> SNAP --> GPU
    WORLD --> SNAP --> UI
```

### Principios Inquebrantables de Esta Arquitectura
1. **Separación Simulación vs. Render:** El hilo de simulación corre a su propia cadencia independiente de los FPS. Aunque el juego avance a Velocidad 5, la cámara y la UI jamás se congelan porque leen un *Snapshot* ligero de solo lectura mientras el siguiente lote de ticks se calcula en segundo plano.
2. **Identificadores Densos en vez de Punteros (`Newtype u32`):** Nada de `Arc<Mutex<Province>>` ni referencias cruzadas por el heap. Toda relación es un índice entero compacto (`LocationId(u32)`, `NationId(u16)`, `FormationId(u32)`, `MarketId(u16)`).
3. **Determinismo Bit a Bit:** Si ejecutas el mismo estado inicial + la misma lista de comandos del jugador en Windows x86_64, Linux x86_64 y macOS ARM64, el **checksum BLAKE3 del estado completo en el año 2150 es idéntico bit por bit**. Esto habilita:
   - Multijugador Lockstep con ancho de banda mínimo y detección inmediata de bugs.
   - Replays completos y pruebas automáticas *headless* de 200 años en pocos minutos.

---

## 2. Diseño Orientado a Datos (SoA) en Rust

En lugar de guardar un `Vec<Location>` con 80 campos mezclados (donde leer el dueño de cada localización arrastra a caché L1 datos fríos como nombre o clima), dividimos los datos en **Tablas SoA (*Structure of Arrays*) agrupadas por frecuencia de acceso (*Hot vs. Warm vs. Cold*)**:

```rust
// Identificadores densos y seguros en compilación
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct LocationId(pub u32);
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct NationId(pub u16);

// Punto fijo determinista (escala 1/10,000 = 4 decimales de precisión)
// Rango: ±922 billones con aritmética saturada anti-overflow para timelines 2100+
#[derive(Copy, Clone, Default, Eq, PartialEq, Ord, PartialOrd)]
pub struct Fx64(pub i64);

/// Datos CALIENTES de localizaciones (accedidos cada día / render)
/// Cada arreglo es 100% contiguo en memoria -> máxima localidad L1/L2 y auto-vectorización SIMD
pub struct LocationHotTable {
    pub len: usize,
    pub owner: Vec<NationId>,          // 2 bytes * 15,000 = 30 KB (¡cabe entero en caché L1!)
    pub controller: Vec<NationId>,     // 30 KB
    pub market: Vec<u16>,              // 30 KB
    pub control_bp: Vec<u16>,          // 0..=10_000 (basis points = 0.00% a 100.00%) -> 30 KB
    pub supply_avail: Vec<i32>,        // 60 KB
    pub supply_demand: Vec<i32>,       // 60 KB
    pub devastation_bp: Vec<u16>,      // 30 KB
    pub front_id: Vec<u32>,            // 60 KB (u32::MAX si no pertenece a frente activo)
}

/// Datos TIBIOS (accedidos semanal o mensualmente: economía, clima, infraestructura)
pub struct LocationWarmTable {
    pub terrain_flags: Vec<u32>,       // Bitflags: clima + topografía + vegetación + costa
    pub infra_level: Vec<u8>,
    pub rail_level: Vec<u8>,
    pub grid_energy_cap: Vec<i32>,
    pub port_level: Vec<u8>,
    pub airbase_cap: Vec<u16>,
    pub pop_range_start: Vec<u32>,     // Rango contiguo dentro de PopCohortTable
    pub pop_range_len: Vec<u16>,
}

/// Grafo de adyacencia comprimido (CSR - Compressed Sparse Row)
/// Cero punteros, recorrido de vecinos en nanosegundos
pub struct MapGraphCsr {
    pub offsets: Vec<u32>,             // Tamaño: num_locations + 1
    pub neighbors: Vec<LocationId>,    // Todos los vecinos planos contiguos
    pub edge_cost: Vec<u16>,           // Costo base (terreno, río, estrecho, ferrocarril)
    pub edge_flags: Vec<u8>,           // BIT_RIVER | BIT_STRAIT | BIT_RAIL | BIT_SEA_LANE
}
```

### Por qué esto aplasta a Clausewitz en velocidad
- Recorrer `owner`, `controller` y `control_bp` de **las 15,000 localizaciones del planeta** ocupa **90 KB totales**. Eso cabe entero dentro de la caché L2 de un solo núcleo moderno (512 KB–1 MB).
- En la fase de actualización de POPs (`PopCohortTable`), los 120,000 registros de `population: Vec<i64>`, `wealth: Vec<i64>` y `radicalism: Vec<u16>` se procesan linealmente con instrucciones **AVX2/NEON** (4–8 elementos por ciclo de reloj) repartidos en bloques entre los 8–16 núcleos del procesador.

---

## 3. Planificador de Ticks Multi-Frecuencia y Paralelismo Determinista

Uno de los errores clásicos de los GSG es recalcular cosas lentas (diplomacia, mercados, demografía) en ticks demasiado rápidos. Nuestro motor usa **5 cadencias sincronizadas**:

| Cadencia | Qué sistemas corren | Paralelización segura |
| :--- | :--- | :--- |
| **Horario** *(solo si hay guerras activas / alertas)* | Resolución de combate en frentes activos, interceptación aérea/drones/misiles, avance táctico de Cuerpos en combate. | Paralelo por **Teatro/Combate independiente** (cero escritura compartida). |
| **Diario** | Flujo logístico de suministros, movimiento de Cuerpos, producción militar/stockpile consolidado, misiones ciber/orbitales, IA táctica de frentes, avance de construcción. | **Gather-Compute-Scatter determinista:** cada hilo lee estado `t` inmutable, escribe en buffers locales por hilo/rango, y una fase rápida aplica cambios en orden fijo por ID. |
| **Semanal** | Equilibrio de **Mercados Dinámicos** (oferta/demanda/precios), rutas comerciales, bloqueos navales, operaciones del Gabinete, evaluación diplomática táctica. | Paralelo por `MarketId` (25 mercados independientes) y por `NationId`. |
| **Mensual** | **Cohortes POP** (natalidad, mortalidad, migración, educación, empleo), presupuesto estatal/deuda/inflación, satisfacción de Bloques de Poder, *Control y Proximidad*, Organizaciones Internacionales, **Situaciones Dinámicas**, IA estratégica mayor. | Paralelo por bloques de localizaciones y por `NationId` con reducción ordenada. |
| **Anual / Cambio de Era** | Evolución climática/hídrica, envejecimiento de cohortes, actualización de *thresholds* de Era, compactación de tablas y limpieza de historial frío. | Paralelo + mantenimiento de memoria. |

### El Patrón Clave del Paralelismo Determinista (*Double-Buffered Scatter*)
¿Cómo paralelizar con `rayon` sin *mutexes* ni resultados aleatorios?
1. **Fase 1 (Lectura Paralela Pura):** Todos los núcleos leen `&WorldState` (inmutable) y producen un `Vec<DeltaEvent>` por cada rango de entidades (por ejemplo, `nation_deltas[nation_id]`).
2. **Fase 2 (Aplicación Determinista):** Como cada salida está indexada por un ID fijo (`0..N`), la reducción/aplicación ocurre en orden estrictamente determinista (`0, 1, 2, ..., N-1`).
3. **Resultado:** 100% de escalado multi-núcleo, **cero `Mutex` en el bucle caliente**, cero *deadlocks*, y resultado idéntico con 1 hilo o con 32 hilos.

---

## 4. Presupuesto Real de Memoria y CPU (Ingeniería Medible)

Estimación conservadora para la **Propuesta A (15,000 localizaciones, 250 naciones, 150,000 cohortes POP, 3,000 formaciones)**:

| Tabla SoA | Entidades | Bytes/Entidad (Hot+Warm) | RAM Total | Tiempo CPU estimado (8 núcleos, AVX2) |
| :--- | ---: | ---: | ---: | ---: |
| `LocationHot + Warm` | 15,000 | ~160 B | **2.4 MB** | ~0.08 ms / día (logística + control) |
| `MapGraphCsr` (~6 vecinos/loc) | 90,000 aristas | ~8 B | **0.7 MB** | ~0.15 ms / día (HPA* cacheado) |
| `PopCohortTable` | 150,000 | ~64 B | **9.6 MB** | ~0.35 ms / **mes** (~0.01 ms amortizado/día) |
| `FormationTable` + Combate | 3,000 | ~256 B | **0.8 MB** | ~0.25 ms / día (incl. ticks horarios activos) |
| `NationTable` + Stockpiles | 250 | ~16 KB | **4.0 MB** | ~0.10 ms / día |
| `MarketTable` (25 mercados × 24 bienes) | 600 pares | ~128 B | **0.08 MB** | ~0.05 ms / **semana** |
| `AI Evaluation` (amortizada por país/día) | 250 países | ~32 KB | **8.0 MB** | ~0.40 ms / día (en paralelo) |
| **TOTAL ESTADO CALIENTE** | — | — | **~26 MB** *(+ ~50 MB cold/textos/buffers)* | **~0.9–1.4 ms / día** |

> **Conclusión del presupuesto:** Todo el estado caliente de la simulación planetaria cabe cómodamente en la caché L3 de una CPU moderna (32–96 MB). Incluso dejando un margen de seguridad de 3x por complejidad real de combate y scripts, el motor mantendrá **250–600 días simulados por segundo** de principio a fin (1900 hasta 2300+).

---

## 5. Optimización de Pathfinding y Red de Suministro

El *pathfinding* individual de miles de unidades es otro asesino silencioso de FPS/ticks:
1. **Pathfinding Jerárquico (*HPA\* — Hierarchical Pathfinding A\**):**
   - El grafo de 15,000 localizaciones se particiona en ~300 **Clústeres Regionales** (~50 localizaciones por clúster) precalculados al compilar el mapa.
   - Mover un Cuerpo desde Berlín hasta Moscú calcula primero la ruta en el grafo de clústeres (300 nodos → microsegundos) y solo refina el detalle local del clúster actual y siguiente.
2. **Caché de Flujo de Suministro (*Dirty-Region BFS/Dijkstra*):**
   - La red de suministro **NO se recalcula en todo el planeta cada día**.
   - Solo se marcan como *dirty* las regiones donde cambió la propiedad de una localización, se dañó un ferrocarril/hub o cambió significativamente la demanda de un frente. En tiempos de paz, el costo del sistema de suministro es casi **0 ms**.
3. **Proximidad / Control Incremental:**
   - Igual que suministro: solo se propaga por Dijkstra desde la capital/hubs cuando se completa una infraestructura, cambia el dueño de una provincia o hay un corte energético/ciberataque.

---

## 6. Arquitectura de Inteligencia Artificial (Rápida, Creíble y Sin Spam)

Una IA de GSG que evalúa cada decisión para 250 países cada día es lenta y errática. Diseñamos una **IA Jerárquica de 3 Niveles con Presupuesto Escalonado (*Staggered Tick Buckets*)**:

1. **Nivel 1 — Estratega Nacional (Mensual, repartido en 30 cubetas: ~8 países/día):**
   - Usa **Utility AI** (puntajes normalizados deterministas sobre perfiles de doctrina/personalidad + situación económica/geopolítica).
   - Decide: presupuesto, alianzas/IOs, rivales, postura en la Escalera Nuclear, objetivos económicos y reformas internas.
2. **Nivel 2 — Planificador de Teatros y Frentes (Semanal / en alerta de guerra):**
   - Agrupa Cuerpos en Teatros, asigna frentes, prioriza objetivos estratégicos (hubs logísticos, capitales, nodos de chips/petróleo) usando mapas de influencia (*Influence Maps* en arreglo plano `Vec<i32>` sobre localizaciones).
3. **Nivel 3 — Ejecutor Táctico de Cuerpos (Diario solo para Cuerpos en guerra/movimiento):**
   - Evalúa ataques locales, defensa de brechas y retirada si el suministro cae.
- **Anti-Spam de Diplomacia:** Las relaciones bilaterales no se reevalúan como matriz $250 \times 250 = 62,500$ cada día. Cada nación mantiene una lista acotada de **Actores Relevantes** (vecinos, grandes potencias, miembros de sus IOs, socios comerciales principales y rivales: ~15–25 naciones), reduciendo el cómputo de $O(N^2)$ a $O(N \cdot k)$ con $k \approx 20$.

---

## 7. Pipeline de Renderizado de Mapa GPU (120 FPS Constantes)

El mapa jamás se dibuja creando 15,000 objetos/mallas separados en CPU. Se renderiza en **1 solo quad/malla de terreno del planeta** mediante **Shaders GPU**:

```mermaid
flowchart LR
    ID["Textura ID de Localización\n(8192x4096 R16UI, Nearest)"] --> SHADER["Fragment Shader del Mapa"]
    LUT["Textura LUT Dinámica\n(256x64 RGBA8 = 64 KB)\nActualizada solo si cambia estado"] --> SHADER
    SDF["Textura SDF de Fronteras\n(Generada por JFA Compute Shader)"] --> SHADER
    TER["Terreno / Relieve / Normal / Agua\n(Texturas estáticas + mipmaps)"] --> SHADER
    SHADER --> OUT["Imagen Final del Mapa\n(120 FPS + 15 Modos de Mapa\nsin reconstruir geometría)"]
```

- **Cómo funcionan los Modos de Mapa (Político, Control, Suministro, Mercados, Población, Energía, Ciber, Nuclear):**
  - Cambiar de "Modo Político" a "Modo Suministro" **no toca ninguna geometría**: simplemente la CPU rellena los 15,000 píxeles de la pequeña **LUT (64 KB)** con el color correspondiente al suministro de cada localización y la sube a la GPU en <0.05 ms.
- **Fronteras nítidas a cualquier zoom (SDF + `fwidth`):**
  - Un *Compute Shader* ejecuta el algoritmo **Jump Flooding (JFA)** sobre las fronteras nacionales/regionales para producir un *Signed Distance Field* suave. El fragment shader dibuja bordes con grosor constante en pantalla, gradientes interiores elegantes (estilo Imperator/EU5) y líneas discontinuas de ocupación sin aliasing ni parpadeo al hacer zoom.
- **Unidades, Frentes y Rutas:**
  - Los 3,000 Cuerpos, aviones, barcos y constelaciones orbitales se dibujan con **GPU Instancing** (`MultiMesh` en Godot o instanced draw call en `wgpu`) en 2–4 llamadas de dibujado totales, con LOD automático (de lejos: símbolos OTAN/frentes agregados; de cerca: unidades detalladas e indicadores logísticos).

---

## 8. Matriz Anti-Lag: Cómo Eliminamos Cada Cuello de Botella de HOI4 y EU5

| Cuello de botella en HOI4 / EU5 | Solución exacta en nuestra arquitectura |
| :--- | :--- |
| Bucle de tick mono-hilo (HOI4) | Planificador multi-frecuencia en Rust + `rayon` con doble buffer y reducción determinista. |
| *Division Spam* de 10,000+ unidades (HOI4) | Cuerpos Operacionales modulares (tope práctico ~3,000 en todo el planeta) + diseño por Brigadas internas. |
| *Stockpile Bloat* de variantes obsoletas (HOI4) | Consolidación generacional en arreglos planos por familia de equipamiento. |
| Explosión de >1M de micro-POPs (Vic3 / EU5) | Cohortes Agregadas acotadas (~8–12 por localización = ~120k–150k totales) en SoA + SIMD. |
| *Pointer chasing* OOP en el heap | 100% SoA con índices densos `u32`/`u16`; estado caliente de 26 MB amigo de L2/L3. |
| Scripts interpretados lentos por tick | Triggers compilados a Bytecode propio + Luau/WASM para mods pesados con presupuesto de ejecución. |
| Matriz diplomática $O(N^2)$ diaria | Evaluación escalonada por cubetas + lista de Actores Relevantes $O(N \cdot k)$. |
| Recálculo diario global de rutas/suministro | HPA* jerárquico + propagación incremental solo en regiones *dirty*. |
| *Overflow* y lag tras siglos jugados (2100+) | Punto fijo `i64` saturado + curvas económicas logísticas + compactación anual de tablas. |
