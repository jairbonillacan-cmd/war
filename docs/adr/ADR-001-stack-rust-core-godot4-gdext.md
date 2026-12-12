# ADR-001: Kuro Engine — Núcleo de Simulación en Rust Puro (`kuro-core`) + Cliente Godot 4 (`gdext`) con Puente FFI Delgado (`KuroBridge`)

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Proyecto / Estudio / Motor:** Total Horizon · Devand · Kuro Engine
- **Relacionado con:** [PRD.md](../PRD.md) (`NFR-01`, `NFR-02`, `NFR-07`)

---

## Contexto

El proyecto será desarrollado por **1 solo desarrollador trabajando junto con agentes de IA**, y exige simultáneamente:
1. **Máxima velocidad y optimización** de simulación (evitar el *late-game lag* de HOI4 y EU5 incluso al escalar a mapa mundial y siglos post-2100).
2. **Mapa híbrido 3D/2D** con relieve real, agua, sombras y transición fluida a mapa político 2D (estilo *Europa Universalis V*).
3. **UI densa pero limpia y ágil** (paneles de política, construcción, armamento, tecnología, eventos y diplomacia).
4. **Alta productividad trabajando con IA**, minimizando cambios de API externos y tiempo perdido en boilerplate gráfico.

---

## Opciones Consideradas

### Opción 1: Kuro Engine — Rust Puro (`kuro-core`) + Godot 4.6/4.7 vía `gdext` (ELEGIDA)
- **Pros:** Velocidad nativa en simulación (Rust SoA + `rayon`), compilador estricto ideal para corregir código generado por IA, motor 3D/2D maduro (Vulkan/D3D12) y UI `Control` con editor visual + escenas `.tscn`/`.gd`/`.gdshader` en texto plano legibles por IA.
- **Contras:** Existen dos lenguajes en el repo (Rust + GDScript de presentación) y hay que cuidar la frontera FFI `gdext`.

### Opción 2: 100% Rust con Bevy 0.20 (`wgpu` + `bevy_ui`)
- **Pros:** Un solo lenguaje, cero FFI, excelente acceso a `wgpu`.
- **Contras:** Alto ritmo de cambios de API entre versiones (las IAs confunden versiones antiguas y nuevas), sin editor visual para ajustar terreno 3D/iluminación/UI y 3x–4x más esfuerzo manual construyendo tablas y tooltips complejos de estrategia.

### Opción 3: Motor Custom desde cero (`wgpu` en Rust o Vulkan en C++23 + `RmlUi`)
- **Pros:** Control total del hardware y binario mínimo.
- **Contras:** 4–6 meses invertidos en cámara 3D, sombras, agua, texto internacional y layout UI antes de tener un MVP jugable de México. Inviable para 1 persona cuyo objetivo es lanzar el juego.

### Opción 4: Godot puro en GDScript / Unity OOP en C#
- **Pros:** Prototipado inicial rápido.
- **Contras:** GDScript es 30x–100x más lento para simulación masiva; C# clásico OOP sufre pausas de *Garbage Collector* y mala localidad de caché al escalar al mapa mundial.

---

## Decisión

Adoptamos para **Kuro Engine** (desarrollado por **Devand** para **Total Horizon**) una **arquitectura estrictamente desacoplada en dos capas**:
1. **Núcleo de Simulación (`crates/kuro-*`) en 100% Rust puro**, sin ninguna dependencia de Godot (`godot-rust` solo existe en el crate delgado `crates/kuro-godot`). Toda la lógica de juego, reglas, economía, guerra, eventos, IA y guardado vive en Rust y es ejecutable y testeable en modo *headless* vía `cargo test`.
2. **Capa de Presentación (`client-godot/`) en Godot 4.6/4.7 (Forward+)** dedicada exclusivamente a renderizado 3D/2D del mapa, audio, entrada del usuario y UI (`Control`). **Prohibido escribir reglas de juego en GDScript.**
3. **Patrón de Puente FFI Delgado (`KuroBridge`, sincronizado con [ADR-009](ADR-009-concurrencia-hilo-simulacion-y-kurobridge.md) y *OpenVicProject*):** Una única clase `#[derive(GodotClass)]` expone un contrato minimalista, lock-free y sin duplicar objetos individuales:
   - `enqueue_command(cmd_json_or_bytes)` — envía acciones (`Pause`, `SetSpeed`, `MoveCorps`, `Build`, `SetUiFocus`, comandos `F1`) al canal SPSC de `SimWorkerThread`.
   - `poll_snapshot_version() -> i64` — lectura atómica lock-free (`ArcSwap`) para saber si hay un nuevo `FrameSnapshot` disponible en este frame.
   - `get_map_lut_bytes() -> PackedByteArray` — devuelve la `Color LUT` de 3 filas solo cuando `lut_version` cambia (~1 KB en MVP México; ~192 KB en Mundo).
   - `get_corps_render_bytes() -> PackedFloat32Array` — posiciones interpolables y estados de Cuerpos en bloque.
   - `get_top_bar_dict() / get_active_panel_dict() -> Dictionary` — datos pre-calculados **solo** de la barra superior y la pestaña activa informada por `SetUiFocus`.
   - `pick_location_at_uv(u: f32, v: f32) -> i32` — *picking* instantáneo en `O(1)` leyendo directamente `Arc<MapStaticData>` inmutable en Rust sin bloquear `SimWorkerThread` ni copiar texturas de IDs a GDScript (mejora directa sobre *OpenVicProject*).

---

## Consecuencias

- **Positivas:**
  - Velocidad de motor nativo con productividad de UI de motor comercial.
  - Los agentes de IA trabajan con feedback instantáneo (`cargo test` en Rust + archivos `.tscn`/`.gdshader` en texto plano en Godot).
  - Si en el futuro se quisiera migrar el cliente a otro renderizador, el 85% del proyecto (`crates/kuro-*` + `data/`) permanece intacto.
- **Negativas / Costos:**
  - Requiere disciplina arquitectónica para no duplicar estado entre Rust y Godot (Godot solo mantiene copias efímeras de presentación).
  - Compilar el crate `kuro-godot` genera una `.dll`/`.so`/`.dylib` que Godot recarga (se automatiza con un script simple `tools/dev-build.ps1`).
