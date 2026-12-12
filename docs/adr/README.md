# Índice de Architecture Decision Records (ADRs) — Total Horizon / Kuro Engine

> **Desarrolladora:** Devand · **Juego:** Total Horizon · **Motor:** Kuro Engine

Este directorio documenta las **12 decisiones de arquitectura fundamentales** de **Total Horizon** y **Kuro Engine** siguiendo el formato **ADR (Contexto → Opciones → Decisión → Consecuencias)**. Ninguna decisión aquí registrada se cambia sin crear un ADR superador (`Superseded by ADR-XXX`).

| ID | Título | Estado | Área |
| :-: | :--- | :-: | :--- |
| **[ADR-001](ADR-001-stack-rust-core-godot4-gdext.md)** | Kuro Engine: Núcleo en Rust Puro (`kuro-core`) + Cliente Godot 4 (`gdext`) con Puente FFI Delgado (`KuroBridge`) | Aceptado | Stack y Cliente |
| **[ADR-002](ADR-002-motor-dod-soa-y-determinismo-fx64.md)** | Simulación Orientada a Datos (SoA), Punto Fijo `Fx64` y Paralelismo Determinista | Aceptado | Motor y Rendimiento |
| **[ADR-003](ADR-003-jerarquia-mapa-estilo-eu5-mexico-simplificado.md)** | Jerarquía de Mapa de 4 Niveles Estilo EU5 Simplificado para México (~195 Localizaciones), Proyección y Cruces | Aceptado | Mapa y GIS |
| **[ADR-004](ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md)** | Renderizado Híbrido 3D ↔ 2D Estilo EU5 en Godot 4 (Heightmap + LUT + SDF + Picking 3D + Frentes + MultiMesh) | Aceptado | Gráficos y GPU |
| **[ADR-005](ADR-005-guerra-cuerpos-y-desarrollo-armamentistico.md)** | Cuerpos Operacionales, Diseñador Armamentístico Simple de 4 Ejes y Consolidación Anti-*Stockpile Bloat* | Aceptado | Guerra y Armamento |
| **[ADR-006](ADR-006-motor-eventos-mexico-y-extensibilidad-2100.md)** | Motor de Eventos Data-Driven (`.ron` + Bytecode + Luau) y Extensibilidad Temporal `1900 → ∞` | Aceptado | Eventos y Modding |
| **[ADR-007](ADR-007-diplomacia-internacional-y-actores-externos-mvp.md)** | Política Internacional en MVP México mediante *Off-Map Geopolitical Actors* Promovibles a Mapa Mundial | Aceptado | Diplomacia |
| **[ADR-008](ADR-008-ia-jerarquica-y-arquitectura-para-solo-dev-con-ia.md)** | IA Utilitaria Jerárquica Paralela y Flujo de Ingeniería Optimizado para 1 Dev + Agentes de IA | Aceptado | IA y Workflow |
| **[ADR-009](ADR-009-concurrencia-hilo-simulacion-y-kurobridge.md)** | Concurrencia, `SimWorkerThread`, Doble Buffer Lock-Free (`ArcSwap`) y Protocolo de Comandos (`KuroBridge`) | Aceptado | Concurrencia y Puente |
| **[ADR-010](ADR-010-persistencia-saves-versionados-y-timelapse.md)** | Persistencia, Formato Binario Versionado (`.kurosave`), Escritura Atómica, Migraciones y Timelapse | Aceptado | Saves y Persistencia |
| **[ADR-011](ADR-011-arquitectura-ui-reactiva-godot4-y-localizacion.md)** | Arquitectura de UI Reactiva en Godot 4 (`UiStore`, UDF, Tooltips con Bloqueo y Localización Fluent `.ftl`) | Aceptado | UI / UX y Localización |
| **[ADR-012](ADR-012-pruebas-benchmarking-balance-y-observabilidad.md)** | Estrategia de Pruebas en 4 Niveles, Benchmarking Continuo, Telemetría de Balance y Profiling (`tracy`) | Aceptado | Calidad, QA y Benchmarks |
