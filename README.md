# Total Horizon

**Desarrollado por:** **Devand**  
**Motor:** **Kuro Engine** *(Núcleo de Simulación en Rust DOD/SoA + Capa 3D/2D y UI en Godot 4 vía `gdext`)*  
**Género:** *Grand Strategy* de Guerra, Desarrollo Armamentístico, Política y Construcción (**1900 – 2100+**, extensible indefinidamente)  
**MVP Actual:** **México** *(~195 Localizaciones tácticas en los 32 Estados, estilo Europa Universalis V simplificado + Política Internacional + Eventos de México)*

---

## Documentos Oficiales de Línea Base (Empieza Aquí)

| Documento | Propósito |
| :--- | :--- |
| **[PROPUESTA.md](docs/PROPUESTA.md)** | **Propuesta Integral de Total Horizon:** Cómo adaptamos el mapa de **EU5** a México sin hacerlo 1:1 complicado (~195 localizaciones en 32 Estados + impasables/corredores), los 6 pilares de juego simple pero profundo, los 4 escenarios del MVP y la arquitectura de **Kuro Engine**. |
| **[PRD.md](docs/PRD.md)** | **Product Requirements Document (v1.0):** Especificación formal completa de **Total Horizon** (Devand): tabla de los 32 estados / 8 macrorregiones, requisitos funcionales (`FR-01` a `FR-10`), diseñador de armamento, tablero de política internacional en MVP, 8 categorías de eventos de México, requisitos no funcionales (`NFR-01` a `NFR-08`) y criterios de aceptación (*Definition of Done*). |
| **[docs/adr/README.md](docs/adr/README.md)** | **Architecture Decision Records (`ADR-001` a `ADR-008`):** Decisiones formales de ingeniería de **Kuro Engine** sobre stack Rust+Godot, motor SoA/`Fx64`, jerarquía de mapa EU5 México, shaders 3D/2D, guerra y armamento, motor de eventos `.ron`/Bytecode 2100+, actores externos en MVP e IA/workflow para 1 dev + IA. |

---

## Identidad y Decisiones Oficiales Confirmadas

| Eje | Decisión Oficial (Ver ADR) |
| :--- | :--- |
| **Juego / Estudio / Motor** | **Total Horizon** · **Devand** · **Kuro Engine** (`crates/kuro-*` + `client-godot/`). |
| **Stack de Kuro Engine** | **Rust puro (`kuro-core` SoA/DOD)** + **Godot 4.6/4.7 (Forward+ 3D/2D + `Control` UI)** vía puente delgado `gdext` (`KuroBridge`) — ver [ADR-001](docs/adr/ADR-001-stack-rust-core-godot4-gdext.md). |
| **Optimización y Velocidad** | Tablas planas SoA, grafo CSR, aritmética determinista de punto fijo `Fx64`, `rayon` con doble buffer y ticks multi-frecuencia (**< 0.25 ms/día** en MVP México; **< 1.5 ms/día** en Mundo) — ver [ADR-002](docs/adr/ADR-002-motor-dod-soa-y-determinismo-fx64.md). |
| **Mapa Estilo EU5 (MVP México)** | Jerarquía limpia de 4 niveles (**~195 Localizaciones tácticas → 32 Estados → 8 Macrorregiones → Nación**), corredores/impasables de Sierras Madres y auto-captura por Capital Estatal (estilo EU5) — ver [ADR-003](docs/adr/ADR-003-jerarquia-mapa-estilo-eu5-mexico-simplificado.md). |
| **Gráficos 3D ↔ 2D** | Terreno 3D con heightmap real (INEGI CEM/SRTM) que se aplana a mapa cartográfico 2D al alejar la cámara + ID Map `R16UI` + LUT dinámica + SDF de fronteras + `MultiMeshInstance3D` — ver [ADR-004](docs/adr/ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md). |
| **Guerra y Armamento** | Cuerpos Operacionales (anti-*division spam*) + Diseñador Armamentístico simple de 4 ejes + módulos especiales + *stockpile* consolidado sin lag — ver [ADR-005](docs/adr/ADR-005-guerra-cuerpos-y-desarrollo-armamentistico.md). |
| **Eventos de México y 2100→∞** | Motor de eventos en `.ron` + triggers compilados a Bytecode + Luau opcional, 8 categorías de eventos de México (80–120 en MVP), cero fechas límite hardcodeadas y tecnologías repetibles post-2100 — ver [ADR-006](docs/adr/ADR-006-motor-eventos-mexico-y-extensibilidad-2100.md). |
| **Política Internacional en MVP** | Diplomacia entre facciones mexicanas + **5 Actores Internacionales (*Off-Map*)**: EE.UU., Europa, Bloque Asiático/Euroasiático, LatAm y ONU/Mercados (armas, licencias, comercio, sanciones, alianzas), promovibles sin cambios al mapa mundial — ver [ADR-007](docs/adr/ADR-007-diplomacia-internacional-y-actores-externos-mvp.md). |
| **IA y Workflow (1 Dev + IA)** | Utility AI jerárquica de 3 niveles (`kuro-ai`) + pruebas *headless Observer Mode* en < 2 seg + lints estrictos en Rust (`no unwrap`, `no float`) — ver [ADR-008](docs/adr/ADR-008-ia-jerarquica-y-arquitectura-para-solo-dev-con-ia.md). |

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
| **08** | [Plan Operativo de Sprints — MVP México (12 Semanas)](docs/08-mvp-mexico-guerra-y-arquitectura.md) | Desglose en 6 sprints quincenales (1 Dev + IA), prerrequisitos técnicos y flujo de trabajo. |

---

## Próximo Paso: Arrancar Sprint 1 de Kuro Engine

Todo el diseño de producto y arquitectura de **Total Horizon** está cerrado y versionado. Siguiente hito:
1. Verificar herramientas locales (**Rust `cargo`**, **Godot 4.6+**, **Git**).
2. Inicializar el workspace Rust de **Kuro Engine** (`crates/kuro-types`, `crates/kuro-map`, `crates/kuro-core`, `crates/kuro-headless`, `crates/kuro-godot`) y el cliente `client-godot/`.
3. Correr el primer benchmark *headless* en Rust + la primera vista del mapa híbrido 3D/2D de México en Godot 4.
