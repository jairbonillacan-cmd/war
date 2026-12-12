# Total Horizon

**Desarrollado por:** **Devand**  
**Motor:** **Kuro Engine** *(Núcleo de Simulación en Rust DOD/SoA + Capa 3D/2D y UI en Godot 4 vía `gdext`)*  
**Género:** *Grand Strategy* de Guerra, Desarrollo Armamentístico, Política y Construcción (**1900 – 2100+**, extensible indefinidamente)  
**Lean MVP `v0.1` (~10–12 semanas):** **México** *(~80 localizaciones orgánicas en los 32 Estados · 8 Bloques con rasgo propio · Guerra Terrestre + Preview Combate + Armamento + 10 Techs + 18 Eventos MX + IA Dave Mark + Consola `F1` + Saves)* — diseñado para expandirse sin reescribir **Kuro Engine** hacia `v0.2` (Profundidad MX), `v0.3` (Aire/Mar/3D) y `v1.0+` (Mundo 1900–2100+).

---

## Documentos Oficiales de Línea Base (Empieza Aquí)

| Documento | Propósito |
| :--- | :--- |
| **[PROPUESTA.md](docs/PROPUESTA.md)** | **Propuesta Integral de Total Horizon:** Visión accesible, mapa de México estilo **EU5** simplificado, los 6 pilares y ruta de expansión desde el Lean MVP `v0.1` hasta el mapa mundial. |
| **[PRD.md](docs/PRD.md)** | **Product Requirements Document (`v3.1` — Lean MVP Definitivo):** Presupuesto exacto de contenido `v0.1`, identidad de los 8 Bloques, vista previa de combate, `FR-01` a `FR-08`, `NFR-01` a `NFR-08` y *Definition of Done*. |
| **[PLAN-FASES-Y-TAREAS.md](docs/PLAN-FASES-Y-TAREAS.md)** | **Plan Maestro Realista (`v0.1`: 5 Fases · ~10–12 Semanas · 22 Tareas Pulibles):** Checklist interactivo `T-01` a `T-22` para **1 Dev + IA**, cada tarea con *Polish Gate* obligatorio, más backlog modular `v0.2 → v0.3 → v1.0+`. |
| **[docs/adr/README.md](docs/adr/README.md)** | **12 Architecture Decision Records (`ADR-001` a `ADR-012`):** Decisiones técnicas de **Kuro Engine**, cada una indicando exactamente su implementación base en `v0.1` y su evolución sin reescritura. |
| **[09-analisis-referencias-y-mejoras-kuro.md](docs/09-analisis-referencias-y-mejoras-kuro.md)** | **Auditoría de 15 Referencias Reales vs. Kuro Engine:** Análisis de OpenVic, Project Alice, Imperator/Intel, Vic3 DD #76, Factorio FFF #204/#415, EU5, Godot GSG, HOPE, OWB México, AoH3, Terra Invicta, Dave Mark AI, Acton/Fabian DOD, Red Blob Games y Jomini Tooling + Matriz de Decisiones y Alertas de Sobre-Ingeniería. |

---

## Resumen de Decisiones Oficiales (Kuro Engine: `v0.1` Base → Evolución)

| Eje | Base en MVP `v0.1` | Evolución sin Reescritura (`v0.2+` / `v1.0`) | ADR |
| :--- | :--- | :--- | :-: |
| **Stack (1 Dev + IA)** | **Rust puro (`crates/kuro-*`)** + **Godot 4.6/4.7** vía `KuroBridge` (`pick_location_at_uv` O(1)). | Misma base intacta para todo el ciclo de vida. | [ADR-001](docs/adr/ADR-001-stack-rust-core-godot4-gdext.md) |
| **Velocidad y Determinismo** | SoA Hot/Warm/Cold + *sleep states* + *dirty modifiers* + `mimalloc` + `Fx64` (**< 0.20 ms/día**). | Escala con `PAR_THRESHOLD` a **< 1.5 ms/día** en 15,000 locs mundiales. | [ADR-002](docs/adr/ADR-002-motor-dod-soa-y-determinismo-fx64.md) |
| **Mapa México Estilo EU5** | **~80 locs (Voronoi + Lloyd en 32 Estados INEGI)** + 4 impasables + auto-captura EU5. | `v0.2`: ~195 locs + 30 zonas marítimas · `v1.0`: Mapa Mundial (CShapes 2.1). | [ADR-003](docs/adr/ADR-003-jerarquia-mapa-estilo-eu5-mexico-simplificado.md) |
| **Gráficos 3D ↔ 2D** | Relieve 3D suave ↔ 2D + `Color LUT` 3 filas + SDF + etiquetas cacheadas + 3 modos. | `v0.2/v0.3`: JFA *Dirty Regions*, Modelos 3D `MultiMesh`, agua 3D, 6 modos. | [ADR-004](docs/adr/ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md) |
| **Guerra y Armamento** | Tierra: Cuerpos, `CombatForecast` hover, 3 familias (`Inf/Art/Arm`), diseñador 3 ejes. | `v0.2`: Módulos + doctrinas · `v0.3`: Aire, Drones, AA y Naval costero. | [ADR-005](docs/adr/ADR-005-guerra-cuerpos-y-desarrollo-armamentistico.md) |
| **Eventos MX y `2100→∞`** | Motor `.ron` + Bytecode + **18 eventos curados MX** + 10 nodos tech (1 repetible `i64`). | `v0.2`: 80–120 eventos MX + Luau · `v1.0+`: Eras infinitas `2100–2300+`. | [ADR-006](docs/adr/ADR-006-motor-eventos-mexico-y-extensibilidad-2100.md) |
| **Política Internacional** | Diplomacia en mapa + **1 Mercado Internacional** (`OffMap`). | `v0.2`: 5 Potencias Externas · `v1.0`: Naciones físicas en mapa mundial. | [ADR-007](docs/adr/ADR-007-diplomacia-internacional-y-actores-externos-mvp.md) |
| **IA y Workflow** | Utility AI **Dave Mark** (4 curvas + compensación + Momentum `+12%`) · 8 Bloques con rasgo. | `v0.2`: IA 3 niveles con Mapas de Influencia + 3 escenarios extra. | [ADR-008](docs/adr/ADR-008-ia-jerarquica-y-arquitectura-para-solo-dev-con-ia.md) |
| **Concurrencia** | `SimWorkerThread` + SPSC `KuroCommand` + `ArcSwap<FrameSnapshot>` + `Arc<MapStaticData>`. | Completo desde `v0.1` (0 bloqueos a 120 FPS). | [ADR-009](docs/adr/ADR-009-concurrencia-hilo-simulacion-y-kurobridge.md) |
| **Persistencia** | `.kurosave` atómico (`postcard + zstd` < 40 ms) + 1 autosave anual. | `v0.3`: 3 autosaves, migradores de esquema y reproductor *Timelapse*. | [ADR-010](docs/adr/ADR-010-persistencia-saves-versionados-y-timelapse.md) |
| **UI y Localización** | `UiStore` UDF + **4 pestañas limpias** + Consola `F1` + `tabular-nums` + `es.ron`. | `v0.2`: 6 pestañas + Fluent `.ftl` · `v0.3`: Tooltips bloqueables + audio. | [ADR-011](docs/adr/ADR-011-arquitectura-ui-reactiva-godot4-y-localizacion.md) |
| **QA y Benchmarks** | `tools/verify.ps1` (`clippy`, tests, determinismo `1==2==4==8` FFF #415, benchmark). | `v0.2`: Suite balance CSV/JSON + profiling en vivo con `tracy`. | [ADR-012](docs/adr/ADR-012-pruebas-benchmarking-balance-y-observabilidad.md) |

---

## Documentación Técnica de Referencia e Investigación Base

| # | Documento | Contenido |
| :-: | :--- | :--- |
| **01** | [Investigación de Referencias y Autopsia Técnica](docs/01-investigacion-referencias.md) | Análisis de HOI4, EU5, *Project Alice*, *Millennium Dawn* y *Terra Invicta*; causas raíz del *late-game lag*. |
| **02** | [Visión, Propuestas de Concepto y Eras 1900–2100+](docs/02-vision-y-propuestas-de-concepto.md) | Diseño a largo plazo de las 6 Eras (1900 → 2100 → ∞) de **Total Horizon**. |
| **03** | [Diseño de Sistemas: Guerra, Política y Economía](docs/03-diseno-sistemas-guerra-y-politica.md) | Diseño completo para `v0.2+`/`v1.0+`: Escalera Nuclear, Zona Gris/Proxies, IOs y economía global. |
| **04** | [Comparativa de Motores y Stack Tecnológico](docs/04-comparativa-motores-y-stack-tecnologico.md) | Comparativa 2026 de Godot 4 + `gdext`, Bevy 0.20, Custom `wgpu`/C++23 y crates base de **Kuro Engine**. |
| **05** | [Arquitectura del Motor y Optimización (Rust DOD/SoA)](docs/05-arquitectura-motor-y-optimizacion.md) | Structs SoA de **Kuro Engine**, presupuesto de memoria/CPU, HPA*, shader LUT+SDF y matriz anti-lag. |
| **06** | [Estructura del Proyecto, GIS, Extensibilidad y Modding](docs/06-estructura-proyecto-datos-y-modding.md) | Árbol completo del monorepo `war`, esquemas `.ron`, pipeline GIS (INEGI / CShapes 2.1) y saves `zstd`. |
| **07** | [Roadmap Global y Gestión de Riesgos](docs/07-roadmap-y-plan-ejecucion.md) | Fases de largo plazo hacia la campaña mundial 1900–2100+ y mitigación de riesgos. |
| **08** | [Análisis Inicial de Stack y Estrategia MVP México](docs/08-mvp-mexico-guerra-y-arquitectura.md) | Justificación del stack para 1 dev + IA (el plan oficial activo es [PLAN-FASES-Y-TAREAS.md](docs/PLAN-FASES-Y-TAREAS.md)). |
| **09** | [Análisis de 15 Referencias y Mejoras para Kuro Engine](docs/09-analisis-referencias-y-mejoras-kuro.md) | Benchmark comparativo de 15 referentes (Nivel S/A/B/C), Matriz Maestra de Decisiones y 7 Alertas de Sobre-Ingeniería. |

---

## Inicio Rápido (Fase 0 Activa — Rust + Godot 4.7)

```powershell
# 1. Compilar la GDExtension de Kuro Engine y copiarla a client-godot/bin/
powershell -ExecutionPolicy Bypass -File tools\dev-build.ps1

# 2. Ejecutar verificación completa (fmt, clippy, cargo test, headless y smoke test Godot 4.7)
powershell -ExecutionPolicy Bypass -File tools\verify.ps1

# 3. Abrir el juego en Godot 4.7 (atajos: Espacio = Pausa, 1-5 = Velocidad, F1 = Consola Debug)
Godot_v4.7.2-stable_win64.exe --path client-godot
```

---

## Estado Actual y Próximo Paso

- **Fase 0 (`T-01` a `T-04`):** ✅ **Completada y verificada** (Workspace `crates/kuro-*`, `SimWorkerThread` + `ArcSwap`, `KuroBridge` en Godot 4.7, HUD en vivo y Consola Debug `F1`).
- **Siguiente paso — Fase 1 (`T-05` a `T-08`):** Núcleo *headless* de **Kuro Engine** (`Fx64` completo + PRNG determinista, Grafo CSR + Pathfinding A\*, tablas SoA + *sleep states* + `rayon` con `PAR_THRESHOLD`, cargador `.ron` y gate de determinismo multi-núcleo `1==2==4==8`).
