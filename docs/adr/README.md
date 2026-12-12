# Índice de Architecture Decision Records (ADRs) — Total Horizon / Kuro Engine

> **Desarrolladora:** Devand · **Juego:** Total Horizon · **Motor:** Kuro Engine  
> Cada ADR especifica tanto la **arquitectura objetivo definitiva** como su **alcance reducido para el Lean MVP `v0.1`** (22 tareas) para evitar sobre-ingeniería temprana sin sacrificar escalabilidad hacia `v0.2`, `v0.3` y `v1.0+`.

| ID | Título | Estado | Implementación `v0.1` → Evolución |
| :-: | :--- | :-: | :--- |
| **[ADR-001](ADR-001-stack-rust-core-godot4-gdext.md)** | Kuro Engine: Rust Puro (`kuro-core`) + Godot 4 (`gdext` `KuroBridge`) | Aceptado | **Completo en `v0.1`** |
| **[ADR-002](ADR-002-motor-dod-soa-y-determinismo-fx64.md)** | Simulación SoA, Punto Fijo `Fx64` y Paralelismo Determinista | Aceptado | **Completo en `v0.1`** |
| **[ADR-003](ADR-003-jerarquia-mapa-estilo-eu5-mexico-simplificado.md)** | Jerarquía de Mapa de 4 Niveles Estilo EU5 para México | Aceptado | **Base `v0.1` (~80 locs tierra)** → `v0.2` (~195 + mar) → `v1.0` (Mundo) |
| **[ADR-004](ADR-004-mapa-hibrido-3d-2d-godot4-shaders.md)** | Renderizado Híbrido 3D ↔ 2D en Godot 4 (Heightmap + LUT + SDF) | Aceptado | **Base `v0.1` (3D suave↔2D + fichas + 3 modos)** → `v0.3` (Modelos 3D + agua) |
| **[ADR-005](ADR-005-guerra-cuerpos-y-desarrollo-armamentistico.md)** | Cuerpos Operacionales, Diseñador Armamentístico y Anti-Bloat | Aceptado | **Base `v0.1` (3 familias tierra + 3 ejes)** → `v0.2/v0.3` (6 familias + módulos) |
| **[ADR-006](ADR-006-motor-eventos-mexico-y-extensibilidad-2100.md)** | Motor de Eventos `.ron` + Bytecode y Extensibilidad `1900 → ∞` | Aceptado | **Base `v0.1` (Bytecode + 15–20 eventos MX)** → `v0.2` (100+ eventos + Luau) |
| **[ADR-007](ADR-007-diplomacia-internacional-y-actores-externos-mvp.md)** | Política Internacional MVP mediante *Off-Map Actors* | Aceptado | **Base `v0.1` (1 Mercado Externo)** → `v0.2` (5 Potencias) → `v1.0` (En Mapa) |
| **[ADR-008](ADR-008-ia-jerarquica-y-arquitectura-para-solo-dev-con-ia.md)** | Utility AI Jerárquica y Workflow para 1 Dev + Agentes de IA | Aceptado | **Base `v0.1` (IA 2 niveles)** → `v0.2` (3 niveles + mapas de influencia) |
| **[ADR-009](ADR-009-concurrencia-hilo-simulacion-y-kurobridge.md)** | Concurrencia (`SimWorkerThread` + `ArcSwap<FrameSnapshot>`) | Aceptado | **Completo en `v0.1`** |
| **[ADR-010](ADR-010-persistencia-saves-versionados-y-timelapse.md)** | Persistencia Binaria `.kurosave` (`postcard + zstd`) y Timelapse | Aceptado | **Base `v0.1` (Save/Load atómico + autosave)** → `v0.3` (Migradores + Timelapse) |
| **[ADR-011](ADR-011-arquitectura-ui-reactiva-godot4-y-localizacion.md)** | UI Reactiva en Godot 4 (`UiStore`, UDF y Localización) | Aceptado | **Base `v0.1` (4 pestañas + tooltips simples)** → `v0.2` (6 pestañas + Fluent `.ftl`) |
| **[ADR-012](ADR-012-pruebas-benchmarking-balance-y-observabilidad.md)** | Pruebas en 4 Niveles, Benchmarking y Observabilidad | Aceptado | **Base `v0.1` (Tests + Determinismo + Bench)** → `v0.2` (Balance CI + `tracy`) |
