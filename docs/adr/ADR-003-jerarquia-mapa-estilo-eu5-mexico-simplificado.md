# ADR-003: Jerarquía de Mapa de 4 Niveles Estilo EU5 Simplificado para México (~195 Localizaciones)

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Relacionado con:** [PRD.md](../PRD.md) (Sección 3), [PROPUESTA.md](../PROPUESTA.md)

---

## Contexto

El usuario pidió investigar cómo divide el mapa **Europa Universalis V**, pero especificó claramente: *"no quiero hacer un 1:1 de México, algo bien pero no extremadamente realista y complicado; el juego lo quiero para jugar simple"*.

En *Tinto Maps #29*, EU5 divide México/Mesoamérica con altísima granularidad de localizaciones habitables, provincias con capital (que auto-capturan alrededores sin fuerte), zonas impasables (*wastelands*) y corredores estratégicos (*corridors*). Sin embargo, trasladar a México sus ~2,475 municipios 1:1 volvería el juego lento de gestionar y confuso.

---

## Opciones Consideradas

### Opción 1: Jerarquía de 4 Niveles Estilo EU5 Simplificado (~195 Localizaciones → 32 Estados → 8 Macrorregiones → Nación) (ELEGIDA)
- **Pros:** Conserva todo lo brillante del mapa de EU5 (terreno real, corredores de Sierra Madre, zonas impasables que toman color del dueño, y auto-captura al tomar la Capital Estatal), mientras toda la administración y construcción ocurre de forma súper intuitiva a nivel de los **32 Estados de México**.
- **Contras:** Requiere un paso de agrupación limpia de municipios INEGI en `tools/map-compiler`.

### Opción 2: Mapa 1:1 de los ~2,475 Municipios del INEGI
- **Pros:** Fidelidad geográfica absoluta.
- **Contras:** Inmanejable para jugar simple (Oaxaca sola tiene 570 municipios diminutos); destruye la claridad de frentes y agobia al jugador.

### Opción 3: Solo los 32 Estados como únicas casillas (sin sub-localizaciones)
- **Pros:** Extremadamente rápido de crear.
- **Contras:** Demasiado grueso para guerra táctica tipo HOI4/EU5 (no hay frentes reales, ni embolsamientos, ni defensa de puertos vs. sierras dentro de Veracruz, Chihuahua o Jalisco).

---

## Decisión

1. **Jerarquía de Mapa Unificada (MVP México y futuro Mundo):**
   - `Location` (**~195 habitables + ~12 impasables + ~10 corredores + ~30 marítimas** en MVP México): Unidad mínima de movimiento militar, combate, terreno (`Topografía × Vegetación/Clima`), ríos, fuertes, puertos, bases aéreas y hubs logísticos.
   - `State / Province` (**Los 32 Estados de México**): Unidad principal de **construcción, fábricas, recursos, impuestos y población agregada**. Cada Estado define exactamente una `capital_location_id`.
   - `MacroRegion` (**8 Macrorregiones de México**): Nivel de Zonas Aéreas, Clima/Desastres regionales, Teatros de Guerra y facciones del escenario *México Fragmentado*.
   - `Nation`: Entidad soberana controladora.
2. **Mecánicas Geográficas Adoptadas de EU5 que Simplifican el Juego:**
   - **Auto-captura por Capital Estatal:** Al ocupar la capital de un Estado y eliminar cualquier localización fortificada dentro del mismo, las demás localizaciones desocupadas del Estado se rinden automáticamente tras 10–15 días.
   - **Impasables (*Wastelands*) y Corredores:** Cumbres abruptas de Sierra Madre Occidental/Oriental/Sur y zonas extremas del Desierto de Altar son impasables; los pasos clave actúan como corredores estratégicos. Al controlar todas las localizaciones vecinas de un impasable, éste adopta el color del dueño para mantener fronteras limpias.
   - **Conectividad Marítima y Cruces del Mar de Cortés (`BIT_STRAIT`):** Se incluyen rutas directas *La Paz ↔ Topolobampo/Mazatlán* y *Santa Rosalía ↔ Guaymas* (bloqueables por flotas enemigas en la zona marítima del Mar de Cortés) para que Baja California esté integrada estratégicamente y nunca quede aislada.
3. **Proyección Cartográfica y Pipeline GIS Reproducible (`tools/map-compiler`):**
   - **Proyección Equirectangular Recortada (Plate Carrée con corrección de aspecto):** Recorte `lon -118.5° a -86.5°`, `lat 14.0° a 33.0°` con factor de escala horizontal `cos(23.5°) ≈ 0.917`. Evita deformación visual notable en México y **comparte exactamente la misma fórmula UV** que usará el futuro mapa mundial equirectangular en v1.0.
   - **Subdivisión Orgánica dentro de los 32 Estados (técnica Red Blob Games):** En lugar de agrupar 2,475 municipios a mano produciendo polígonos irregulares, `map-compiler` parte de los **32 polígonos estatales reales del INEGI**, coloca semillas en las ciudades/capitales reales de cada estado y aplica **Voronoi restringido + 1–2 pasadas de *Lloyd Relaxation*** recortado por el contorno estatal y respetando crestas impasables del CEM. El *Dual Mesh* resultante produce automáticamente tanto el grafo `map_graph.csr` como las aristas exactas de frontera para ríos y líneas de frente.
   - Entrada: **INEGI Marco Geoestadístico** (Shapefile `.shp` de los 32 estados) + **INEGI CEM / SRTM** (`.tif` de elevación) + semillas declarativas `data/maps/mexico/seeds.ron`.
   - Salida binaria: Textura `map_ids.r16ui` (`4096×2048` para México; `8192×4096` para Mundo), `heightmap.r16`, `borders_sdf.png`, `map_graph.csr` y `locations_meta.bin`.

---

## Consecuencias

- **Positivas:**
  - Jugabilidad táctica genuina (frentes, embolsamientos, defensa del Istmo de Tehuantepec o Monterrey) con administración súper simple en los 32 Estados conocidos por todos.
  - La misma estructura `Location → State → MacroRegion → Nation` funciona sin cambios cuando se agregue el mapa mundial (CShapes 2.1).
- **Negativas / Costos:**
  - Requiere curar una vez el archivo `regions_merge.ron` (se acelera generando una agrupación automática inicial por K-means/área dentro de cada estado con `map-compiler` y puliendo a mano solo pasos de montaña y capitales).

---

## Implementación Progresiva (Lean MVP `v0.1` → `v0.2` → `v1.0`)

- **En MVP `v0.1` (Base):** Usamos exactamente el mismo formato binario (`map_ids.r16ui + map_graph.csr`) y la jerarquía de 4 niveles, pero compilamos un mapa más limpio y rápido de **~80 localizaciones terrestres** (1–4 por cada uno de los 32 Estados) + **~4 crestas impasables** de Sierra Madre, sin zonas marítimas aún. Baja California queda conectada vía frontera terrestre con Sonora.
- **En `v0.2`:** Sin tocar una línea del motor Rust, se reemplaza `data/maps/mexico/` por la versión fina de **~195 localizaciones + ~30 zonas marítimas + cruces del Mar de Cortés**.
- **En `v1.0`:** Se añade `data/maps/world/` (~12k–15k localizaciones con CShapes 2.1) sobre el mismo cargador.
