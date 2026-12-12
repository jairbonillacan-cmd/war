# Plan Maestro de Fases y Tareas Pulibles — Total Horizon (MVP México)

> **Desarrolladora:** Devand · **Juego:** Total Horizon · **Motor:** Kuro Engine  
> **Ritmo realista calculado para:** **1 Desarrollador + Asistentes de IA** (~20–30 h/semana efectivas, priorizando **pulido real** sobre velocidad caótica).  
> **Duración realista del MVP completo (`v0.9`):** **~32 semanas (8 meses)** divididas en **9 Fases (Fase 0 a Fase 8)** y **48 Tareas Atómicas (`T-01` a `T-48`)**.  
> **Regla de Oro de Ejecución:** **No inicies la tarea `T-(N+1)` hasta que `T-N` cumpla su *Polish Gate* y `tools/verify.ps1` pase en verde.**

---

## Mapa General de Fases y Cortes del MVP

```mermaid
flowchart TB
    subgraph C1["CORTE 1: Vertical Slice v0.3 (Semanas 1–13) — Mapa 3D/2D + Guerra Terrestre"]
        F0["Fase 0 (Sem 1–2)\nCimientos y Puente KuroBridge\nT-01 a T-05"] --> F1["Fase 1 (Sem 3–5)\nNúcleo Kuro Engine Headless\nT-06 a T-10"]
        F1 --> F2["Fase 2 (Sem 6–9)\nGIS México + Mapa 3D↔2D EU5\nT-11 a T-16"]
        F2 --> F3["Fase 3 (Sem 10–13)\nGuerra Terrestre, Frentes y Logística\nT-17 a T-22"]
    end

    subgraph C2["CORTE 2: MVP Core v0.6 (Semanas 14–25) — País, Armamento, Política, Eventos e IA"]
        F4["Fase 4 (Sem 14–17)\nArmamento, Producción, Edificios y Tech\nT-23 a T-28"] --> F5["Fase 5 (Sem 18–21)\nPolítica Interna, Paz y 5 Potencias Externas\nT-29 a T-34"]
        F5 --> F6["Fase 6 (Sem 22–25)\nMotor de Eventos MX + Utility AI\nT-35 a T-39"]
    end

    subgraph C3["CORTE 3: MVP Pulido v0.9 (Semanas 26–32) — Aire/Mar, Saves, 4 Escenarios y Beta"]
        F7["Fase 7 (Sem 26–28)\nAéreo/Naval Costero, Saves y Pulido UX\nT-40 a T-44"] --> F8["Fase 8 (Sem 29–32)\nEscenarios, Stress 2100+, Mod SDK y Beta\nT-45 a T-48"]
    end

    F3 --> F4
    F6 --> F7
```

---

## FASE 0 (Semanas 1–2): Cimientos, Workspace y Puente `KuroBridge`

**Objetivo:** Tener compilando en un clic el monorepo Rust + Godot 4 con pruebas automáticas, lints estrictos y un primer "Hola Mundo" reactivo pasando datos del hilo Rust a Godot.

- [ ] **`T-01` — Verificación de entorno y esqueleto del Workspace Rust** *(1–2 días)*
  - **Alcance:** Crear `Cargo.toml` workspace y crates iniciales (`kuro-types`, `kuro-map`, `kuro-data`, `kuro-core`, `kuro-ai`, `kuro-script`, `kuro-save`, `kuro-headless`, `kuro-godot`). Configurar `#![deny(clippy::unwrap_used, clippy::float_arithmetic)]` en crates de simulación.
  - **Polish Gate:** `cargo check --workspace` y `cargo clippy --workspace` pasan con 0 advertencias.
- [ ] **`T-02` — Scripts de automatización local (`dev-build` y `verify`)** *(1 día)*
  - **Alcance:** Crear `tools/dev-build.ps1` (compila `kuro-godot` y copia la `.dll` a `client-godot/bin/`) y `tools/verify.ps1` (corre `fmt --check`, `clippy`, `cargo test`).
  - **Polish Gate:** Ejecutar `tools/verify.ps1` termina en < 15 segundos en verde.
- [ ] **`T-03` — Proyecto Godot 4.6+ base + Tema táctico inicial** *(2 días)*
  - **Alcance:** Crear `client-godot/project.godot` (Forward+, escalado `canvas_items`), archivo `.gdextension`, tema inicial `themes/kuro_tactical.tres`, estructura de carpetas `scenes/map/`, `scenes/ui/`, `shaders/` y `scripts/autoload/UiStore.gd`.
  - **Polish Gate:** El proyecto abre sin errores en Godot 4 y reconoce la extensión nativa de `kuro-godot`.
- [ ] **`T-04` — Arquitectura de concurrencia (`SimWorkerThread` + `ArcSwap<FrameSnapshot>`)** *(2–3 días)*
  - **Alcance:** Implementar el hilo de trabajo en `kuro-godot` según [ADR-009](adr/ADR-009-concurrencia-hilo-simulacion-y-kurobridge.md): canal `KuroCommand` (Pause, SetSpeed, Ping) + publicación lock-free de `FrameSnapshot`.
  - **Polish Gate:** Test unitario confirma 0% CPU en pausa y latencia de comando < 5 ms.
- [ ] **`T-05` — Prueba viva punta a punta (`KuroBridge` ↔ HUD mínimo)** *(2 días)*
  - **Alcance:** Escena principal de Godot mostrando la fecha simulada que avanza desde Rust (Pausa con `Espacio`, Velocidades `1–5`), FPS en vivo y tiempo del último tick en microsegundos.
  - **Polish Gate:** 120 FPS estables cambiando velocidades sin ningún tirón ni bloqueo de ventana.

---

## FASE 1 (Semanas 3–5): Núcleo de Kuro Engine Headless (SoA, `Fx64` y Determinismo)

**Objetivo:** Construir y blindar matemáticamente la columna vertebral de datos de **Kuro Engine** antes de tocar arte o mecánicas pesadas.

- [ ] **`T-06` — Tipos base (`Fx64`, IDs densos, Calendario `i64` y PRNG determinista)** *(2–3 días)*
  - **Alcance:** Implementar en `kuro-types`: `Fx64` (escala `10_000`, aritmética saturada, porcentajes, lerp), `LocationId`, `StateId`, `MacroRegionId`, `NationId`, `CorpsId`, `SimDate(i64)` (1900 → ∞) y PRNG determinista.
  - **Polish Gate:** 100% de tests unitarios cubriendo casos extremos de `Fx64` (saturación, división por cero protegida, años 1900 a 2500).
- [ ] **`T-07` — Grafo CSR (`kuro-map`) y Pathfinding A\* / HPA\*** *(3–4 días)*
  - **Alcance:** Implementar `MapGraphCsr` (offsets, vecinos, costos de terreno, bitflags `BIT_RIVER`, `BIT_STRAIT`, `BIT_IMPASSABLE`, `BIT_RAIL`) + algoritmo de rutas respetando territorio aliado/enemigo e impasables.
  - **Polish Gate:** Ruta válida sobre un grafo de 15,000 nodos en < 0.2 ms; 0 rutas cruzando localizaciones impasables.
- [ ] **`T-08` — `WorldState` SoA + Planificador Multi-Frecuencia Paralelo** *(3–4 días)*
  - **Alcance:** Tablas SoA base (`LocationHot`, `StateTable`, `NationTable`, `PopCohortTable`) en `kuro-core` + scheduler Diario / Semanal / Mensual / Anual con patrón *Gather-Compute-Scatter* en `rayon` ([ADR-002](adr/ADR-002-motor-dod-soa-y-determinismo-fx64.md)).
  - **Polish Gate:** Test de invariantes post-tick pasa tras 10 años simulados.
- [ ] **`T-09` — Cargador de Datos `.ron` con Validación Rica (`kuro-data`)** *(2–3 días)*
  - **Alcance:** Esquemas `.ron` para terrenos, eras, escenarios y mapa + cargador que valida referencias cruzadas e informa archivo y campo exacto ante errores (cero `unwrap()`).
  - **Polish Gate:** Un archivo `.ron` corrupto a propósito devuelve un error humano legible sin crashear.
- [ ] **`T-10` — `kuro-headless`: Gate de Determinismo y Benchmark Oficial** *(2–3 días)*
  - **Alcance:** CLI `kuro-headless` corriendo: (a) test `1 hilo == N hilos` con checksum `BLAKE3`, (b) benchmark de 10 años en escala MVP México (~250 nodos) y escala Mundial sintética (15,000 nodos).
  - **Polish Gate:** Cumple `NFR-01` (**< 0.25 ms/día** México; **< 1.5 ms/día** Mundo) y checksum 100% idéntico.

---

## FASE 2 (Semanas 6–9): Pipeline GIS de México y Mapa Híbrido 3D ↔ 2D Estilo EU5

**Objetivo:** **Hito Visual #1** — Volar sobre un mapa 3D/2D real, hermoso y ultrarrápido de México con sus 32 estados, ~195 localizaciones, Sierras Madres, costas y 6 modos de mapa.

- [ ] **`T-11` — Descarga de datos oficiales INEGI + CEM y `tools/map-compiler` (Parte 1: Polígonos)** *(4–5 días)*
  - **Alcance:** Ingerir **Marco Geoestadístico INEGI** (32 estados + municipios) y generar `data/maps/mexico/regions_merge.ron` agrupando municipios en **~195 localizaciones tácticas** equilibradas + ~12 impasables + ~10 corredores + ~30 zonas marítimas + cruces del Mar de Cortés ([ADR-003](adr/ADR-003-jerarquia-mapa-estilo-eu5-mexico-simplificado.md)).
  - **Polish Gate:** Cada uno de los 32 estados tiene capital válida, grafo conexo (incluyendo Baja California vía cruces marítimos) y cero "huecos" o píxeles huérfanos.
- [ ] **`T-12` — `tools/map-compiler` (Parte 2: Relieve CEM, Texturas ID/SDF y Polilíneas)** *(3–4 días)*
  - **Alcance:** Rasterizar proyección equirectangular recortada de México a `map_ids.r16ui` (`4096×2048`), recortar `heightmap.r16` (INEGI CEM / SRTM), generar textura **SDF de fronteras** (distinguiendo costa, frontera estatal y localización) y exportar polilíneas compartidas para frentes.
  - **Polish Gate:** Carga completa del mapa compilado desde Rust en < 100 ms; altura real visible en Sierra Madre y Eje Neovolcánico.
- [ ] **`T-13` — Shader Híbrido 3D ↔ 2D (`map_surface.gdshader`) + Agua 3D** *(4–5 días)*
  - **Alcance:** Implementar el terreno 3D desplazado por heightmap que se aplana suavemente (`zoom_progress: 0 → 1`) hacia mapa cartográfico 2D limpio, con coloreado por `ID Map + LUT` desde Rust, sombras direccionales, bordes SDF anti-aliased y plano de agua del Golfo/Pacífico ([ADR-004](adr/ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md)).
  - **Polish Gate:** Transición 3D ↔ 2D completamente fluida sin *popping*, fronteras nítidas a cualquier zoom y >= 60–120 FPS.
- [ ] **`T-14` — Cámara Estratégica Pulida + Picking 3D Preciso** *(3 días)*
  - **Alcance:** Cámara con pan `WASD`/borde/arrastre medio, zoom hacia el cursor, inclinación automática vinculada a `zoom_progress`, límites de mapa suaves y algoritmo de *picking* 3D en 2 pasos (raymarch sobre heightmap + lookup O(1)).
  - **Polish Gate:** Hacer clic sobre picos montañosos altos en vista 3D inclinada selecciona exactamente la localización bajo el cursor con 100% precisión.
- [ ] **`T-15` — Los 6 Modos de Mapa (Teclas `1–6`) + Etiquetas Cartográficas Dinámicas** *(3 días)*
  - **Alcance:** Generación de LUT en Rust para los 6 modos (*Político, Terreno, Suministro, Control, Economía, Población*) + nombres de facciones/estados en el mapa que escalan y se atenúan limpiamente con el zoom.
  - **Polish Gate:** Cambiar de modo de mapa con `1–6` responde en < 1 ms y cada modo se lee sin esfuerzo visual.
- [ ] **`T-16` — Inspector de Localización/Estado + Barra Superior Reactiva (`UiStore`)** *(3 días)*
  - **Alcance:** Construir `hud_root.tscn`, barra superior de 6 indicadores y panel contextual inferior que al hacer clic en cualquier lugar de México muestra: *Localización, Estado, Terreno, Capital, Recursos, Control, Población y Dueño* con `TooltipManager` inicial.
  - **Polish Gate:** **Hito 1 alcanzado** — Puedes explorar todo México en 3D/2D con UI limpia, estable y sin lags.

---

## FASE 3 (Semanas 10–13): Guerra Terrestre Core, Frentes y Logística *(Cierre Corte 1 — `v0.3`)*

**Objetivo:** **Hito Jugable #2 (Vertical Slice)** — Dirigir ejércitos en México, trazar frentes, cortar suministros, embolsar enemigos y conquistar Estados enteros.

- [ ] **`T-17` — Modelo de Cuerpos Operacionales y Movimiento sobre el Mapa** *(3–4 días)*
  - **Alcance:** `CorpsTable` SoA en `kuro-core` (3–6 brigadas), órdenes de movimiento (clic derecho + Shift-cola), velocidad modulada por terreno/infraestructura, y renderizado en Godot con `MultiMeshInstance3D` (modelos 3D simples cerca ↔ fichas OTAN 2D lejos) + interpolación suave de marcha.
  - **Polish Gate:** Seleccionar caja de Cuerpos y enviarlos de Monterrey a CDMX se ve suave en 3D y 2D sin atravesar montañas impasables.
- [ ] **`T-18` — Motor de Combate Terrestre y Tarjeta de Batalla** *(4–5 días)*
  - **Alcance:** Implementar todas las fórmulas de combate de [PRD `FR-02.2`](PRD.md) (ataque blando/duro, defensa, atrincheramiento diario, terreno, ríos, flanqueo, organización/fuerza, retirada y rendición por embolsamiento) + ícono de batalla en mapa y Tarjeta de Combate limpia.
  - **Polish Gate:** Combates en montaña/río muestran claramente cada modificador en tooltip; embolsar a un enemigo lo obliga a rendirse entregando equipo.
- [ ] **`T-19` — Regla EU5 de Ocupación y Auto-Captura por Capital Estatal** *(2–3 días)*
  - **Alcance:** Ocupación con franjas diagonales en shader, verificación de Fortificaciones activas y captura automática tras 12 días al tomar la Capital Estatal ([ADR-003](adr/ADR-003-jerarquia-mapa-estilo-eu5-mexico-simplificado.md)).
  - **Polish Gate:** Conquistar Guadalajara sin fuertes secundarios captura Jalisco limpiamente sin micro tedioso; un fuerte en Puerto Vallarta frena la captura hasta ser tomado.
- [ ] **`T-20` — Logística Ferroviaria/Portuaria (Dijkstra Incremental)** *(3–4 días)*
  - **Alcance:** Flujo de suministros desde Capital, Hubs Logísticos y Puertos por el grafo CSR (solo recalculado en regiones *dirty*), penalizaciones de combate por desabasto y visualización clara en el Modo de Mapa `3` (Suministro).
  - **Polish Gate:** Cortar un ferrocarril clave cambia a rojo el suministro enemigo en el mapa y debilita visiblemente su ofensiva.
- [ ] **`T-21` — Frentes Visuales en 3D/2D + Frente Asistido** *(4–5 días)*
  - **Alcance:** Renderizado de cintas de frente sobre el relieve (`FrontlineRibbonMesh`, [ADR-004](adr/ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md)) + sistema de Frente Asistido: asignar Cuerpos a una frontera enemiga con postura (`Defender / Avanzar / Ofensiva Total`).
  - **Polish Gate:** Un jugador puede pelear tanto moviendo Cuerpos manualmente como delegando un frente entero con 2 clics.
- [ ] **`T-22` — Pulido del Corte 1 (`v0.3` Vertical Slice Jugable)** *(3 días)*
  - **Alcance:** Escenario jugable mínimo de guerra (*Norte vs. Altiplano* o *8 Bloques* con IA táctica defensiva básica), corrección de bugs visuales/combate y validación de rendimiento (`tools/verify.ps1`).
  - **Polish Gate:** **CORTE 1 (`v0.3`) CERRADO** — Una guerra de prueba de 30 minutos en México es genuinamente divertida y fluida.

---

## FASE 4 (Semanas 14–17): Desarrollo Armamentístico, Producción, Construcción y Tecnología

**Objetivo:** **Hito #3** — Construir y mejorar tu país en los 32 Estados, investigar en 6 ramas, diseñar tus propias armas y equipar a tus ejércitos.

- [ ] **`T-23` — Economía de 6 Recursos, Cohortes POP y Presupuesto Base** *(3–4 días)*
  - **Alcance:** Implementar en `kuro-core` los 6 recursos (*Dinero, Alimentos, Acero, Petróleo/Energía, Manufactura/Chips, Manpower*), 4 estratos POP por Estado y cálculo mensual de impuestos/crecimiento/consumo.
  - **Polish Gate:** Simulación económica de 20 años estable sin déficits absurdos ni explosión numérica.
- [ ] **`T-24` — Sistema de Construcción de los 10 Edificios + Pestaña `Construcción`** *(4–5 días)*
  - **Alcance:** Cola de construcción por Estado/Localización para los 10 edificios del PRD (`FR-05`), costos/tiempos en `.ron`, pestaña `construction_panel.tscn` (<= 2 clics para construir en cualquier Estado) y marcadores visuales 3D de progreso en el mapa.
  - **Polish Gate:** Construir fábricas, ferrocarriles y fuertes en Nuevo León o Veracruz se refleja al instante en producción, suministro y apariencia del mapa.
- [ ] **`T-25` — Familias de Armamento, Stockpile Consolidado y Líneas de Producción** *(3–4 días)*
  - **Alcance:** Implementar las 6 familias de armas en `.ron`, matriz de inventario consolidada anti-bloat ([ADR-005](adr/ADR-005-guerra-cuerpos-y-desarrollo-armamentistico.md)), líneas de producción militar con eficiencia progresiva (`30% → 100%`) y refuerzo automático de equipamiento a los Cuerpos en campaña.
  - **Polish Gate:** Un Cuerpo que pierde tanques en batalla los repone desde tus fábricas militares; si falta Acero aparece alerta clara con penalización gradual.
- [ ] **`T-26` — Diseñador Armamentístico de 4 Ejes + Módulos Especiales (`weapons_panel.tscn`)** *(4–5 días)*
  - **Alcance:** Sistema completo de creación de Modelos Nacionales con nombre propio, 4 barras (`Potencia, Protección, Movilidad, Producción en Masa`), 1–2 módulos especiales, gasto de Puntos de Diseño y cambio limpio de modelo en líneas de producción.
  - **Polish Gate:** Diseñar un *"Tanque Jaguar Mk.II"* o *"Fusil Mondragón-48"* toma < 30 segundos, muestra vista previa clara de estadísticas/costo y marca una diferencia real en batalla.
- [ ] **`T-27` — Árbol Tecnológico 1900–2100+ (6 Ramas) + Doctrinas Militares** *(4 días)*
  - **Alcance:** Grafo tecnológico en `data/tech/*.ron` cubriendo 4 bloques generacionales de MVP (1900, 1940, 1990, 2030+) + nodos repetibles post-2100 + 4 Doctrinas Militares + interfaz visual `tech_panel.tscn`.
  - **Polish Gate:** Investigar una tecnología desbloquea en caliente una nueva generación de arma, módulo o edificio en la UI sin reiniciar.
- [ ] **`T-28` — Plantillas de Cuerpos y Reclutamiento (`army_panel.tscn`)** *(3 días)*
  - **Alcance:** Editor simple de plantillas de Cuerpo (3–6 brigadas), cola de entrenamiento vinculada a `Manpower` + `Stockpile` y despliegue directo en cualquier Estado integrado.
  - **Polish Gate:** **Hito 3 alcanzado** — Ciclo completo *Construir País → Investigar → Diseñar Arma → Fabricar → Reclutar Cuerpo → Combatir*.

---

## FASE 5 (Semanas 18–21): Política Interna, Diplomacia en Mapa y 5 Potencias Internacionales

**Objetivo:** **Hito #4** — Darle alma de Estado real a tu país y abrir el tablero internacional desde México.

- [ ] **`T-29` — 6 Leyes Nacionales, Presupuesto de 4 Barras y Deuda/Bancarrota Controlada** *(3–4 días)*
  - **Alcance:** Leyes en `data/politics/laws.ron`, sliders de Presupuesto (*Defensa, Desarrollo, Ciencia, Bienestar*), cálculo de intereses de deuda y regla de Reestructuración de Deuda ([PRD `FR-04.2`](PRD.md)).
  - **Polish Gate:** Subir impuestos o pasar a Economía de Guerra cambia ingresos, producción y aprobación al instante con tooltips claros.
- [ ] **`T-30` — 5 Bloques de Poder, 4 Ministros Activos y Control Territorial EU5** *(4 días)*
  - **Alcance:** Simulación mensual de Influencia/Aprobación de los 5 Bloques (con bonos >= 70 y alertas de crisis < 25), asignación de Directivas Activas a los 4 Ministros y convergencia de `Control Territorial (0–100%)` en cada Estado + `politics_panel.tscn`.
  - **Polish Gate:** Conquistar un Estado empieza en ~25% Control y asignar al Ministro del Interior + construir ferrocarril lo integra visiblemente en el Modo de Mapa `4`.
- [ ] **`T-31` — Diplomacia entre Facciones en Mapa** *(3–4 días)*
  - **Alcance:** Relaciones bilaterales, Tratado Comercial, Pacto de No Agresión, Acceso Militar, Alianza Militar, Garantía, Envío de Armas y Declaración de Guerra con alertas claras.
  - **Polish Gate:** Aliarte con un bloque vecino lo suma correctamente a tu guerra con acceso militar y frentes coordinados.
- [ ] **`T-32` — Puntuación de Guerra (*Warscore*), Capitulación y Conferencia de Paz** *(4–5 días)*
  - **Alcance:** Cálculo transparente de `Warscore (0–100%)`, capitulación automática al 75% de Puntos de Victoria y pantalla de **Conferencia de Paz** con selección visual de Estados en el mapa (anti-bordergore), *Estado Satélite*, *Desmilitarizar* y *Reparaciones*.
  - **Polish Gate:** Puedes cerrar una guerra limpiamente anexando Estados en el mapa o creando un aliado satélite sin bugs de fronteras rotas.
- [ ] **`T-33` — Tablero de 5 Actores Internacionales (*Off-Map*)** *(4 días)*
  - **Alcance:** Implementar `TerritoryPresence::OffMap` ([ADR-007](adr/ADR-007-diplomacia-internacional-y-actores-externos-mvp.md)) para *EE.UU., Europa, Bloque Asiático/Euroasiático, LatAm y ONU/Mercados*: compra/venta de armas, compra de licencias tecnológicas, préstamos, tratados comerciales y sanciones + `diplomacy_panel.tscn`.
  - **Polish Gate:** Comprar tanques o una licencia de aviación a Europa/EE.UU. entrega equipo o acelera I+D de inmediato y modifica relaciones internacionales.
- [ ] **`T-34` — Pulido de Integración Política ↔ Guerra ↔ Economía** *(2 días)*
  - **Alcance:** Ajuste de costos en Poder Político, tiempos de tregua y pruebas de flujo de 3 clics en todas las pestañas.
  - **Polish Gate:** **Hito 4 alcanzado** — Política interna, economía, armamento, guerra y diplomacia internacional funcionan como un solo organismo vivo.

---

## FASE 6 (Semanas 22–25): Motor de Eventos de México + Inteligencia Artificial Competitiva *(Cierre Corte 2 — `v0.6`)*

**Objetivo:** **Hito #5 (MVP Core Jugable)** — México cobra vida con eventos memorables y una IA inteligente que te reta en guerra, industria y diplomacia.

- [ ] **`T-35` — Compilador de Triggers Bytecode y Runtime de Eventos (`kuro-script`)** *(4 días)*
  - **Alcance:** Implementar el compilador de árboles booleanos `.ron` → opcodes enteros, evaluación mensual + hooks discretos (`OnWarDeclared`, `OnCapitalCaptured`, `OnTechCompleted`), cadenas `ScheduleEvent`, `cooldown_days` y *Event Pacing Director* ([ADR-006](adr/ADR-006-motor-eventos-mexico-y-extensibilidad-2100.md)).
  - **Polish Gate:** Evaluar 200 eventos compilados toma < 0.05 ms; 0 spam de pop-ups repetidos.
- [ ] **`T-36` — Modal de Eventos + Localización Fluent (`.ftl`) + Primeros 40 Eventos de México** *(4–5 días)*
  - **Alcance:** Construir `event_modal.tscn` (ilustración/encabezado por categoría, texto limpio en español desde `.ftl`, 2–4 botones con tooltips detallados de efectos) y escribir **40 eventos base** (5 de cada una de las 8 categorías del PRD, incluyendo al menos 4 cadenas multi-paso como *Corredor del Istmo*, *Sismo Mayor*, *Prototipo de Arma Nacional* y *Crisis Fronteriza*).
  - **Polish Gate:** Los 40 eventos disparan coherentemente según contexto real del país y todas sus consecuencias aplican exactamente lo anunciado.
- [ ] **`T-37` — Utility AI Nivel 1: Estratega Nacional (Economía, Armamento, Tech, Leyes y Diplomacia)** *(4–5 días)*
  - **Alcance:** Implementar en `kuro-ai` puntajes utilitarios deterministas para que cada facción IA construya fábricas según escasez, diseñe y actualice armamento al investigar, elija leyes coherentes, negocie con Actores Externos y forme alianzas o declare guerras lógicas.
  - **Polish Gate:** En 10 años *headless*, las facciones IA modernizan sus armas y duplican su industria sin caer en quiebra crónica.
- [ ] **`T-38` — Utility AI Niveles 2 y 3: Planificador de Teatros y Ejecutor Táctico** *(4–5 días)*
  - **Alcance:** Mapas de influencia planos (`Vec<i32>`), cobertura de fronteras, concentración de blindados en brechas, evasión de embolsamientos y decisión lógica de pedir o aceptar paz cuando el *warscore* es adverso.
  - **Polish Gate:** Jugar contra la IA ofrece resistencia real (defiende pasos de montaña y aprovecha flancos abiertos sin hacer trampa).
- [ ] **`T-39` — Auditoría *Observer Mode* 20 Años y Pulido del Corte 2 (`v0.6`)** *(3 días)*
  - **Alcance:** Agregar aserciones automáticas de balance en `kuro-headless --audit` ([ADR-012](adr/ADR-012-pruebas-benchmarking-balance-y-observabilidad.md)) y pulir el escenario principal *México Fragmentado (8 Bloques)*.
  - **Polish Gate:** **CORTE 2 (`v0.6` — MVP Core) CERRADO** — Campaña completa de principio a fin jugable, desafiante y entretenida.

---

## FASE 7 (Semanas 26–28): Dominio Aéreo/Naval Costero, Persistencia y Pulido UX/Audio

**Objetivo:** Completar el triángulo de guerra moderna (Tierra + Aire + Mar), blindar guardado/carga con *Timelapse* y elevar el tacto y presentación del juego.

- [ ] **`T-40` — Dominio Aéreo por Macrorregión (Superioridad, CAS y Bombardeo)** *(4 días)*
  - **Alcance:** Escuadrones en Bases Aéreas asignables a cualquiera de las 8 Macrorregiones con 3 misiones, combate aéreo con radar/antiaérea, impacto directo en batallas terrestres y visualización limpia de aviones/drones sobre el mapa.
  - **Polish Gate:** Perder superioridad aérea se nota en el frente y motiva fabricar cazas/drones y defensa antiaérea.
- [ ] **`T-41` — Dominio Naval Costero (Golfo y Pacífico: Patrulla, Bloqueo y Desembarco)** *(4 días)*
  - **Alcance:** Flotas en las ~30 Zonas Marítimas, combate naval, Bloqueo de Puertos (corta suministro marítimo y penaliza comercio externo) y preparación/ejecución de Desembarcos Anfibios (incluyendo control del Mar de Cortés).
  - **Polish Gate:** Bloquear Veracruz o Manzanillo tiene impacto real y un desembarco en Yucatán o Baja California funciona limpiamente.
- [ ] **`T-42` — Persistencia Binaria `.kurosave`, Autosave Rotativo y Visor de *Timelapse*** *(3–4 días)*
  - **Alcance:** Implementar `kuro-save` (`KURO` header + preview JSON + `postcard + zstd` + escritura atómica + 3 autosaves rotativos, [ADR-010](adr/ADR-010-persistencia-saves-versionados-y-timelapse.md)) + pantalla de Guardar/Cargar y reproductor rápido de *Timelapse* de fronteras al terminar una campaña.
  - **Polish Gate:** Guardado en < 40 ms sin pausa; test `save + load == correr seguido` idéntico bit a bit.
- [ ] **`T-43` — Pulido de UX/UI, Tooltips Bloqueables y Alertas Priorizadas** *(3–4 días)*
  - **Alcance:** Revisión integral de la Regla de los 3 Clics, tooltips bloqueables con enlaces a conceptos clave, tutorial rápido interactivo de 5 pasos (*"Tu Primer Año en México"*) y pulido tipográfico/contraste en 1080p y 1440p.
  - **Polish Gate:** Una persona externa puede entender cómo jugar en < 10 minutos sin explicación verbal.
- [ ] **`T-44` — Audio Táctico y Retroalimentación Visual** *(2–3 días)*
  - **Alcance:** Efectos de sonido sobrios y nítidos (órdenes de marcha, inicio de batalla, tecnología completada, evento nuevo, declaración de guerra, firma de paz) + música ambiental dinámica (paz vs. guerra) y controles de volumen.
  - **Polish Gate:** Cada acción importante se siente responsiva y satisfactoria al oído y a la vista.

---

## FASE 8 (Semanas 29–32): Contenido Completo de México, Escenarios, 2100+ y Beta MVP (`v0.9`)

**Objetivo:** **Hito Final del MVP (`v0.9`)** — Expansión de contenido sobre el motor ya sólido, validación de extensibilidad infinita post-2100 y empaquetado listo para pruebas externas.

- [ ] **`T-45` — Ampliación del Catálogo a 80–120 Eventos de México** *(5 días)*
  - **Alcance:** Expandir de 40 a **80–120 eventos curados** en `data/events/mexico/*.ron` + `.ftl` cubriendo todas las épocas (1900 → 2026 → 2100+) y las 8 categorías, con cadenas ricas y eventos repetibles dinámicos.
  - **Polish Gate:** Jugar dos campañas distintas de 25 años produce historias, crisis y decisiones claramente diferentes.
- [ ] **`T-46` — Los 3 Escenarios Adicionales de México (100% en `.ron`)** *(4 días)*
  - **Alcance:** Crear y balancear: (1) *México Unido: Soberanía, Desarrollo y Crisis (1900–2100+)*, (2) *Revolución Mexicana (1910)* y (3) *32 Estados Libres (Sandbox Total)*, más menú de selección de escenario/facción con mapa interactivo previo.
  - **Polish Gate:** Los 4 escenarios cargan sin errores y corren 20 años limpios en `kuro-headless --audit`.
- [ ] **`T-47` — Prueba de Extensibilidad 2100+ (Stress 250 Años) y Mod de Ejemplo Oficial** *(3–4 días)*
  - **Alcance:** Correr test automático de **1900 a 2150 (250 años)** validando 0 *overflows* y rendimiento plano; crear un mod mínimo en `mods/ejemplo_era_2120/` que añade 1 nueva tecnología, 1 arma y 2 eventos sin recompilar Rust + guía corta `docs/MODDING.md`.
  - **Polish Gate:** Activar/desactivar el mod de ejemplo desde el menú funciona limpio y valida `NFR-05` y `NFR-06`.
- [ ] **`T-48` — Empaquetado, Pruebas de Juego Completas y Lanzamiento Beta MVP (`v0.9`)** *(4–5 días)*
  - **Alcance:** Exportar build Windows/Linux de **Total Horizon (Devand · Kuro Engine)**, jugar 3 campañas completas de pruebas (corrigiendo bugs de balance/UX encontrados), perfilar con `tracy` y publicar tag `v0.9.0-mvp-mexico` en el repositorio `war`.
  - **Polish Gate:** **MVP MÉXICO (`v0.9`) COMPLETADO Y PULIDO** — Listo para feedback real de jugadores y para enchufar el mapa mundial `v1.0` en la siguiente gran etapa.

---

## Hoja de Ruta Post-MVP (`v1.0+` — Una Vez Pulido México)
Solo después de cerrar `T-48`, el mismo motor **Kuro Engine** recibirá por capas limpias:
1. **Fase 9 (`v1.0`):** Compilación del **Mapa Mundial** (CShapes 2.1 + Natural Earth + GEBCO, ~12,000–15,000 localizaciones) promoviendo los 5 Actores Externos a naciones físicas en el mapa.
2. **Fase 10 (`v1.1`):** **Escalera Nuclear de 5 Niveles**, **Organizaciones Internacionales (ONU/OTAN/UE/BRICS)** y **Guerras Proxy / Ciber / Órbita**.
3. **Fase 11 (`v1.2`):** **Multijugador Lockstep** (`kuro-net`, aprovechando el determinismo ya garantizado desde `T-10`) y **Paquetes de Eras 2100–2300+**.
