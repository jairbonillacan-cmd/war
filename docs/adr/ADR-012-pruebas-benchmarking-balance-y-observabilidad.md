# ADR-012: Estrategia de Pruebas, Benchmarking Continuo, Telemetría de Balance y Observabilidad (Kuro Engine)

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Proyecto / Estudio / Motor:** Total Horizon · Devand · Kuro Engine
- **Relacionado con:** [ADR-002](ADR-002-motor-dod-soa-y-determinismo-fx64.md), [ADR-008](ADR-008-ia-jerarquica-y-arquitectura-para-solo-dev-con-ia.md), [PRD.md](../PRD.md) (`NFR-01`, `NFR-03`, `NFR-05`, `NFR-08`)

---

## Contexto

En un Grand Strategy desarrollado por **1 persona + agentes de IA**, el peligro más silencioso no es un error de sintaxis (que Rust atrapa al instante), sino:
1. **Regresiones de rendimiento:** Un cambio inocente que añade una asignación en el bucle diario y sube el tick de `0.18 ms` a `3.5 ms`.
2. **Rupturas silenciosas de balance:** La economía se va a bancarrota global en 1948, o la IA deja de producir rifles, o un frente queda congelado para siempre.
3. **Desincronización del determinismo:** Alguien introduce un `HashMap` o una iteración no ordenada en un hilo paralelo.

---

## Opciones Consideradas

### Opción 1: Pirámide de 4 Capas Automatizadas en `kuro-headless` + Profiling `tracy` + Lints Estrictos (ELEGIDA)
- **Pros:** Valida corrección, determinismo, balance de 20–250 años y presupuesto de CPU en segundos desde la terminal antes de cada commit; ideal para flujos asistidos por IA.
- **Contras:** Requiere escribir los tests de invariantes y escenarios headless junto con cada nueva mecánica (~15% de tiempo extra por tarea que ahorra 5x en debugging posterior).

### Opción 2: Pruebas únicamente manuales abriendo Godot
- **Pros:** Cero esfuerzo inicial en tests.
- **Contras:** Imposible detectar regresiones en el año 2080 o en la lógica de la IA tras 30 horas de juego; al trabajar con IA, las regresiones se acumulan exponencialmente.

---

## Decisión

Implementamos una **Pirámide de Calidad de 4 Niveles** ejecutable con un único comando (`tools/verify.ps1`):

1. **Nivel 1 — Lints y Pruebas Unitarias + Invariantes (`cargo clippy` + `cargo test`):**
   - `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]` en `kuro-core`, `kuro-map` y `kuro-ai`.
   - Tests unitarios para fórmulas de combate, suministro/embolsamiento, aritmética saturada `Fx64`, carga y validación de todos los `.ron` de `data/`, y evaluación del bytecode de eventos.
   - **Test de Invariantes Post-Tick:** Ninguna población < 0, ningún `Control` fuera de `0..=10_000`, ningún Cuerpo apuntando a localización impasable o inválida, ninguna referencia huérfana en `WorldState`.
2. **Nivel 2 — Gate de Determinismo y Persistencia (`cargo test --test determinism`):**
   - **Test Multi-Núcleo estilo *Factorio FFF #415*:** Corre el mismo escenario forzando **`RAYON_NUM_THREADS=1`, `2`, `4` y `8`** → exige checksum `BLAKE3` idéntico bit a bit (detecta bugs de orden de finalización dependientes del conteo de núcleos).
   - Corre **100 días seguidos vs. 50 días + save + load + 50 días** → exige checksum `BLAKE3` idéntico.
3. **Nivel 3 — Suite de Balance *Observer Mode* (`kuro-headless --audit`):**
   - Corre automáticamente 20 años del escenario principal (*México Fragmentado*) en < 2 segundos y verifica aserciones de salud:
     - Ocurrieron guerras, combates reales y al menos 1 Tratado de Paz.
     - Las facciones IA produjeron armamento, investigaron tecnologías y construyeron edificios.
     - La deuda y la población permanecen dentro de bandas razonables (sin explosiones ni colapsos totales).
   - **Test de Resistencia 250 Años (1900 → 2150):** Corre en CI nocturna o al cerrar fase para validar `NFR-05` (cero *overflow*, memoria estable, rendimiento plano).
4. **Nivel 4 — Presupuesto de Rendimiento, Profiling y Consola Debug `F1` (Estilo Jomini):**
   - Mide `p50` y `p99` en microsegundos de cada fase del tick (Combate, Logística, Economía, POPs, Eventos, IA) tanto en mapa de México como en mapa sintético mundial (15,000 locs).
   - Alerta si se excede el presupuesto (`0.20 ms/día` México `v0.1`; `1.5 ms/día` Mundo `v1.0`).
   - **Consola Debug Ultraligera (`F1`, desde `v0.1`):** ~6 comandos rápidos en `KuroCommand` (`observe`, `reload_data`, `fire_event <id>`, `give_resources`, `toggle_debug_ids`, `dump_checksum`) + tooltips debug con `loc_id`/`state_id`/`ai_score` para iterar 5x más rápido siendo 1 persona + IA.
   - Feature flag opcional `--features tracy` para inspeccionar *flamegraphs* en vivo cuando se optimice un cuello de botella.

---

## Consecuencias

- **Positivas:**
  - Confianza absoluta al iterar rápido con agentes de IA: cada tarea se valida objetivamente antes de marcarla pulida.
  - Garantiza que **Kuro Engine** mantenga su ventaja principal (velocidad extrema sin *late-game lag*) desde la Semana 1 hasta el año 2150+.
- **Negativas / Costos:**
  - Ninguna tarea se considera terminada hasta que `tools/verify.ps1` pase en verde (disciplina estricta pero ligera: tarda < 15 segundos en ejecución normal).

---

## Implementación Progresiva (Lean MVP `v0.1` → `v0.2`)

- **En MVP `v0.1` (Base):** `tools/verify.ps1` corriendo **Niveles 1 y 2** (`cargo fmt`, `clippy` estricto, tests unitarios/invariantes, gate de determinismo `BLAKE3` 1 hilo vs N hilos y save/load) + benchmark básico en `kuro-headless` + corrida de 20 años sin crash (y 150 años en `T-22`).
- **En `v0.2`:** Suite formal de regresión de balance (`kuro-headless --audit` con métricas CSV/JSON) e integración de `tracy-client` para *flamegraphs* en vivo.
