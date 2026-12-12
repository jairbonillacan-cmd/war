# Plan Maestro de Fases y Tareas Pulibles — Total Horizon (Lean MVP v0.1)

> **Desarrolladora:** Devand · **Juego:** Total Horizon · **Motor:** Kuro Engine  
> **Enfoque:** **MVP recortado, realista y ultra-pulido** que entrega una **base jugable sólida en ~10–12 semanas (5 Fases · 22 Tareas)** para **1 Desarrollador + Asistentes de IA**, dejando el resto ordenado en **Expansiones Modulares (`v0.2` → `v0.3` → `v1.0`)** que se enchufan sin reescribir el motor.  
> **Regla de Oro:** **Termina y pule la tarea `T-N` (cumpliendo su *Polish Gate*) antes de abrir `T-(N+1)`.**

> **Guardrails Anti-Sobre-Ingeniería (PROHIBIDO en `v0.1` — Ver [09-analisis-referencias-y-mejoras-kuro.md](09-analisis-referencias-y-mejoras-kuro.md)):**  
> ❌ Nada de SIMD manual (`std::arch`) ni *software prefetching* manual (SoA ya usa auto-vectorización + *hardware prefetcher*).  
> ❌ Nada de ECS genérico (`bevy_ecs`/`hecs`) ni generadores de código tipo `dcon` dentro de `kuro-core`.  
> ❌ Nada de Compute Shaders JFA en vivo en `v0.1` (SDF precalculado + `Color LUT` 3 filas basta hasta `v0.2/v0.3`).  
> ❌ Nada de Luau/WASM, Fluent `.ftl` completo, modelos 3D animados, aviación, marina ni 195 localizaciones antes de cerrar `T-22`.

---

## Mapa General: Lean MVP v0.1 (22 Tareas) y Expansiones Post-MVP

```mermaid
flowchart LR
    subgraph MVP["LEAN MVP v0.1 — Base Sólida Jugable (~10–12 Semanas · 22 Tareas)"]
        F0["Fase 0 (Sem 1–2)\nWorkspace + KuroBridge\nT-01 a T-04"] --> F1["Fase 1 (Sem 3–4)\nKuro Core Headless\nT-05 a T-08"]
        F1 --> F2["Fase 2 (Sem 5–6)\nMapa 3D/2D México (~80 locs)\nT-09 a T-12"]
        F2 --> F3["Fase 3 (Sem 7–9)\nGuerra Terrestre + Armamento\nT-13 a T-17"]
        F3 --> F4["Fase 4 (Sem 10–12)\nPaís, Eventos MX, IA y Saves\nT-18 a T-22"]
    end

    subgraph POST["EXPANSIONES MODULARES SOBRE LA MISMA BASE (Sin Reescribir Motor)"]
        V2["v0.2 Profundidad MX\n~195 locs, 5 Potencias,\nBloques/Ministros, 100 Eventos,\n4 Escenarios"]
        V3["v0.3 Guerra Completa y 3D\nAire, Mar, Modelos 3D,\nAgua 3D, Audio, Timelapse"]
        V10["v1.0 Mundo 1900–2100+\nMapa Mundial (CShapes),\nNuclear/Ciber/Órbita, MP"]
    end

    F4 --> V2 --> V3 --> V10
```

---

## FASE 0 (Semanas 1–2): Base del Repositorio y Puente `KuroBridge` ✅ COMPLETADA

**Meta:** Que Rust (`Kuro Engine`) y Godot 4 compilen juntos en 1 comando y muevan un reloj en vivo a 120 FPS sin bloqueos.

- [x] **`T-01` — Workspace Rust (`crates/kuro-*`) y scripts `dev-build` / `verify`** *(2 días)*
  - **Qué hacer:** Crear `Cargo.toml` con crates mínimos del MVP (`kuro-types`, `kuro-map`, `kuro-data`, `kuro-core`, `kuro-ai`, `kuro-script`, `kuro-save`, `kuro-headless`, `kuro-godot`), lints estrictos (`no unwrap`, `no float` en `kuro-core`), `tools/dev-build.ps1` y `tools/verify.ps1`.
  - **Polish Gate:** `tools/verify.ps1` pasa en verde en < 10 s con 0 warnings. *(Verificado: ~2.0 s, 0 warnings).*
- [x] **`T-02` — Proyecto Godot 4 base + Tema visual limpio** *(2 días)*
  - **Qué hacer:** Crear `client-godot/project.godot` (Forward+), `.gdextension`, tema oscuro legible `themes/kuro_tactical.tres` y `UiStore.gd` (Autoload).
  - **Polish Gate:** Godot abre limpio sin errores y carga la `.dll` compilada de `kuro-godot`. *(Verificado en Godot 4.7.2-stable).*
- [x] **`T-03` — Hilo de Simulación Lock-Free (`SimWorkerThread` + `ArcSwap`) y `KuroBridge`** *(2–3 días)*
  - **Qué hacer:** Implementar en `kuro-godot` el canal SPSC de comandos (`Pause`, `SetSpeed`, `SetUiFocus`, `Ping`), publicación inmutable `ArcSwap<FrameSnapshot>` y lectura directa de `Arc<MapStaticData>` para `pick_location_at_uv(u, v)` en O(1) ([ADR-001](adr/ADR-001-stack-rust-core-godot4-gdext.md), [ADR-009](adr/ADR-009-concurrencia-hilo-simulacion-y-kurobridge.md)).
  - **Polish Gate:** 0% CPU en pausa; latencia de comando < 5 ms; picking O(1) sin bloquear al worker. *(Verificado por tests Rust + `phase0_smoke.gd`).*
- [x] **`T-04` — HUD mínimo conectado al reloj en vivo + Consola Debug `F1`** *(1–2 días)*
  - **Qué hacer:** Escena principal mostrando fecha simulada (1900+), pausa con `Espacio`, velocidades `1–5`, FPS, microsegundos del último tick y panel debug `F1` mínimo (`observe`, `reload_data`, `dump_checksum`, estilo Jomini).
  - **Polish Gate:** 120 FPS estables cambiando velocidades de 1 a 5 en caliente y comandos `F1` respondiendo al instante. *(Verificado arranque `main.tscn` 0 errores).*

---

## FASE 1 (Semanas 3–4): Núcleo Headless de Kuro Engine (SoA, `Fx64` y Grafo)

**Meta:** Blindar la velocidad y el determinismo del motor antes de dibujar una sola provincia.

- [ ] **`T-05` — Tipos deterministas (`Fx64`, IDs densos, `SimDate(i64)` y PRNG)** *(2 días)*
  - **Qué hacer:** Implementar en `kuro-types` aritmética saturada `Fx64` (escala `10_000`), IDs `LocationId/StateId/MacroRegionId/NationId/CorpsId`, calendario sin fin (`1900 → ∞`) y PRNG determinista.
  - **Polish Gate:** Tests unitarios 100% en verde cubriendo saturación, divisiones seguras y fechas hasta año 2500.
- [ ] **`T-06` — Grafo CSR (`kuro-map`) y Pathfinding A\*** *(2–3 días)*
  - **Qué hacer:** Implementar `MapGraphCsr` contiguo con flags (`BIT_IMPASSABLE`, `BIT_RIVER`, `BIT_RAIL`) y pathfinding A\* respetando acceso militar y terreno impasable.
  - **Polish Gate:** Ruta válida en grafo de prueba de 15,000 nodos en < 0.2 ms; 0 rutas por impasables.
- [ ] **`T-07` — `WorldState` SoA + Scheduler Multi-Frecuencia (`rayon`) + Sleep States** *(3 días)*
  - **Qué hacer:** Tablas SoA base (`LocationHot`, `StateTable`, `NationTable`) + `NationModifiers`/`StateModifiers` con *dirty flags* (Vic3 DD #76) + listas activas / *sleep states* (Factorio) + `mimalloc` global allocator + scheduler Diario y Mensual con `PAR_THRESHOLD` ([ADR-002](adr/ADR-002-motor-dod-soa-y-determinismo-fx64.md)).
  - **Polish Gate:** Test de invariantes post-tick pasa sin errores tras 10 años simulados; regiones sin cambios no consumen ciclos diarios.
- [ ] **`T-08` — Cargador `.ron` (`kuro-data`) + Benchmark/Determinismo Multi-Núcleo (`kuro-headless`)** *(2–3 días)*
  - **Qué hacer:** Esquemas `.ron` validados con errores claros + CLI `kuro-headless` probando determinismo multi-núcleo (`RAYON_NUM_THREADS=1 == 2 == 4 == 8`, Factorio FFF #415) con `BLAKE3` y velocidad en 80 nodos (MVP) y 15,000 nodos (Mundo futuro).
  - **Polish Gate:** `< 0.20 ms/día` en MVP y `< 1.5 ms/día` en escala mundial; checksum idéntico bit a bit con cualquier número de hilos.

---

## FASE 2 (Semanas 5–6): Mapa 3D/2D Real de México (~80 Localizaciones en 32 Estados)

**Meta:** **Hito Visual #1** — Volar sobre un mapa 3D/2D bonito, rápido y claro de México con sus 32 estados, relieve real y 3 modos de mapa.

- [ ] **`T-09` — Compilador de Mapa México (`tools/map-compiler` con Voronoi + Lloyd)** *(3–4 días)*
  - **Qué hacer:** Cargar los **32 polígonos estatales INEGI** + **CEM/SRTM** (relieve) y subdividir cada estado con **Voronoi con semillas de ciudades reales + 1–2 pasadas de *Lloyd Relaxation*** (Red Blob Games) en **~80 localizaciones tácticas orgánicas** + ~4 crestas impasables de Sierra Madre → genera `map_ids.r16ui`, `heightmap.r16`, `borders_sdf.png` y `map_graph.csr` ([ADR-003](adr/ADR-003-jerarquia-mapa-estilo-eu5-mexico-simplificado.md)).
  - **Polish Gate:** Los 32 estados tienen capital válida, polígonos limpios sin astillas, grafo 100% conexo y carga en < 80 ms.
- [ ] **`T-10` — Shader Híbrido 3D ↔ 2D (`map_surface.gdshader` estilo Imperator/EU5)** *(3 días)*
  - **Qué hacer:** Terreno 3D con relieve suave que se aplana a mapa cartográfico 2D con `zoom_progress`, indirección de 2 texturas en GPU (`map_ids.r16ui` → `Color LUT` de 3 filas: Primario / Secundario / Resaltado) y bordes SDF precalculados con `fwidth()` ([ADR-004](adr/ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md)).
  - **Polish Gate:** Transición 3D ↔ 2D suave a >= 60–120 FPS y fronteras nítidas a cualquier zoom.
- [ ] **`T-11` — Cámara Estratégica Pulida + Picking O(1) + 3 Modos + Etiquetas Cacheadas** *(2–3 días)*
  - **Qué hacer:** Cámara (`WASD`, rueda hacia cursor, arrastre medio, inclinación automática), *picking* 3D vía `KuroBridge::pick_location_at_uv` (raymarch en vista inclinada), etiquetas de facciones actualizadas **solo al subir `labels_version`** (lección Vic3 DD #76) y teclas `1` (Político), `2` (Terreno), `3` (Suministro).
  - **Polish Gate:** El clic nunca falla en montañas ni costas; cambiar de modo de mapa es instantáneo (< 1 ms) y 0 recálculo de texto por frame.
- [ ] **`T-12` — Inspector de Estado/Localización + Escenario *México Fragmentado* (8 Bloques con Rasgo Único)** *(2 días)*
  - **Qué hacer:** Datos `.ron` del escenario único MVP (**8 Bloques Regionales** sobre los 32 Estados, cada uno con su **rasgo de identidad regional** de [PRD §4.2](PRD.md) al estilo *Old World Blues*) + panel inferior limpio mostrando Estado, Localización, Terreno, Capital, Dueño, Control y Suministro.
  - **Polish Gate:** **Hito 1 cerrado** — Puedes explorar los 8 Bloques diferenciados y 32 Estados de México en 3D/2D con fluidez impecable.

---

## FASE 3 (Semanas 7–9): Guerra Terrestre Pulida, Logística y Desarrollo Armamentístico

**Meta:** **Hito Jugable #2** — Diseñar armas, fabricarlas, mover Cuerpos, cortar suministros, embolsar y conquistar Estados en México.

- [ ] **`T-13` — Cuerpos Operacionales, Movimiento y Fichas Tácticas en Mapa** *(3 días)*
  - **Qué hacer:** `CorpsTable` SoA en `kuro-core` (3–5 brigadas: Infantería, Artillería, Blindada), selección individual/caja, clic derecho para mover/atacar (+ Shift) y fichas tácticas limpias en mapa con interpolación suave de marcha.
  - **Polish Gate:** Mover Cuerpos entre estados se siente inmediato, responsivo y claro a cualquier zoom.
- [ ] **`T-14` — Motor de Combate, Vista Previa (*Panzer Corps*), Embolsamiento y Auto-Captura EU5** *(3–4 días)*
  - **Qué hacer:** Implementar `evaluate_combat_modifiers()` en `kuro-core` compartida entre la **vista previa al pasar el cursor** (`Ventaja / Reñido / Desventaja`) y la **Tarjeta de Combate**, `ActiveCombatTable` (`swap_remove`), embolsamientos (rendición + 35% captura de armas), franjas diagonales en LUT y auto-captura tras 10 días al tomar la Capital Estatal sin fuertes ([ADR-005](adr/ADR-005-guerra-cuerpos-y-desarrollo-armamentistico.md)).
  - **Polish Gate:** Antes de atacar ves exactamente por qué tienes ventaja/desventaja; embolsar rinde al enemigo y tomar Guadalajara captura Jalisco automáticamente si no hay fuertes secundarios.
- [ ] **`T-15` — Logística desde Capital/Infraestructura + Línea de Frente Asistida** *(3 días)*
  - **Qué hacer:** Propagación incremental de suministro (visible en Modo de Mapa `3`), penalizaciones de combate por falta de abasto, línea visual de frontera en guerra y modo de **Frente Asistido** simple (*Defender* / *Atacar*).
  - **Polish Gate:** Cortar un corredor logístico vuelve rojo el frente enemigo y debilita visiblemente su defensa.
- [ ] **`T-16` — 3 Familias de Armamento, Diseñador Simple (3 Ejes) y Líneas de Producción** *(3–4 días)*
  - **Qué hacer:** `Infantry`, `Artillery`, `Armor` en `.ron`, **Diseñador de Modelos con nombre propio** (`Ataque / Defensa / Costo`), stockpile consolidado anti-bloat ([ADR-005](adr/ADR-005-guerra-cuerpos-y-desarrollo-armamentistico.md)), fábricas militares con eficiencia y refuerzo automático de tropas.
  - **Polish Gate:** Diseñar *"Tanque Jaguar Mk.I"*, asignarlo a 3 fábricas y ver llegar esos tanques a tu Cuerpo en el frente funciona sin fricción.
- [ ] **`T-17` — Pestaña `Armamento y Tech` + 10 Nodos Tecnológicos (incl. Repetible `2100+`)** *(3 días)*
  - **Qué hacer:** Grafo tecnológico `.ron` (**3 ramas × 3 generaciones + 1 nodo repetible `2100+` = 10 nodos totales**), pantalla limpia `weapons_tech_panel.tscn` y pestaña `Ejército` para entrenar y desplegar nuevos Cuerpos.
  - **Polish Gate:** **Hito 2 cerrado** — El ciclo *Investigar → Diseñar Arma → Fabricar → Reclutar → Pelear → Conquistar* ya es genuinamente adictivo.

---

## FASE 4 (Semanas 10–12): País, Eventos de México, Diplomacia, IA y Saves *(Cierre MVP v0.1)*

**Meta:** **Hito Final del MVP v0.1** — Una campaña completa, estable y rejugable de principio a fin en México lista para crecer en expansiones.

- [ ] **`T-18` — Economía de 3 Recursos, 4 Edificios, 3 Leyes y Pestaña `País`** *(3–4 días)*
  - **Qué hacer:** Simulación mensual de `Dinero`, `Material Industrial` y `Manpower` + población base por Estado + cola de construcción de los 4 edificios (`Fábrica Civil`, `Fábrica Militar`, `Infraestructura`, `Fortificación`) + 3 leyes (`Impuestos`, `Reclutamiento`, `Economía`) + Control Territorial (`0–100%`) y pestaña `country_panel.tscn`.
  - **Polish Gate:** Puedes desarrollar tus Estados, cambiar leyes y ver subir tu economía y Control con total claridad.
- [ ] **`T-19` — Diplomacia Base, Tratado de Paz Simple y Mercado Internacional** *(3 días)*
  - **Qué hacer:** Relaciones, Alianzas, Declarar Guerra, `Warscore (0–100%)`, capitulación al 75%, **Tratado de Paz** (anexar Estados ocupados o paz blanca) y **Mercado Internacional Simple** (comprar/vender armas y material con dinero) en `diplomacy_panel.tscn`.
  - **Polish Gate:** Puedes aliarte, comprar armas externas en emergencia, ganar una guerra y quedarte limpiamente con los Estados conquistados.
- [ ] **`T-20` — Motor de Eventos `.ron` (Bytecode) + 18 Eventos Curados de México (3 Cadenas)** *(3–4 días)*
  - **Qué hacer:** Compilador de triggers en `kuro-script`, cooldowns, soporte de cadenas `ScheduleEvent`, `event_modal.tscn`, comando `F1 fire_event` y los **18 eventos curados de México** de [PRD `FR-06`](PRD.md) (`6` categorías × `3`, incluyendo 3 cadenas de 2 pasos: *Prototipo de Arma Nacional*, *Sismo Mayor* y *Corredor Ferroviario*).
  - **Polish Gate:** Los 18 eventos saltan coherentemente durante la partida (y se prueban al instante con `fire_event`), muestran efectos claros antes de elegir y cambian realmente tu país.
- [ ] **`T-21` — Utility AI Funcional de 2 Niveles (`kuro-ai`, Patrón Dave Mark)** *(4 días)*
  - **Qué hacer:** Motor `utility.rs` (~120 LOC en `Fx64`: consideraciones con veto `0`, 4 curvas de respuesta, factor de compensación y **Momentum `+12%`** anti-*strobing*, [ADR-008](adr/ADR-008-ia-jerarquica-y-arquitectura-para-solo-dev-con-ia.md)) alimentando IA estratégica mensual (fábricas, armas, tech, guerra/paz) e IA táctica diaria (cubre fronteras, ataca con ventaja y defiende capital).
  - **Polish Gate:** Corrida *headless* de 20 años en *México Fragmentado* muestra guerras reales, conquistas y paz sin ejércitos oscilando ni quiebras absurdas.
- [ ] **`T-22` — Guardado/Carga `.kurosave`, Test 150 Años y Pulido Final MVP v0.1** *(3–4 días)*
  - **Qué hacer:** Implementar `kuro-save` (`postcard + zstd` atómico < 40 ms + 1 autosave anual), menú principal (*Nueva Partida / Cargar*), prueba automática de 150 años (`1900 → 2050+` sin *overflow*), revisión de bugs y publicación del tag `v0.1.0-mvp-mexico` en GitHub.
  - **Polish Gate:** **MVP v0.1 COMPLETO Y PULIDO** — Base rock-solid, divertida, rápida y lista para enchufar expansiones una por una.

---

## Backlog Modular Post-MVP (Se Enchufa Encima de v0.1 Sin Reescribir Nada)

Cada bloque se construye y pule por separado después de `T-22`:

### Expansión `v0.2` — Profundidad México *(+6–8 semanas)*
- Subdividir mapa de ~80 a **~195 localizaciones** + **6 modos de mapa** (solo nuevos datos de mapa).
- Ampliar de 3 a **6 recursos**, de 4 a **10 edificios** y añadir **5 Bloques de Poder + 4 Ministros activos + 6 Leyes**.
- Promover el Mercado Externo a los **5 Actores Internacionales** (*EE.UU., Europa, Asia, LatAm, ONU*) con licencias tech y sanciones + **Conferencia de Paz completa**.
- Ampliar catálogo de 20 a **80–120 Eventos de México** con localización Fluent `.ftl` completa + escenarios *México Unido*, *Revolución 1910* y *32 Estados Libres*.
- Añadir **Módulos Especiales** al diseñador de armas + 4 Doctrinas Militares + 6 ramas tech completas.

### Expansión `v0.3` — Guerra Aérea/Naval y Mapa 3D Rico *(+6–8 semanas)*
- **Dominio Aéreo** por Macrorregión (Superioridad, CAS, Bombardeo) y **Dominio Naval Costero** (30 zonas marítimas, Mar de Cortés, bloqueos y desembarcos).
- Modelos 3D instanciados (`MultiMeshInstance3D`), agua 3D animada, crecimiento visual de ciudades/fábricas, audio táctico completo, tooltips bloqueables estilo EU5 y reproductor de **Timelapse**.

### Expansión `v1.0+` — Total Horizon: Mundo 1900–2100+ Infinito
- Compilar **Mapa Mundial** con **CShapes 2.1 + Natural Earth + GEBCO** (~12k–15k localizaciones) promoviendo los Actores Externos a naciones físicas en mapa.
- **Escalera Nuclear de 5 niveles**, Organizaciones Internacionales (ONU, OTAN, UE, BRICS), Ciber/Órbita, **Multijugador Lockstep** (`kuro-net`) y **Paquetes de Eras 2100–2300+**.
