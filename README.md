# Total Horizon

**Desarrollado por:** **Devand**  
**Motor:** **Kuro Engine** *(Núcleo de Simulación en Rust DOD/SoA + Capa 3D/2D y UI en Godot 4 vía `gdext`)*  
**Género:** *Grand Strategy* de Guerra, Desarrollo Armamentístico, Política y Construcción (**1900 – 2100+**, extensible indefinidamente)  
**MVP Actual:** **México** *(~195 Localizaciones tácticas en los 32 Estados, estilo Europa Universalis V simplificado + Política Internacional + 80–120 Eventos de México)*

---

## Documentos Oficiales de Línea Base (Empieza Aquí)

| Documento | Propósito |
| :--- | :--- |
| **[PROPUESTA.md](docs/PROPUESTA.md)** | **Propuesta Integral de Total Horizon:** Visión accesible, mapa de México estilo **EU5** simplificado (~195 locs / 32 Estados), los 6 pilares de juego y arquitectura de **Kuro Engine**. |
| **[PRD.md](docs/PRD.md)** | **Product Requirements Document (v2.0):** Especificación completa con bucle jugable, alcance en **3 Cortes (`v0.3 → v0.6 → v0.9`)**, fórmulas de combate/economía/warscore/control, tabla de 32 Estados, `FR-01` a `FR-10`, `NFR-01` a `NFR-08` y *Definition of Done*. |
| **[PLAN-FASES-Y-TAREAS.md](docs/PLAN-FASES-Y-TAREAS.md)** | **Plan Maestro Realista (9 Fases · 32 Semanas · 48 Tareas Pulibles):** Checklist interactivo `T-01` a `T-48` diseñado para **1 Dev + IA**, cada tarea con módulos implicados y *Polish Gate* obligatorio antes de avanzar. |
| **[docs/adr/README.md](docs/adr/README.md)** | **12 Architecture Decision Records (`ADR-001` a `ADR-012`):** Decisiones formales de **Kuro Engine** cubriendo stack, SoA/`Fx64`, mapa EU5 México, shaders 3D/2D, guerra/armamento, eventos 2100+, diplomacia externa, IA, concurrencia `KuroBridge`, saves `.kurosave`, UI reactiva y QA/benchmarks. |

---

## Resumen de Decisiones Oficiales de Arquitectura (Kuro Engine)

| Eje | Decisión Oficial | ADR |
| :--- | :--- | :-: |
| **Stack (1 Dev + IA)** | **Rust puro (`crates/kuro-*`)** + **Godot 4.6/4.7 (Forward+ 3D/2D + `Control` UI)** vía puente delgado `gdext` (`KuroBridge`). | [ADR-001](docs/adr/ADR-001-stack-rust-core-godot4-gdext.md) |
| **Velocidad y Determinismo** | Tablas planas SoA, grafo CSR, punto fijo `Fx64`, `rayon` *Gather-Compute-Scatter* (**< 0.25 ms/día** México; **< 1.5 ms/día** Mundo). | [ADR-002](docs/adr/ADR-002-motor-dod-soa-y-determinismo-fx64.md) |
| **Mapa México Estilo EU5** | 4 niveles (**~195 locs → 32 Estados → 8 Macrorregiones → Nación**), proyección equirectangular recortada, impasables, corredores, cruces del Mar de Cortés y auto-captura por Capital Estatal. | [ADR-003](docs/adr/ADR-003-jerarquia-mapa-estilo-eu5-mexico-simplificado.md) |
| **Gráficos Híbridos 3D ↔ 2D** | Heightmap real INEGI/CEM + transición `zoom_progress` 3D↔2D + ID Map `R16UI` + LUT + SDF + *picking* 3D raymarch + cintas de frente 3D + `MultiMeshInstance3D`. | [ADR-004](docs/adr/ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md) |
| **Guerra y Armamento** | Cuerpos Operacionales (anti-*division spam*) + Diseñador de 4 ejes y módulos + *stockpile* consolidado anti-lag. | [ADR-005](docs/adr/ADR-005-guerra-cuerpos-y-desarrollo-armamentistico.md) |
| **Eventos de México y 2100→∞** | Eventos `.ron` + triggers compilados a Bytecode + Luau opcional, 8 categorías de México, cero fechas límite hardcodeadas y tecnologías repetibles post-2100. | [ADR-006](docs/adr/ADR-006-motor-eventos-mexico-y-extensibilidad-2100.md) |
| **Política Internacional MVP** | Facciones en mapa + **5 Actores Externos (*Off-Map*)** (EE.UU., Europa, Asia/Eurasia, LatAm, ONU/Mercados) promovibles a mapa mundial en v1.0. | [ADR-007](docs/adr/ADR-007-diplomacia-internacional-y-actores-externos-mvp.md) |
| **IA y Workflow (1 Dev + IA)** | Utility AI jerárquica de 3 niveles (`kuro-ai`) + pruebas *Observer Mode* en < 2 s + archivos modulares pequeños. | [ADR-008](docs/adr/ADR-008-ia-jerarquica-y-arquitectura-para-solo-dev-con-ia.md) |
| **Concurrencia y Puente** | `SimWorkerThread` dueño exclusivo + canal SPSC `KuroCommand` + `ArcSwap<FrameSnapshot>` lock-free (0 bloqueos a 120 FPS). | [ADR-009](docs/adr/ADR-009-concurrencia-hilo-simulacion-y-kurobridge.md) |
| **Persistencia y Timelapse** | Formato binario `.kurosave` (Header + Preview JSON + `postcard/zstd` < 40 ms), escritura atómica, 3 autosaves y *Timelapse* por deltas. | [ADR-010](docs/adr/ADR-010-persistencia-saves-versionados-y-timelapse.md) |
| **UI Reactiva y Localización** | Flujo unidireccional (`UiStore` + solo paneles visibles), Regla de 3 Clics, tooltips bloqueables estilo EU5 y archivos Fluent `.ftl`. | [ADR-011](docs/adr/ADR-011-arquitectura-ui-reactiva-godot4-y-localizacion.md) |
| **Pruebas, QA y Benchmarks** | Pirámide de 4 niveles (`clippy/test` → determinismo `BLAKE3` → *Observer Mode* 20/250 años → benchmarks + `tracy`). | [ADR-012](docs/adr/ADR-012-pruebas-benchmarking-balance-y-observabilidad.md) |

---

## Documentación Técnica de Referencia e Investigación Base

| # | Documento | Contenido |
| :-: | :--- | :--- |
| **01** | [Investigación de Referencias y Autopsia Técnica](docs/01-investigacion-referencias.md) | Análisis detallado de HOI4, EU5, *Project Alice*, *Millennium Dawn* y *Terra Invicta*; causas raíz del *late-game lag*. |
| **02** | [Visión, Propuestas de Concepto y Eras 1900–2100+](docs/02-vision-y-propuestas-de-concepto.md) | Diseño completo de las 6 Eras (1900 → 2100 → ∞) y visión de expansión mundial de **Total Horizon**. |
| **03** | [Diseño de Sistemas: Guerra, Política y Economía](docs/03-diseno-sistemas-guerra-y-politica.md) | Profundización en Escalera Nuclear de 5 niveles, Zona Gris/Proxies, Organizaciones Internacionales y economía global. |
| **04** | [Comparativa de Motores y Stack Tecnológico](docs/04-comparativa-motores-y-stack-tecnologico.md) | Comparativa 2026 de Godot 4 + `gdext`, Bevy 0.20, Custom `wgpu`/C++23 y crates Rust base de **Kuro Engine**. |
| **05** | [Arquitectura del Motor y Optimización (Rust DOD/SoA)](docs/05-arquitectura-motor-y-optimizacion.md) | Structs SoA de **Kuro Engine**, presupuesto de memoria/CPU, HPA*, shader LUT+SDF y matriz anti-lag. |
| **06** | [Estructura del Proyecto, GIS, Extensibilidad y Modding](docs/06-estructura-proyecto-datos-y-modding.md) | Árbol completo del monorepo `war`, esquemas `.ron`, pipeline GIS (INEGI / CShapes 2.1) y saves `zstd` + *timelapse*. |
| **07** | [Roadmap Global y Gestión de Riesgos](docs/07-roadmap-y-plan-ejecucion.md) | Fases de largo plazo hacia la campaña mundial 1900–2100+ y mitigación de riesgos. |
| **08** | [Análisis Inicial de Stack y Estrategia MVP México](docs/08-mvp-mexico-guerra-y-arquitectura.md) | Justificación del stack para 1 dev + IA y borrador inicial (cronograma oficial actualizado en [PLAN-FASES-Y-TAREAS.md](docs/PLAN-FASES-Y-TAREAS.md)). |

---

## Próximo Paso: Tarea `T-01` (Fase 0)

Cuando decidas comenzar a programar, empezamos directamente por **`T-01` a `T-05`** ([PLAN-FASES-Y-TAREAS.md](docs/PLAN-FASES-Y-TAREAS.md)):
1. Verificar `rustc`/`cargo` y **Godot 4.6+** en tu máquina.
2. Inicializar el workspace Rust de **Kuro Engine** (`crates/kuro-*`) con lints estrictos y `tools/verify.ps1`.
3. Levantar el proyecto `client-godot/` conectado a `KuroBridge` corriendo el reloj desde Rust a 120 FPS.
