# 07 — Roadmap de Ejecución, Hitos y Gestión de Riesgos

> **Realidad dura del desarrollo de Grand Strategy Games:**  
> El 95% de los proyectos indie de tipo HOI4/EU5 fracasan no por falta de buenas ideas, sino por **intentar construir todo el planeta y los 200 años de contenido antes de demostrar que el bucle central es divertido y rápido**.  
> Este roadmap está diseñado para darte resultados tangibles, medibles y jugables en cada etapa, minimizando el riesgo de abandono.

---

## 1. Fases de Desarrollo (De 0 a Producto Jugable)

```mermaid
flowchart LR
    F0["Fase 0 (Sem 1–4)\nCore Headless + Benchmark\n(Solo Rust)"] --> F1["Fase 1 (Meses 2–4)\nMapa GPU + Cliente\n(CShapes + LUT/SDF + UI Base)"]
    F1 --> F2["Fase 2 (Meses 5–8)\nVertical Slice Jugable\n(1 Teatro + 20 Años)"]
    F2 --> F3["Fase 3 (Meses 9–14)\nMotor Multi-Era 1900–2100\n(Nuclear, Proxies, IOs, Ciber, Órbita)"]
    F3 --> F4["Fase 4 (Meses 15–18+)\nExtensibilidad 2100+, Mod SDK,\nMultijugador y Pulido"]
```

### Fase 0 (Semanas 1–4): Prueba de Rendimiento *Headless* en Rust
*Objetivo:* Demostrar matemáticamente que nuestro motor SoA corre a velocidad brutal antes de invertir meses en gráficos o arte.
- **Entregables concretos:**
  - Workspace Rust (`sim-types`, `sim-map`, `sim-core`, `sim-headless`).
  - Mundo sintético de prueba con **15,000 localizaciones, 250 naciones, 150,000 cohortes POP y 3,000 formaciones**.
  - Planificador multi-frecuencia (Diario/Semanal/Mensual) paralelizado con `rayon` + punto fijo `Fx64`.
  - Test automático de **Determinismo** (correr 10 años en 1 hilo vs 8 hilos y verificar checksum BLAKE3 idéntico).
- **Criterio de éxito (Gate):** Simular 10 años completos (3,650 días) en **< 6 segundos** (< 1.6 ms/día) y guardar/cargar en < 50 ms.

### Fase 1 (Meses 2–4): Mapa Interactivo GPU y Puente con Cliente
*Objetivo:* Ver el mundo real de 1900–2026 corriendo a 120 FPS con selección de localizaciones y modos de mapa instantáneos.
- **Entregables concretos:**
  - `tools/map-compiler` ingiriendo **CShapes 2.1 + Natural Earth + GEBCO** para generar textura `R16UI`, grafo CSR y clústeres HPA*.
  - Cliente elegido (**Godot 4.6+ vía `gdext`** o **Bevy 0.20**).
  - Shader de mapa con **ID Lookup + LUT dinámica (<64 KB) + SDF de fronteras (JFA)**.
  - Cámara estratégica fluida (pan, zoom, rotación sutil, 5 modos de mapa: Político, Terreno, Control, Población, Suministro).
  - HUD mínimo: barra de tiempo (Pausa, Vel 1–5), inspector de localización seleccionada, panel nacional básico.
- **Criterio de éxito (Gate):** 120 FPS constantes mientras el reloj corre a Velocidad 5 sin tirones de UI.

### Fase 2 (Meses 5–8): *Vertical Slice* Jugable (Escenario Acotado)
*Objetivo:* Validar que el juego **es realmente divertido** en una porción manejable antes de llenar 200 años y 250 países.
- **Escenario recomendado para el Vertical Slice:**
  - *Opción 1 (Foco Guerra + Política clásica):* **Europa y Mediterráneo (1936–1955)** — prueba frentes, logística, producción, alianzas y llegada temprana de la era nuclear.
  - *Opción 2 (Foco Guerra Fría / Moderno):* **Crisis Multipolar (1960–1985 o 2026–2045)** — prueba proxies, sanciones, Escalera Nuclear, drones/ciber e IOs.
- **Entregables concretos:**
  - Bucle jugable completo: economía y mercados dinámicos, cohortes POP, Control/Proximidad, Bloques de Poder + Gabinete, Cuerpos Operacionales en frentes con suministro real, IA funcional que declara guerras, defiende frentes y negocia paz.
  - Primeras 5 **Situaciones Dinámicas** (ej. *Crisis Fronteriza, Bloqueo Comercial, Carrera Armamentística, Insurgencia Regional, Colapso de Deuda*).
- **Criterio de éxito (Gate):** Puedes jugar 3 horas seguidas con ganas de "un mes más", y la IA compite coherentemente sin hacer spam ni congelar el reloj.

### Fase 3 (Meses 9–14): Expansión Multi-Era 1900–2100
*Objetivo:* Escalar el motor validado a la campaña global completa de 200 años.
- **Entregables concretos:**
  - Datos de escenarios globales para **1900, 1936, 1950, 1991, 2026 y 2060** (generados con CShapes + HYDE + curación manual de potencias clave).
  - Implementación completa de los **6 Dominios** (Tierra, Mar, Aire/Misiles, Escalera Nuclear de 5 niveles, Ciber/Info, Orbital).
  - Sistema completo de **Organizaciones Internacionales (IOs)** (Sociedad de Naciones, ONU, OTAN, UE, bloques dinámicos).
  - **Automatización nativa** para el jugador (delegación de economía, comercio y teatros secundarios).
  - Pruebas *Observer Mode* de 200 años automáticas en `tools/balance-runner` (verificar que la población, inflación, fronteras y rendimiento se mantengan sanos desde 1900 hasta 2100).

### Fase 4 (Meses 15–18+): Extensibilidad Post-2100, Modding SDK y Multijugador
*Objetivo:* Convertir el juego en una plataforma viva e infinita.
- **Entregables concretos:**
  - Capa de **Era VI+ (2100→∞)** con tecnologías de frontera repetibles, crisis emergentes del siglo XXII y un **Mod de Ejemplo oficial** (`era_2100_2250_orbital`) que pruebe de punta a punta la extensibilidad sin tocar código Rust.
  - Runtime de mods **Capa 2 (Bytecode) + Capa 3 (Luau / WASM)** con documentación, validador CLI y hot-reload de datos.
  - Multijugador **Lockstep** (`sim-net`) aprovechando el determinismo nativo construido desde la Fase 0.
  - Pulido de UX/UI, tutorial interactivo, audio adaptativo por era y sistema de *Timelapse* post-partida.

---

## 2. Ajuste Realista según Tamaño del Equipo

| Recurso | Si eres **1 persona (Solo Dev)** | Si son **3–5 personas (Equipo Indie)** |
| :--- | :--- | :--- |
| **Propuesta de concepto ideal** | **Propuesta B (*Escalation Protocol*)** o **Propuesta A** con ~5,000–8,000 localizaciones iniciales. | **Propuesta A (*Sovereign Century*)** completa (12k–15k localizaciones) con puerta a Propuesta C. |
| **Stack recomendado** | **Stack 1 (Rust Core + Godot 4.6+ `gdext`)** — obligatorio ahorrar meses de UI. | **Stack 1 (Rust + Godot)** o **Stack 2 (100% Rust + Bevy 0.20)** si todos aman Rust. |
| **Estrategia de contenido** | 100% sistémico (Situaciones + IOs + generadores GIS); **cero** eventos escritos uno a uno para 200 países. | Sistémico + contenido narrativo curado para las 12–15 potencias principales por era. |
| **Horizonte a Early Access / Demo** | 10–14 meses (Vertical Slice sólido + 1–2 escenarios). | 12–18 meses (Campaña completa 1900–2100+). |

---

## 3. Los 5 Riesgos Más Peligrosos (y Cómo Blindarnos)

1. **Riesgo: "Escribir un motor durante 2 años sin tener juego."**  
   - *Mitigación:* Por eso recomendamos **Rust `sim-core` + Godot 4** (o Bevy) en vez de escribir renderer + UI desde cero, y exigimos un **Vertical Slice jugable en el Mes 5–8**.
2. **Riesgo: "El *late game* de 2060–2150 se vuelve aburrido porque el jugador ya ganó en 1960."**  
   - *Mitigación:* **Control/Proximidad** (expandirse demasiado encarece la administración), **Escalera Nuclear** (no puedes anexionar superpotencias trivialmente), **Transición Demográfica/Climática** y **Situaciones de Crisis** que desafían específicamente a los hegemones (coaliciones, guerras comerciales, crisis internas de Bloques de Poder).
3. **Riesgo: "Parálisis por microgestión al cubrir 200+ años."**  
   - *Mitigación:* **Cuerpos Operacionales** en vez de 300 divisiones + **Automatización por Políticas** desde la Fase 2.
4. **Riesgo: "Romper el determinismo al introducir multi-hilo."**  
   - *Mitigación:* Prohibir `HashMap` estándar y `f32`/`f64` en `sim-core`; CI automática corriendo `cargo test determinism_10yr` en cada commit.
5. **Riesgo: "Querer dibujar arte 3D AAA de tanques/soldados de 6 eras."**  
   - *Mitigación:* Estética **cartográfica militar de sala de situación** (mapa táctico estilizado de altísima calidad, símbolos OTAN/heráldicos claros, íconos vectoriales nítidos y tipografía limpia). Es más legible para el jugador de estrategia, envejece mejor y cuesta una fracción del presupuesto artístico.
