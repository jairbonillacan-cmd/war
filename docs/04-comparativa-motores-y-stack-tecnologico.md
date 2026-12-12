# 04 — Comparativa de Motores y Propuestas de Stack Tecnológico (Estado 2026)

> **La regla de oro de los Grand Strategy Games (GSG):**  
> Un juego como HOI4 o EU5 tiene dos mitades con exigencias opuestas:
> 1. **La Simulación (CPU/Memoria):** Debe procesar miles de localizaciones, decenas de miles de cohortes POP, mercados, logística e IA en < 2 ms/día, en paralelo y de forma determinista. **Aquí Rust (o C++23) con Diseño Orientado a Datos es imbatible.**
> 2. **La Presentación y UI (80% del esfuerzo real del juego):** Docenas de ventanas con tablas ordenables, gráficos económicos, árboles tecnológicos, tooltips anidados, alertas, mapas interactivos con 15 modos de visualización y shaders de fronteras. **Aquí escribir un motor de UI desde cero destruye la productividad del proyecto.**

Por eso la decisión arquitectónica más inteligente que puedes tomar es **DESACOPLAR totalmente el Núcleo de Simulación (`sim-core` en Rust puro, cero dependencias gráficas)** de la **Capa de Cliente (Render de Mapa + UI + Audio)**.

---

## 1. Propuestas Concretas de Stack Tecnológico

### Propuesta Stack 1 (RECOMENDADA PARA TERMINAR Y LANZAR EL JUEGO):  
**Núcleo Rust Puro (`sim-core` DOD/SoA) + Cliente Godot 4.6/4.7 (vía `godot-rust` / `gdext`)**

```mermaid
flowchart LR
    subgraph RUST["Núcleo Nativo en Rust (Cero GC, Multi-hilo, Determinista)"]
        SIM["sim-core\nSoA + Rayon + Punto Fijo"]
        MAP["sim-map\nGrafo CSR + HPA*"]
        AI["sim-ai\nIA Jerárquica Paralela"]
        MOD["sim-script\nBytecode + Luau/WASM"]
    end
    subgraph BRIDGE["Puente GDExtension (gdext)"]
        SNAP["Snapshot Double-Buffer\n+ Cola de Comandos\n+ LUT binaria de 64 KB"]
    end
    subgraph GODOT["Cliente Godot 4.6/4.7 (Presentación)"]
        SHADER["Shaders de Mapa GPU\nID Map + LUT + SDF"]
        UI["UI Completa Control\nTablas, Gráficos, Tooltips"]
        AUDIO["Audio / Input / Escenas"]
    end
    RUST <--> BRIDGE
    BRIDGE <--> GODOT
```

- **Por qué gana para 1–5 desarrolladores:**
  - **Velocidad de motor:** 100% de la simulación pesada corre en Rust compilado a código máquina nativo con SoA, SIMD y `rayon`. Godot **nunca** ejecuta lógica de simulación en GDScript; solo dibuja lo que Rust ya calculó.
  - **Productividad de UI brutal:** Godot 4.6/4.7 ofrece `Control`, `Tree`, `ScrollContainer`, temas, anclajes, localización y editor visual maduro. Construir 40 pantallas de ledger, diplomacia, gabinete y diseñador militar toma **semanas en lugar de años**.
  - **Integración madura en 2026:** `godot-rust` (`gdext`) junto a las mejoras de tipado estricto (non-nullable) de Godot 4.6+ hace que el puente Rust ↔ Godot sea sólido y seguro.
  - **Evita el cuello de botella FFI:** No pasamos 150,000 POPs cada frame por FFI. Rust genera un **buffer binario plano (LUT de colores del mapa de ~64 KB)** por frame para el shader de mapa, y la UI solo consulta en *lazy pull* los datos de la pantalla que el jugador tiene abierta en ese momento.
- **Desventajas:** Mantienes dos ecosistemas (Rust + Godot), y debes disciplinarte para que **cero reglas del juego** se filtren a GDScript.

---

### Propuesta Stack 2 (RECOMENDADA PARA EQUIPO 100% RUST / PURISTAS DE ARQUITECTURA):  
**100% Rust — `sim-core` (SoA) + Bevy 0.20 (`wgpu` + `bsn!`)**

- **Cómo funciona:** Todo el proyecto vive en un único `Cargo.toml` workspace. La simulación principal vive en un recurso/mundo **SoA dedicado** (para evitar fragmentación de arquetipos ECS y mantener determinismo total), y Bevy 0.20 se encarga de la ventana, cámara, renderizado de mapa en `wgpu`/WGSL, instanciación de unidades y UI con `bevy_ui` + `bsn!` (o `egui` para herramientas de desarrollo).
- **Ventajas:**
  - Un solo lenguaje, un solo compilador, cero FFI, depuración unificada con `tracy` / `puffin`.
  - Acceso directo a **Compute Shaders de `wgpu`** (perfecto para generar SDFs de fronteras en tiempo real con *Jump Flooding Algorithm* y renderizar decenas de miles de elementos a 120+ FPS).
  - Excelente paralelismo nativo y seguridad de memoria garantizada en compilación.
- **Desventajas:**
  - Bevy sigue evolucionando rápido (~cada pocos meses hay cambios de API entre versiones menores; en un proyecto de 3 años implica migrar código periódicamente).
  - Aunque Bevy 0.20 mejoró escenas y UI con `bsn!`, construir interfaces ultra densas de estrategia (tablas virtualizadas de 500 filas, tooltips anidados tipo Crusader Kings 3 / EU5, gráficas interactivas) requiere bastante más ingeniería manual que en Godot.

---

### Propuesta Stack 3 (MÁXIMA POTENCIA CUSTOM / ESTILO ESTUDIO PROPIO):  
**Motor Propietario en Rust (`sim-core` + `wgpu` + `RmlUi` / `Slint`) o C++23 DOD (estilo *Project Alice*) + Vulkan/SDL3 + `RmlUi`**

- **Cómo funciona:** Sin motor comercial ni de terceros. Construyes exactamente el renderizador de mapa 2D/3D ligero que un GSG necesita (un GSG no necesita raytracing ni físicas Ragdoll) usando `wgpu` (en Rust) o `SDL3 + Vulkan/WebGPU` (en C++23), y usas **`RmlUi`** (HTML/CSS nativo para videojuegos, muy usado en UIs de estrategia complejas) para las ventanas.
- **Ventajas:**
  - Binario diminuto (<30 MB), arranque en <1 segundo, control del 100% sobre cada byte de memoria y cada *draw call*.
  - Cero dependencia de actualizaciones ajenas (inmune al *API churn* de Bevy o decisiones de motores externos).
  - Rendimiento teórico máximo absoluto (al nivel de *Project Alice*).
- **Desventajas:**
  - Gran inversión inicial de 3–6 meses en infraestructura básica (entrada, texto internacional/HarfBuzz, DPI scaling, audio, empaquetado de assets, depurador visual) antes de empezar el juego real.
  - Con C++ pierdes la garantía en tiempo de compilación contra *data races* que Rust ofrece al paralelizar la simulación.

---

### Qué NO recomendamos para el núcleo de simulación (y por qué)

| Tecnología | Por qué NO usarla en el *core* de simulación |
| :--- | :--- |
| **GDScript / Python / JavaScript** | 30x–100x más lentos, tipado dinámico o *overhead* de intérprete; inviable para simular 12,000 localizaciones y 120,000 cohortes POP a Velocidad 5. |
| **Unity (C# clásico OOP) / Unreal (Blueprints/Actors)** | Los *Garbage Collector spikes* (C#) o el enorme peso por `AActor` (Unreal) están pensados para 3D de acción, no para bases de datos masivas de estrategia. (Unity DOTS/Burst sí puede ser rápido, pero ata tu propiedad intelectual a un motor propietario con historial de cambios de licencia). |
| **POO clásica con punteros (`Box`, `Rc`, `shared_ptr`)** | Aunque uses Rust o C++, si modelas cada provincia y ejército como objetos dispersos en el heap, repetirás el cuello de botella de caché de HOI4. **El lenguaje ayuda, pero la arquitectura de datos (SoA) es lo que da el 10x de velocidad.** |

---

## 2. Tabla Comparativa Final de Stacks

| Dimensión | Stack 1: Rust Core + Godot 4.6+ (`gdext`) | Stack 2: 100% Rust + Bevy 0.20 | Stack 3A: Rust Custom (`wgpu` + `RmlUi`) | Stack 3B: C++23 DOD (`SDL3/Vulkan` + `RmlUi`) |
| :--- | :---: | :---: | :---: | :---: |
| **Velocidad de Simulación** | ⭐⭐⭐⭐⭐ (Rust SoA) | ⭐⭐⭐⭐⭐ (Rust SoA) | ⭐⭐⭐⭐⭐ (Rust SoA) | ⭐⭐⭐⭐⭐ (C++ SoA) |
| **Seguridad en Multi-Hilo** | ⭐⭐⭐⭐⭐ (Borrow Checker) | ⭐⭐⭐⭐⭐ (Borrow Checker) | ⭐⭐⭐⭐⭐ (Borrow Checker) | ⭐⭐⭐ (Manual / Sanitizers) |
| **Velocidad creando UI de GSG** | ⭐⭐⭐⭐⭐ (Editor + Control) | ⭐⭐⭐ (`bevy_ui` + `bsn!`) | ⭐⭐⭐⭐ (HTML/CSS nativo) | ⭐⭐⭐⭐ (HTML/CSS nativo) |
| **Tiempo al primer prototipo visual** | **3–5 semanas** | 6–10 semanas | 12–20 semanas | 14–24 semanas |
| **Estabilidad a 4 años** | Muy Alta | Media (API churn) | Total | Total |
| **Curva de depuración / Tooling** | Alta (Editor Godot + Cargo) | Media (Code-first) | Baja (debes crear tus tools) | Media (RenderDoc/Tracy) |
| **Veredicto** | **Mejor balance para enviar un juego real** | **Mejor si quieres 100% Rust puro** | **Mejor motor propietario en Rust** | **Mejor si ya dominas C++ senior** |

---

## 3. Decisión Clave que Elimina el Riesgo: "Simulación Agnostic-First"

Independientemente de si eliges **Stack 1 (Rust + Godot)**, **Stack 2 (Rust + Bevy)** o **Stack 3A (Rust + wgpu)**:

> **Escribe el 100% de la simulación, el mapa lógico, la IA, el modding y el multijugador en crates de Rust puro sin ninguna dependencia de Godot ni de Bevy.**

De ese modo:
1. Puedes empezar hoy mismo con **Fase 0 (Simulador Headless en Rust)** y medir benchmarks reales de rendimiento en una semana.
2. Si eliges **Godot + `gdext`** para avanzar rápido en UI y en 2 años decides migrar el cliente gráfico a un renderizador `wgpu` propio o a Bevy, **el 85% del valor de ingeniería (tu simulación, IA, datos y saves) se migra intacto sin reescribir una sola regla del juego**.

---

## 4. Stack Complementario Recomendado (Crates de Rust Probados)

| Subsistema | Crate / Tecnología en Rust | Por qué |
| :--- | :--- | :--- |
| **Paralelismo determinista** | `rayon` (con reducción ordenada) | Paraleliza bucles SoA en todos los núcleos sin gestionar hilos a mano. |
| **Aritmética determinista** | `fixed` (o nuevo tipo propio `FixedI64` sobre `i64`) | Cero divergencias de punto flotante entre CPUs Intel/AMD/ARM; multijugador sin *desyncs*. |
| **Mapas Hash deterministas** | `indexmap` + `rustc-hash` / `ahash` con semilla fija (o índices planos `Vec<T>`) | `std::collections::HashMap` aleatoriza orden de iteración y rompe determinismo. |
| **Serialización y Saves** | `rkyv` (zero-copy) o `postcard` + `zstd` | Guardado/carga en <50 ms y archivos compactos. |
| **Datos / Modding declarativo** | `ron` o `toml` + `serde` | Legible por humanos y modders, rápido de compilar a binario en carga. |
| **Scripting de Mods** | `mlua` (modo **Luau**) + opcional `wasmtime` | Luau da velocidad tipo bytecode con sintaxis amigable; WASM permite mods de rendimiento nativo. |
| **Profiling de CPU** | `tracy-client` / `puffin` | Imprescindible desde la semana 1 para medir exactamente cada microsegundo de cada fase del tick. |
| **Red / Multijugador** | `quinn` (QUIC) o `renet` (UDP confiable) + Lockstep | Solo envía comandos del jugador + checksum por tick (ancho de banda mínimo). |
