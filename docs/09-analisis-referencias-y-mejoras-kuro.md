# 09 — Análisis Profundo de 15 Referencias de Ingeniería y Diseño vs. Total Horizon (Kuro Engine)

> **Propósito:** Contrastar **15 referentes reales** de ingeniería de motores, renderizado de mapas, optimización extrema, IA y diseño de *Grand Strategy* directamente contra la arquitectura actual de **Total Horizon** (**Devand** · **Kuro Engine**: Rust SoA + Godot 4 `gdext`, Lean MVP México `v0.1` → `v0.2` ~195 locs → `v1.0` Mundo `1900–2100+`).  
> Cada referencia responde tres preguntas concretas: **Qué funciona**, **Qué evitar**, y **Cómo implementarlo mejorado en Rust + Godot 4**.

---

## NIVEL S — Arquitectura Directa (Godot 4 + Nativo, DOD/SoA, Shaders de Mapa y Jomini)

### 1. OpenVicProject (`OpenVicProject/OpenVic` y `OpenVic-Simulation`)
**Qué es:** Motor open-source tipo Paradox construido exactamente con **Godot 4 + GDExtension nativo (C++)** separando el núcleo `OpenVic-Simulation` del cliente gráfico en Godot.

- **Qué funciona:**
  - Valida en producción que **Godot 4 + GDExtension nativo** es viable y rápido para un GSG complejo con UI densa y miles de provincias.
  - Desacoplamiento total entre simulación headless y frontend (permite probar simulación sin ventana y evita OOS).
  - **Picking de provincias en `O(1)` por textura de IDs** (coordenada UV del ratón → lectura directa del buffer de IDs) en lugar de miles de colisionadores físicos en Godot.
  - Modos de mapa evaluados en GPU leyendo una textura de IDs y una tabla/textura de colores.
- **Qué NO funciona / Qué evitar:**
  - La enorme complejidad accidental de **mantener compatibilidad 1:1 con archivos heredados de Victoria 2** (`provinces.bmp` en RGB 24-bit, scripts Paradox ambiguos, árboles de archivos históricos de 2010).
  - Exponer decenas de clases/objetos individuales a través de la frontera GDExtension (genera mucho boilerplate FFI y fricción de mantenimiento).
- **Cómo implementarlo mejorado en Rust (`gdext`) para Total Horizon:**
  - Usamos su mismo patrón ganador (**núcleo nativo headless + Godot 4 vía GDExtension + picking O(1) en buffer CPU de IDs**), pero **sin herencia de Vic2**: mapa binario compilado (`map_ids.r16ui` + `map_graph.csr`), datos limpios `.ron`, y una **única clase puente `KuroBridge`** intercambiando `PackedByteArray` (LUT) y `ArcSwap<FrameSnapshot>` lock-free ([ADR-001](adr/ADR-001-stack-rust-core-godot4-gdext.md), [ADR-009](adr/ADR-009-concurrencia-hilo-simulacion-y-kurobridge.md)).

---

### 2. Project Alice (`schombert/Project-Alice`)
**Qué es:** Reimplementación open-source de *Victoria 2* en C++ célebre por correr órdenes de magnitud más rápido que Clausewitz gracias a DOD, SoA, SIMD y su contenedor generado `dcon`.

- **Qué funciona:**
  - **Diseño Orientado a Datos (DOD) y Structure of Arrays (SoA):** Agrupar columnas contiguas por propiedad (todos los dueños, todas las poblaciones, todos los suministros) elimina el *pointer chasing* y satura la caché L1/L2/L3.
  - **Identificadores fuertemente tipados ("fat handles")** como `dcon::province_id` que impiden confundir un índice de provincia con uno de país en compilación.
  - **Renderizado GPU por lotes** y soporte limpio de proyecciones de mapa en shader sin reconstruir mallas en CPU.
- **Qué NO funciona / Qué evitar:**
  - Escribir tu propio **generador de código propietario estilo `DCONGENERATOR`** en CMake/C++: para 1 persona añade una capa extra de metaprogramación y debugging de código autogenerado innecesaria.
  - Escribir un motor gráfico OpenGL + UI completa desde cero (en Project Alice costó años de ingeniería gráfica/UI que a 1 dev le restarían todo el tiempo de diseño de juego).
- **Cómo implementarlo mejorado en Rust + Godot 4 para Total Horizon:**
  - En `kuro-core` obtenemos el 90% de los beneficios de `dcon` de forma idiomática y sin generadores externos: **newtypes densos (`LocationId(u32)`, `StateId(u16)`, `NationId(u16)`) + structs SoA planos (`Vec<T>`) + `rayon` + auto-vectorización SIMD** (reservando SIMD explícito solo si el profiler lo pide en `v1.0`), mientras Godot 4 resuelve el 3D/2D y la UI.

---

### 3. Paradox + Intel: Breakdown Técnico de *Imperator: Rome* (Jomini Gradient Borders)
**Qué es:** Arquitectura publicada por Intel y Paradox para dibujar fronteras nítidas con degradado suave en el motor Jomini usando Lookup Textures, Color Maps, Distance Fields y Jump Flooding Algorithm (JFA).

- **Qué funciona:**
  - **Indirección en 2 niveles en GPU:** (1) Textura estática `Province ID Lookup` (`Nearest`) → (2) `Color Map / LUT` dinámico pequeño que almacena color primario, secundario (ocupación) y borde/resaltado. Al cambiar de dueño o de modo de mapa solo subes unos kilobytes a la GPU.
  - **Unsigned Distance Fields (UDF)** para fronteras suaves, anti-aliased y degradados interiores a cualquier zoom con mínimo ancho de banda.
  - **Jump Flooding Algorithm (JFA)** en `O(log n)` pasadas para recalcular campos de distancia en GPU.
  - **Dirty Regions:** Limitar el recálculo de JFA solo a los bloques/regiones donde realmente cambió una frontera para evitar micro-stutters en guerras activas.
- **Qué NO funciona / Qué evitar:**
  - Recalcular el JFA de todo el mapa completo en cada captura de provincia (causa picos de frame-time en GPUs medias).
  - Implementar JFA en tiempo real por *Compute Shaders* en la semana 1 cuando el mapa MVP v0.1 solo tiene ~80 localizaciones y bordes estáticos conocidos.
- **Cómo implementarlo mejorado en Godot 4 Forward+ para Total Horizon:**
  - **En MVP `v0.1`:** Adoptamos desde el día 1 la **indirección en 2 texturas** (`map_ids.r16ui` + `Color LUT` con primario/secundario/resaltado) + **SDF de fronteras precalculado** en `tools/map-compiler` (0 ms de cómputo en GPU, bordes perfectos y degradados limpios vía `fwidth()`).
  - **En `v0.2` / `v0.3`:** Añadimos el paso de **Compute Shader JFA con *Dirty Regions*** en Godot 4 Forward+ (`RenderingDevice`) para degradados dinámicos nacionales estilo *Imperator / EU5* sin micro-stutters al cambiar fronteras en vivo.

---

### 4. Victoria 3 Dev Diary #76 (*Performance*) + Charlas CppCon/ACCU de Mathieu Ropert
**Qué es:** Diagnóstico real de Paradox sobre por qué los GSG modernos se atascan en CPU, memoria y renderizado, y cómo evolucionaron de Clausewitz (serial) a Jomini (grafos de tareas).

- **Qué funciona:**
  - **Nodos de Modificadores con *Dirty Flags*:** En lugar de recalcular cada día todos los bonos de leyes, edificios, tecnologías y eventos para cada país/estado, los modificadores se **cachean** y solo se recalculan en lote cuando se marca `dirty_modifiers[id] = true` (un cambio de ley, tech o construcción).
  - **Asignador de memoria `mimalloc`:** Reemplazar el asignador por defecto de Windows por `mimalloc` dio un **~4% de mejora gratis** en Victoria 3.
  - **Fusión agresiva de POPs pequeños (*Pop Merging*)** y separación de tareas por frecuencia (diario/semanal/mensual).
- **Qué NO funciona / Qué evitar:**
  - El **"ADN serial de juego de mesa"** descrito por Ropert: diseñar sistemas que leen y escriben libremente estado global mutuo y luego intentar paralelizarlos con un grafo de dependencias complejo al final (termina serializando los hilos por conflictos).
  - Dejar que el **render de texto del mapa, edificios 3D no instanciados o actualización de widgets UI ocultos** roben milisegundos de frame mientras la simulación corre.
- **Cómo implementarlo mejorado en Rust + Godot 4 para Total Horizon:**
  - Añadimos **`NationModifiers` / `StateModifiers` cacheados con *dirty flags*** en `kuro-core` (0 recálculo diario si nada cambió).
  - Activamos **`mimalloc`** como `#[global_allocator]` en Rust (3 líneas de código, mejora directa en Windows).
  - Respetamos el paralelismo **Gather-Compute-Scatter** desde `T-07`, `UiStore` solo actualiza paneles visibles ([ADR-011](adr/ADR-011-arquitectura-ui-reactiva-godot4-y-localizacion.md)) y todas las entidades del mapa usan `MultiMeshInstance3D` en lotes.

---

### 5. Factorio Friday Facts (FFF #204 Caché/Prefetching, FFF #415 Desyncs Multi-Hilo, Sleep States y Lockstep)
**Qué es:** El estándar mundial de simulaciones masivas deterministas de 60 UPS constantes.

- **Qué funciona:**
  - **Sleep States (Entidades Dormidas):** Factorio duerme máquinas inactivas y bloques sin cambios para saltarlos por completo en el bucle diario. En un GSG, durante la paz, el 80%+ de las localizaciones no tienen combate, ni marcha, ni cambios logísticos.
  - **Lockstep Determinista por Comandos:** Transmitir/grabar solo entradas del jugador + validar determinismo continuo.
  - **Lección de FFF #415 (Desyncs dependientes del número de núcleos):** Un bug oculto durante años ocurría solo cuando cambiaba el conteo de núcleos del procesador porque tareas en paralelo terminaban en orden distinto. **Probar determinismo con 1, 2, 4 y 8 hilos es obligatorio.**
- **Qué NO funciona / Qué evitar:**
  - **Software Prefetching manual (FFF #204):** En Factorio dio +6–10% porque perseguía punteros de entidades dispersas en el heap. En **Kuro Engine**, como ya usamos arreglos contiguos SoA, el *hardware prefetcher* de la CPU ya lo hace automáticamente; meter intrínsecos manuales de prefetch en Rust sería complejidad inútil.
  - Paralelizar sistemas diminutos donde el *overhead* de sincronización de hilos supera el cálculo (en MVP México de ~80 locs, varios bucles corren mejor en un solo hilo contiguo y solo escalan a `rayon` cuando `len > umbral`).
- **Cómo implementarlo mejorado en Rust (`kuro-core`) para Total Horizon:**
  - **Active Lists / Sleep States:** Mantener `active_combats: Vec<Combat>`, `moving_corps: Vec<CorpsId>`, `dirty_supply_regions: BitSet` y `dirty_modifiers: BitSet` para que el tick diario solo toque lo que realmente está activo (procesamiento por existencia).
  - **Gate FFF #415 en `kuro-headless`:** Test automático de determinismo comparando checksum `BLAKE3` con `RAYON_NUM_THREADS=1`, `2`, `4` y `8` ([ADR-012](adr/ADR-012-pruebas-benchmarking-balance-y-observabilidad.md)).

---

## NIVEL A — Mapas en Godot 4, Rust GSG y Jerarquía de Mapa

### 6. Europa Universalis V (*Tinto Talks*, *Tinto Maps #29 México* y Post-Lanzamiento 2025–2026)
**Qué es:** La evolución más reciente de Paradox (lanzado nov 2025): 27,000 localizaciones, POPs reales, Control/Proximidad, Mercados dinámicos, IOs, Situaciones y Automatización.

- **Qué funciona:**
  - **Jerarquía clara `Location → Province → Area`** y la genial **regla de auto-captura por Capital Provincial** (mata el micro aburrido de perseguir casillas vacías en guerra).
  - **Impasables que adoptan el color del dueño circundante** y **Corredores estratégicos** en las Sierras Madres de México.
  - **Control y Proximidad** (frena el *snowballing* irrealista al conquistar).
  - **Situaciones Dinámicas** (mejor que árboles de enfoque rígidos para 200+ años) y **Automatización delegable**.
- **Qué NO funciona / Qué evitar:**
  - **Exceso de granularidad y fatiga de menús:** 27,000 localizaciones + cientos de miles de micro-POPs fragmentados siguen causando *tick lag* tardío en 2025–2026 y una curva de aprendizaje abrumadora.
  - Replicar sus 6 niveles completos y economía hiper-granular en nuestro MVP simple.
- **Cómo implementarlo mejorado en Total Horizon:**
  - Mantenemos la **jerarquía limpia de 4 niveles** (`~80` locs en `v0.1` → `~195` locs en `v0.2` → 32 Estados → 8 Macrorregiones → Nación), la **auto-captura por Capital Estatal**, **impasables coloreables** y **Control Territorial simple**, descartando la micro-fragmentación de POPs y limitando el HUD MVP a **4 pestañas limpias**.

---

### 7. Prototipos Open-Source de Mapas Paradox en Godot 4 (`dementive/gsg`, `OneBogdan01/gs-map-editor`) y Shaders 3D↔2D
**Qué es:** Repositorios y plugins GDExtension de la comunidad de Godot 4 especializados en cargar y renderizar mapas tipo Paradox con lookup de provincias y bordes suavizados.

- **Qué funciona:**
  - Demuestran con código real en Godot 4 que el pipeline **`Province ID Texture (Nearest) + LUT + Shader de bordes`** corre a altísimo framerate en Godot.
  - **Filtros tipo HQX / suavizado en shader de bordes:** Cuando una textura de mapa raster se ve muy cerca, el suavizado estilo HQX o SDF evita bordes escalonados ("dientes de sierra") sin necesidad de texturas gigantes de 16K.
  - Transición suave de `PlaneMesh` con *vertex heightmap displacement* escalado por `(1.0 - zoom_progress)` para fundir relieve 3D con mapa plano 2D.
- **Qué NO funciona / Qué evitar:**
  - Depender de herramientas visuales externas de edición manual de mapas para Godot antes de tener el generador automático (`tools/map-compiler` es más reproducible y rápido para datos INEGI/CShapes).
  - Usar muestreo de muchos vecinos por píxel en el fragment shader sin SDF/HQX bien acotado (puede penalizar GPUs integradas en 4K).
- **Cómo implementarlo mejorado en Godot 4 para Total Horizon:**
  - Combinamos **SDF precalculado en `map-compiler`** (nítido a cualquier zoom en 1 solo *texture fetch* lineal) + **malla 3D única con `zoom_progress`** + *vertex displacement* de heightmap INEGI/CEM, logrando el look EU5 con costo mínimo de GPU ([ADR-004](adr/ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md)).

---

### 8. Proyectos GSG en Rust (`Clomclem/HOPE` y Ecosistema Rust GSG)
**Qué es:** Proyectos open-source de Grand Strategy en Rust (como `HOPE`, escrito con Rust + Bevy ECS + datos `.ron`).

- **Qué funciona:**
  - **Rust + `.ron` (Rusty Object Notation):** Expresividad tipada con `serde`, cero errores silenciosos de datos, seguridad de memoria en simulación multi-hilo y tiempos de ejecución nativos excelentes.
  - Validación fuerte en compilación para modelos económicos/territoriales.
- **Qué NO funciona / Qué evitar:**
  - **La trampa de ECS genérico (Bevy ECS) en juegos altamente relacionales:** Modelar relaciones tipo *"Cuerpo pertenece a Nación, está en Localización, dentro de Estado, atacando Localización vecina de Nación enemiga con Tratado X"* en un ECS puro obliga a malabares con `Entity` IDs, queries verbosos y migración de arquetipos.
  - **API churn de Bevy + falta de editor visual de UI/3D** para un solo desarrollador.
- **Cómo implementarlo mejorado en Total Horizon:**
  - Nos quedamos con lo mejor del ecosistema Rust (**Rust puro + `serde` + `.ron` + `rayon` + índices tipados**) pero **sin ECS genérico en `kuro-core`**: usamos **Tablas SoA Relacionales Explícitas (`WorldState`)**, muchísimo más directas, legibles para la IA y más rápidas para grafos y relaciones de estrategia.

---

### 9. Hearts of Iron IV (Clausewitz) + *Old World Blues* (México) vs. *Millennium Dawn*
**Qué es:** El referente rey de guerra/producción, junto con el contraste exacto entre un mod de México divertidísimo (*OWB*) y una advertencia de sobrecarga (*Millennium Dawn*).

- **Qué funciona (HOI4 + *Old World Blues* México):**
  - **Frentes, bolsas, líneas de producción con eficiencia e identidad de equipamiento** hacen que la guerra sea adictiva.
  - **Por qué *Old World Blues* hizo divertidísimo jugar en México:** Facciones regionales con identidad clara y rivalidades inmediatas, cuellos de botella geográficos naturales, **recorte valiente de mecánicas superfluas** y **menor conteo de unidades pero más memorables**, logrando campañas ágiles y rápidas.
- **Qué NO funciona / Qué evitar (*Millennium Dawn* + HOI4 *late game*):**
  - *Division spam* (miles de divisiones clonadas) y *stockpile bloat* (cientos de variantes obsoletas).
  - **El síndrome *Millennium Dawn*:** Meter macroeconomía de deuda hipercompleja, cientos de indicadores, 200 países ejecutando scripts diarios y menús gigantes encima de un juego de guerra — destruye el ritmo divertido y hunde los FPS.
- **Cómo implementarlo mejorado en Total Horizon:**
  - Copiamos el **ritmo ágil y la identidad regional de *OWB México*** (8 Bloques Regionales con rivalidades claras, pocos Cuerpos pero potentes, geografía con cuellos de botella reales), conservamos la **emoción del armamento y producción de HOI4**, y aplicamos tolerancia cero al *bloat* de *Millennium Dawn*.

---

## NIVEL B — Diseño de Juego Simple, IA y Sistemas Modernos

### 10. Age of History 3 & Civilization / Panzer Corps (Accesibilidad y Ritmo)
**Qué es:** Referentes de cómo hacer estrategia rápida, legible y libre de "fatiga de menús".

- **Qué funciona:**
  - ***Age of History 3*:** Demuestra que el ritmo tiempo-real-con-pausa puede sentirse **rápido y directo** si eliminas capas burocráticas innecesarias (construyes, reclutas y luchas en segundos).
  - ***Civilization*:** Excelente modularidad de UI, iconografía clara y sensación de progreso tangible al construir y desbloquear tecnologías.
  - ***Panzer Corps*:** Tarjeta de combate cristalina (ves al instante por qué ganas o pierdes: terreno, atrincheramiento, tipo de unidad) y enorme valor táctico del armamento.
- **Qué NO funciona / Qué evitar:**
  - El defecto principal de *Age of History 3*: **países "hoja en blanco" sin personalidad ni sabor** (todo se siente igual tras 20 minutos) y falta de profundidad logística/armamentística real.
- **Cómo implementarlo mejorado en Total Horizon:**
  - Adoptamos la **claridad inmediata de UI de *Civ* / *Panzer Corps*** (Regla de 3 clics, 4 pestañas en `v0.1`, tarjeta de combate transparente) y el **ritmo veloz de *AoH3***, pero llenamos el "vacío de personalidad" con nuestro **Diseñador Armamentístico** y los **Eventos vivos de México**.

---

### 11. Terra Invicta (Pavonis Interactive)
**Qué es:** Referente de geopolítica moderna y futura (2022–2100+), escalada nuclear, guerra híbrida y transición hacia la era espacial.

- **Qué funciona:**
  - **Escalera de Escalada Nuclear** (reemplaza el absurdo botón de "nuke sin consecuencias" por niveles claros de tensión que empujan hacia proxies, sanciones y guerra limitada).
  - **Transición orgánica a tecnologías del siglo XXI–XXII** (drones, energía avanzada, órbita) como extensión natural de la geopolítica.
- **Qué NO funciona / Qué evitar:**
  - **Microgestión repetitiva de agentes/consejeros cada 2 semanas** y una curva de entrada brutal con decenas de barras opacas.
- **Cómo implementarlo mejorado en Total Horizon:**
  - **Posponemos la Escalera Nuclear y Dominio Orbital a `v1.0` (Mapa Mundial)** para mantener `v0.1` súper ágil, pero dejamos en `kuro-core` los `CapabilityFlags` y el calendario `i64` abiertos. Cuando lleguen en `v1.0`, las operaciones encubiertas/espaciales serán **directivas estratégicas por presupuesto** (0 micro de agentes quincenales).

---

### 12. Dave Mark (GDC / *Behavioral Mathematics for Game AI* — Utility AI)
**Qué es:** Marco matemático profesional (*Infinite Axis Utility System — IAUS*) para construir IA transparente, adaptable y libre de `if/else` espagueti.

- **Qué funciona:**
  - **Consideraciones Normalizadas (`0.0 – 1.0`) con Regla de Veto (`0 = acción descartada`)** — en nuestro caso `0..=10_000` en `Fx64`.
  - **Curvas de Respuesta (*Response Curves*: lineal, cuadrática `x²`, sigmoide S)** que permiten moldear la urgencia de la IA desde datos `.ron` (ej. ignorar deuda baja, pero entrar en pánico fuerte al cruzar 70%).
  - **Factor de Compensación:** Corrige la penalización matemática al multiplicar varias consideraciones (`score_comp = score + (1 - score) * (1 - 1/N) * score`) para que acciones complejas compitan de forma justa contra acciones simples.
  - **Momentum / Inercia (*Hysteresis*, `+10–15%` al objetivo actual):** **Crucial en GSG** — elimina el clásico bug de la IA "titubeante" que mueve sus ejércitos ida y vuelta entre dos provincias cada día (*strobing*).
- **Qué NO funciona / Qué evitar:**
  - Crear un editor visual complejo de IAUS con cientos de ejes en `v0.1`.
- **Cómo implementarlo mejorado en Rust (`kuro-ai`) para Total Horizon:**
  - Implementamos un mini-módulo `utility.rs` de **~120 líneas en Rust puro `Fx64`** con: (1) consideraciones `0..=10_000`, (2) 4 curvas predefinidas (lineal, cuadrática, raíz, escalón), (3) factor de compensación y (4) **bono de Momentum `+12%`** para órdenes activas de frentes/construcción ([ADR-008](adr/ADR-008-ia-jerarquica-y-arquitectura-para-solo-dev-con-ia.md)).

---

## NIVEL C — Fundamentos de Ingeniería y Algoritmos

### 13. Mike Acton (*Data-Oriented Design and C++*, CppCon) y Richard Fabian (*Data-Oriented Design*)
**Qué es:** Los principios fundamentales de diseño de motores modernos orientados al hardware real (caché y ancho de banda de memoria).

- **Qué funciona:**
  - **Hot/Cold Splitting:** Separar estrictamente datos tocados cada día (`owner`, `supply`, `corps_loc`) de datos fríos (`name_key`, `lore`, `coords_label`) para no contaminar líneas de caché de 64 bytes.
  - **Existence-Based Processing (Procesamiento por Existencia):** En lugar de recorrer 15,000 localizaciones preguntando `if has_combat`, guardar solo las batallas vivas en un `Vec<ActiveCombat>` compacto con `swap_remove` al terminar — cero ramas desperdiciadas.
  - **Pensar en Transformaciones de Datos:** `Estado(t) + Comandos → Estado(t+1)`, ideal para Rust y pruebas unitarias.
- **Qué NO funciona / Qué evitar:**
  - Aplicar DOD fanático en **código frío** (carga de archivos `.ron`, pantallas de menú, preparación de snapshots de UI): ahí la claridad y mantenibilidad valen mucho más que ahorrar 2 microsegundos.
- **Cómo implementarlo mejorado en Rust (`kuro-core`) para Total Horizon:**
  - DOD estricto (`SoA`, *Hot/Cold*, *Existence-based active lists*) **solo en los bucles calientes** (`kuro-core`, `kuro-map`, `kuro-ai`); código idiomático, legible y cómodo en `kuro-data`, `kuro-save`, `tools/` y `client-godot/`.

---

### 14. Red Blob Games (Amit Patel)
**Qué es:** Referencia práctica #1 en generación poligonal de mapas (*Dual Mesh*, *Voronoi + Lloyd Relaxation*), pathfinding jerárquico y mapas de influencia.

- **Qué funciona:**
  - **Voronoi con 1–2 pasadas de *Lloyd Relaxation* restringido dentro de cada Estado:** En vez de agrupar 2,475 municipios de INEGI a mano produciendo polígonos feos o astillas diminutas, sembramos semillas en las capitales/ciudades reales de cada Estado mexicano, ejecutamos 1–2 iteraciones de *Lloyd Relaxation* recortadas por la frontera real del Estado INEGI y obtenemos **~80 localizaciones (`v0.1`) o ~195 (`v0.2`) orgánicas, limpias y visualmente preciosas en segundos**.
  - **Estructura Dual Mesh (Centros ↔ Aristas ↔ Vértices):** Da gratis tanto el grafo de adyacencia (`MapGraphCsr`) como las polilíneas exactas de frontera entre pares `(loc_a, loc_b)` para dibujar ríos y líneas de frente.
  - **Mapas de Influencia (Dijkstra Maps):** Arreglos planos `Vec<i32>` rapidísimos para que la IA entienda amenazas, frentes y rutas de suministro.
- **Qué NO funciona / Qué evitar:**
  - Generar continentes/países 100% procedurales aleatorios (en México queremos fronteras reales de los 32 Estados del INEGI, usando Voronoi/Lloyd **solo para subdividir limpiamente el interior de cada Estado**).
- **Cómo implementarlo mejorado en `tools/map-compiler` para Total Horizon:**
  - El compilador carga los **32 polígonos estatales reales del INEGI** y subdivide automáticamente cada estado con **Voronoi con semillas de ciudades reales + 1 pasada de Lloyd Relaxation** (respetando crestas impasables de Sierra Madre desde CEM) → mapa limpio, orgánico y reproducible en 1 comando ([ADR-003](adr/ADR-003-jerarquia-mapa-estilo-eu5-mexico-simplificado.md)).

---

### 15. Paradox Jomini Tooling & Modding (Hot-Reload, Consola y Explorer)
**Qué es:** El ecosistema de herramientas internas (`-debug_mode`, consola, *Script Explorer*, `gui_reload`, `observe`, `script_docs`) que hace que iterar en CK3/Vic3/EU5 sea rapidísimo.

- **Qué funciona:**
  - **Modo Debug (`F1` Consola mínima):** Ejecutar comandos en vivo (`observe`, `add_money`, `fire_event <id>`, `reload_data`, `win_war`, `toggle_ai`) sin reiniciar el juego ni esperar 10 años para probar un evento o tratado de paz.
  - **Tooltips de depuración:** Al activar modo debug, pasar el ratón muestra `loc_id`, `state_id`, `supply` y `ai_score` directamente en pantalla.
  - **Hot-reload de datos `.ron` y shaders `.gdshader`:** Godot ya hace hot-reload de shaders y escenas; añadir un comando `KuroCommand::ReloadData` para recargar tablas de eventos/armas/balance en caliente multiplica por 5x la velocidad de pulido.
- **Qué NO funciona / Qué evitar:**
  - Construir un *Script Explorer* completo con lenguaje propio, editor visual de nodos o servidor LSP antes de tener el MVP terminado.
- **Cómo implementarlo mejorado en Total Horizon:**
  - Incluimos desde el MVP `v0.1` un **Panel Debug ultraligero con tecla `F1`** (~100 líneas en Godot + 6 comandos en `KuroCommand`: `observe`, `reload_data`, `fire_event`, `give_resources`, `toggle_debug_ids`, `dump_checksum`). Cuesta **media tarde** y te ahorra **semanas** de pruebas manuales.

---

## Matriz Maestra de Decisiones (Qué Entra Cuándo y Qué Se Descarta)

| Técnica / Patrón (Origen) | **MVP `v0.1` (Base)** | **`v0.2` / `v0.3` (Expansión MX)** | **`v1.0+` (Mundo 1900–2100+)** | **Descartado** |
| :--- | :---: | :---: | :---: | :---: |
| Godot 4 + GDExtension nativo + Picking O(1) (*OpenVic*) | ✅ Adoptar | — | — | — |
| SoA + Newtypes densos + Hot/Cold Splitting (*Project Alice / Acton*) | ✅ Adoptar | — | — | — |
| Generador de código custom tipo `dcon` (*Project Alice*) | — | — | — | ❌ Sobre-ingeniería |
| Indirección 2 texturas (`ID Map + Color LUT`) (*Imperator / Intel*) | ✅ Adoptar | — | — | — |
| SDF de fronteras precalculado (*Imperator / Godot GSG*) | ✅ Adoptar | — | — | — |
| JFA Compute Shader en vivo + *Dirty Regions* (*Imperator / Intel*) | — | ✅ `v0.2/v0.3` | ✅ Escala total | — |
| Modificadores cacheados con *Dirty Flags* (*Vic3 DD #76*) | ✅ Adoptar | — | — | — |
| Asignador global `mimalloc` en Rust (*Vic3 DD #76*) | ✅ Adoptar (3 líneas) | — | — | — |
| Sleep States / Active Lists (*Factorio / Fabian*) | ✅ Adoptar | — | — | — |
| Test determinismo multi-núcleo `1==2==4==8` (*Factorio FFF #415*) | ✅ Adoptar | — | — | — |
| Software Prefetching manual (*Factorio FFF #204*) | — | — | — | ❌ Innecesario con SoA |
| Jerarquía EU5 + Auto-captura Capital + Impasables (*EU5*) | ✅ Adoptar (~80 locs) | ✅ ~195 locs + mar | ✅ ~15k locs | — |
| ECS genérico en núcleo de simulación (*HOPE / Bevy*) | — | — | — | ❌ Peor para datos relacionales |
| Ritmo ágil + identidad regional + pocos Cuerpos (*OWB / AoH3 / Panzer*) | ✅ Adoptar | — | — | — |
| Macroeconomía/scripts diarios masivos (*Millennium Dawn*) | — | — | — | ❌ Destruye ritmo y FPS |
| Utility AI: Curvas + Compensación + Momentum (*Dave Mark*) | ✅ Adoptar (~120 LOC) | ✅ Mapas influencia | ✅ Teatros globales | — |
| Voronoi + Lloyd dentro de 32 Estados INEGI (*Red Blob Games*) | ✅ Adoptar (`map-compiler`) | ✅ Refinar ~195 | ✅ Subregiones | — |
| Escalera Nuclear + Dominio Orbital (*Terra Invicta*) | — | — | ✅ Adoptar en `v1.0` | ❌ Micro de agentes |
| Consola Debug `F1` (`observe`, `fire_event`, `reload_data`) (*Jomini*) | ✅ Adoptar (simple) | ✅ Hot-reload mods | ✅ Docs dump | ❌ Script Explorer pesado |
| SIMD manual con intrínsecos AVX2/NEON (*Project Alice*) | — | — | ⚠️ Solo si perfilado | ❌ Prematuro en `v0.1` |

---

## Alertas de Sobre-Ingeniería para 1 Dev + IA (Qué NO Hacer Demasiado Pronto)

Estas 7 trampas parecen "buena ingeniería", pero son las que paralizan proyectos de 1 sola persona. Nuestra arquitectura las **deja posibles sin reescritura**, pero **prohíbe construirlas antes de necesitarlas**:

1. **No escribir intrínsecos SIMD manuales (`std::arch`) en `v0.1`:** El diseño SoA ya permite auto-vectorización del compilador LLVM y en ~80 localizaciones el tick dura microsegundos. Solo usa SIMD manual si `tracy` demuestra un cuello de botella real en `v1.0` (15,000 localizaciones).
2. **No escribir *software prefetching* manual (Factorio FFF #204):** Solo sirve cuando persigues punteros dispersos en el heap; los arreglos contiguos SoA ya explotan el *hardware prefetcher*.
3. **No implementar JFA Compute Shaders dinámicos antes de `v0.2`:** En `v0.1` el SDF precalculado + LUT dinámica en fragment shader ya entrega bordes limpios y colores políticos instantáneos con una fracción del código y cero bugs de barreras Vulkan.
4. **No crear un generador de código estilo `dcon` ni un ECS custom:** Structs SoA planos en Rust + `#[derive(Serialize, Deserialize)]` son directos, auditables por la IA y 10x más rápidos de mantener.
5. **No paralelizar bucles diminutos a la fuerza:** Con 80 localizaciones y 8 naciones en `v0.1`, lanzar un `par_iter()` de `rayon` puede ser *más lento* que un `iter()` simple por costo de *fork-join*. **Regla práctica:** usa un umbral `const PAR_THRESHOLD: usize = 256;` — en `v0.1` corre en 1 hilo ultracontiguo, y al pasar a `v0.2`/`v1.0` se paraleliza automáticamente sin cambiar código (y los tests de `kuro-headless` prueban `rayon` forzando `PAR_THRESHOLD = 1` en tests de determinismo!).
6. **No construir un editor de mapas visual en Godot ni un *Script Explorer* gigante:** Usa `tools/map-compiler` (CLI reproducible con Voronoi+Lloyd sobre INEGI) y la consola mínima `F1` (~6 comandos).
7. **No integrar Luau/WASM ni Fluent `.ftl` completo antes de `v0.2`:** En `v0.1`, `.ron` + triggers compilados a bytecode + tabla de textos `es.ron` cubren el 100% de las necesidades con 10x menos código.

---

## Ajustes Concretos Aplicados a Nuestros ADRs y PRD tras Esta Investigación

Derivado directamente de este análisis, aplicamos **6 mejoras quirúrgicas** (sin inflar el alcance de 22 tareas del Lean MVP `v0.1`):
1. **`ADR-002`:** Incorporar **Modificadores Cacheados con *Dirty Flags*** (Vic3 DD #76), **Active Lists / Sleep States** (Factorio / Fabian), **`mimalloc`** global allocator y **umbral `PAR_THRESHOLD`** para no pagar overhead de `rayon` en colecciones pequeñas.
2. **`ADR-003`:** Adoptar **Voronoi con semillas de ciudades reales + 1–2 pasadas de *Lloyd Relaxation*** recortado dentro de los 32 Estados INEGI (Red Blob Games) para generar las ~80 (`v0.1`) y ~195 (`v0.2`) localizaciones orgánicas y el *Dual Mesh* automáticamente.
3. **`ADR-004`:** Formalizar la **indirección en 2 texturas** estilo *Imperator/Intel* (`map_ids.r16ui` → `Color LUT` con primario/secundario/resaltado) + SDF precalculado en `v0.1` y **Compute JFA con *Dirty Regions*** en `v0.2/v0.3`.
4. **`ADR-008`:** Incorporar las **4 reglas matemáticas de Dave Mark** en `kuro-ai` (~120 líneas en `Fx64`): Consideraciones normalizadas con veto `0`, Curvas de Respuesta, Factor de Compensación y **Momentum (`+12%`)** anti-*strobing*.
5. **`ADR-012`:** Reforzar el Gate de Determinismo al estilo **Factorio FFF #415** (`RAYON_NUM_THREADS=1 == 2 == 4 == 8`) y añadir la **Consola Debug mínima `F1`** estilo Jomini (`observe`, `reload_data`, `fire_event`, `give_resources`, `toggle_debug_ids`, `dump_checksum`).
6. **`PRD.md` (v3.0) y `PLAN-FASES-Y-TAREAS.md`:** Mantener intacto el alcance de **22 tareas (~10–12 semanas)** añadiendo estas micro-mejoras de alto retorno dentro de las tareas existentes (`T-07`, `T-08`, `T-09`, `T-10`, `T-20`, `T-21`).
