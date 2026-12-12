# ADR-008: IA Utilitaria Jerárquica Paralela y Flujo de Ingeniería Optimizado para 1 Dev + Agentes de IA

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Relacionado con:** [PRD.md](../PRD.md) (`FR-09`, `NFR-01`, `NFR-07`, `NFR-08`)

---

## Contexto

El proyecto será desarrollado por **1 desarrollador humano colaborando intensivamente con agentes de IA**. En juegos de Gran Estrategia existen dos puntos donde los proyectos pequeños suelen colapsar:
1. Una **IA espagueti** llena de cientos de `if/else` que hace trampas absurdas, se congela o mata el rendimiento del tick.
2. Un **código mal estructurado** donde la IA generativa introduce regresiones silenciosas porque no existen límites claros de módulos ni pruebas automáticas rápidas.

---

## Opciones Consideradas

### Opción 1: Utility AI Jerárquica de 3 Niveles en Rust + Suite de Tests Headless y Convenciones AI-Friendly (ELEGIDA)
- **Pros:** Fácil de entender, depurar y balancear (cada decisión tiene un puntaje legible `"construir_fabrica_militar: 82"`), determinista, paralelizable por país/teatro, y las simulaciones *Observer Mode* en CLI validan 20 años de partida en < 2 segundos tras cada cambio de código.
- **Contras:** Requiere diseñar pesos utilitarios normalizados y un mapa de influencia simple sobre el grafo CSR.

### Opción 2: Árboles de Comportamiento rígidos o Scripts manuales por escenario
- **Pros:** Comportamiento predecible en escenarios guionizados.
- **Contras:** Se rompe en cuanto el jugador hace algo inesperado o cambia el escenario (ej. de *México Fragmentado* a *32 Estados Libres* o *Mapa Mundial*).

### Opción 3: Redes Neuronales / Reinforcement Learning en tiempo real
- **Pros:** Suena moderno.
- **Contras:** Costo computacional prohibitivo, caja negra imposible de balancear cuando cambian reglas, y pésima mantenibilidad para 1 persona.

---

## Decisión

1. **Arquitectura de Utility AI en `crates/kuro-ai` (Patrón Dave Mark en Punto Fijo `Fx64`):**
   - **Motor Matemático `utility.rs` (~120 líneas en `Fx64`):**
     - **Consideraciones Normalizadas (`0..=10_000`) con Regla de Veto (`0` = acción inválida).**
     - **4 Curvas de Respuesta predefinidas** (lineal, cuadrática `x²`, raíz y escalón) configurables desde `.ron` para moldear urgencia sin `if/else` espagueti.
     - **Factor de Compensación (*Compensation Factor*):** `score + (1 - score) * (1 - 1/N) * score` para que decisiones multi-criterio compitan de forma justa contra decisiones simples.
     - **Momentum / Inercia (`+12%` al objetivo activo):** Elimina el *strobing* (ejércitos oscilando ida y vuelta entre dos provincias cada día).
   - **Niveles Jerárquicos:**
     - **Nivel 1 — Estratega Nacional (Mensual, escalonado por cubetas):** Evalúa presupuesto, leyes, construcción, armamento, investigación y diplomacia sobre Actores Relevantes `O(N * k)`, nunca `O(N^2)`.
     - **Nivel 2 — Planificador de Teatros y Frentes (Semanal en `v0.2+`):** Construye un **Mapa de Influencia** plano (`Vec<i32>` estilo *Red Blob Games*) para asignar Cuerpos a frentes.
     - **Nivel 3 — Ejecutor Táctico (Diario solo en guerra activa):** Decide ataques donde la proporción de combate + terreno + suministro sea favorable, cubre huecos en el frente y ordena retirada antes de quedar embolsado.
   - **Cero trampas invisibles en dificultad Normal:** La IA juega con exactamente las mismas reglas de logística, armamento y presupuesto que el jugador (los niveles de dificultad solo aplican modificadores transparentes configurables).
2. **Convenciones de Repositorio Optimizadas para 1 Dev + Agentes de IA:**
   - **Crates pequeños y con responsabilidades únicas:** Ningún archivo fuente debe superar ~500 líneas; cada subsistema (`combat.rs`, `logistics.rs`, `weapons.rs`, `politics.rs`, `events.rs`, `diplomacy.rs`) vive aislado para que los agentes de IA trabajen con contexto mínimo y precisión máxima.
   - **Pruebas Headless como Red de Seguridad:**
     - `cargo test` valida invariantes matemáticos (sin población negativa, sin recursos NaN/overflow, determinismo `1 hilo == N hilos`).
     - `cargo run -p kuro-headless -- --scenario mexico_blocks --years 20` corre una campaña completa de IA sin abrir Godot en **< 2 segundos** e imprime métricas de salud (guerras libradas, tratados de paz, PIB, armas producidas, ms/día).
   - **Escenas de Godot en Texto Plano y Modular:** Cada pestaña de UI (`politics_panel.tscn`, `weapons_panel.tscn`, `map_view.tscn`) es una escena independiente conectada al `KuroBridge`, permitiendo a la IA construir o modificar paneles sin colisiones y al desarrollador ajustar estilo visualmente en el editor.
   - **Lints Estrictos en CI Local:** `#![deny(clippy::unwrap_used, clippy::float_arithmetic)]` dentro de `crates/kuro-core` para impedir errores de runtime o ruptura de determinismo.

---

## Consecuencias

- **Positivas:**
  - La IA del juego es transparente, depurable (puedes inspeccionar exactamente por qué Nuevo León decidió construir blindados o aliarse con Jalisco) y rapidísima.
  - Trabajar 1 persona con agentes de IA alcanza velocidad de equipo pequeño porque el compilador Rust + *Observer Mode* en 2 segundos detectan regresiones al instante.
- **Negativas / Costos:**
  - Exige mantener actualizado el escenario de prueba en `kuro-headless` cada vez que se agrega una mecánica nueva (inversión mínima que ahorra semanas de debugging).

---

## Implementación Progresiva (Lean MVP `v0.1` → `v0.2`)

- **En MVP `v0.1` (Base):** Utility AI limpia de **2 Niveles** (Estratega mensual: fábricas/armas/tech/guerra-paz + Táctico diario: cubre frontera con enemigos, ataca con ventaja y defiende capital), probada en el escenario único *México Fragmentado (8 Bloques)*.
- **En `v0.2`:** Se incorpora el nivel intermedio de **Planificador de Teatros con Mapas de Influencia** para gestionar múltiples frentes simultáneos, desembarcos, aire y los 32 estados.
