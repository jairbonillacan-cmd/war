# ADR-011: Arquitectura de UI Reactiva en Godot 4 (`UiStore`, Flujo Unidireccional, Tooltips y Localización Fluent)

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Proyecto / Estudio / Motor:** Total Horizon · Devand · Kuro Engine
- **Relacionado con:** [ADR-001](ADR-001-stack-rust-core-godot4-gdext.md), [ADR-009](ADR-009-concurrencia-hilo-simulacion-y-kurobridge.md), [PRD.md](../PRD.md) (`FR-10`, `NFR-06`, `NFR-07`)

---

## Contexto

Un Grand Strategy Game es **~80% interfaz de usuario**. Sin una arquitectura limpia en `client-godot/`, conectar 6 pestañas principales, el inspector de Estados/Localizaciones, el diseñador de armas, modales de eventos y alertas directamente a `KuroBridge` termina rápidamente en código GDScript acoplado, difícil de mantener para 1 dev + IA y lento al actualizar widgets ocultos en cada frame.

---

## Opciones Consideradas

### Opción 1: Flujo de Datos Unidireccional (`UiStore` Autoload + Paneles Independientes + Refresh Solo si Visible + Fluent `.ftl`) (ELEGIDA)
- **Pros:** Cada panel es una escena `.tscn` pequeña e independiente (~100–250 líneas de GDScript) fácil de generar/editar con IA y ajustar visualmente en Godot; cero trabajo de UI en pestañas cerradas; localización limpia desde el día 1.
- **Contras:** Requiere mantener sincronizados los DTOs/estructuras entre `kuro-godot` y `UiStore.gd`.

### Opción 2: Cada panel llama libremente a métodos ad-hoc de `KuroBridge`
- **Pros:** Rápido los primeros 3 días.
- **Contras:** A partir de la pestaña #3 genera duplicación, actualizaciones desincronizadas y acoplamiento brutal al refactorizar.

### Opción 3: Incrustar un navegador WebView (HTML/CSS) sobre Godot
- **Pros:** Ecosistema web familiar.
- **Contras:** Sobrecarga de RAM (+200 MB), fricción al capturar clics entre el mapa 3D y el DOM, y desperdicia la mayor fortaleza de Godot 4 (`Control` nativo con editor visual).

---

## Decisión

1. **Flujo Unidireccional Estricto (UDF):**
   ```text
   Usuario hace clic en Panel
     -> Panel emite comando a UiStore.dispatch(cmd)
     -> UiStore envía KuroCommand a KuroBridge (Rust)
     -> SimThread aplica comando y publica nuevo FrameSnapshot
     -> UiStore recibe snapshot en _process() (si snapshot_version cambió)
     -> UiStore emite señales granulares (top_bar_changed, active_tab_changed, events_changed)
     -> SOLO los paneles visibles actualmente redibujan sus controles
   ```
2. **Jerarquía de Escenas UI (`client-godot/scenes/ui/`):**
   - `hud_root.tscn`: Contenedor principal (Barra Superior de 6 métricas, Barra de Alertas, Botonera de 6 Pestañas, Selector de 6 Modos de Mapa, Contenedor de Panel Izquierdo único).
   - **Regla de Ventana Única Principal:** Solo 1 de las 6 pestañas principales (`Política`, `Construcción`, `Armamento`, `Tecnología`, `Diplomacia`, `Ejército`) está abierta a la vez en el lateral izquierdo, manteniendo siempre visible >= 65% del mapa 3D/2D.
   - Paneles flotantes acotados: *Inspector de Estado/Localización* (abajo-izquierda), *Tarjeta de Combate* (contextual), *Modal de Evento de México* (centrado, pausa automática opcional).
3. **Sistema de Tooltips Ricos con Bloqueo (Estilo EU5 / CK3):**
   - Un único controlador global `TooltipManager.tscn` con retardo breve (`0.25 s`) y bloqueo al mantener `0.6 s` o clic medio, mostrando desgloses claros en color verde/rojo (ej. `Defensa: +30% Atrincheramiento, +15% Montaña, -20% Suministro`).
4. **Tema Centralizado, Consola `F1` y Protección de Rendimiento UI (Lección *Victoria 3 DD #76*):**
   - Paleta cartográfica militar limpia de alto contraste (`client-godot/themes/kuro_tactical.tres`) con números de ancho fijo (`tabular-nums`) para evitar saltos horizontales y *reflows* costosos del motor de layout al correr el reloj.
   - **Cero trabajo en paneles ocultos y texto de mapa cacheado:** Los controles solo actualizan texto si su valor cambió respecto al último snapshot; las etiquetas del mapa solo se recrean cuando sube `labels_version`.
   - **Consola Debug `F1` (`debug_console.tscn`):** Overlay ligero integrado desde `v0.1` (`observe`, `reload_data`, `fire_event`, `give_resources`, `toggle_debug_ids`, `dump_checksum`) para iteración rápida estilo Paradox Jomini.
   - Escalado automático 1080p / 1440p / 4K mediante `content_scale_mode = canvas_items`.
5. **Localización desde el Día 1 (`data/localization/es/*.ftl`):**
   - Ningún texto visible de eventos, edificios, tecnologías o leyes se hardcodea en Rust ni en escenas `.tscn`. Todo usa claves (`evt_sismo_cdmx_title`) resueltas desde archivos **Fluent (`.ftl`)**, con español como idioma primario de **Devand** y listo para inglés (`en/`) u otros idiomas por comunidad/mods.

---

## Consecuencias

- **Positivas:**
  - Los agentes de IA pueden trabajar en una sola pantalla (ej. `weapons_panel.tscn` + `weapons_panel.gd`) sin romper ninguna otra parte de la interfaz.
  - Mantiene el costo de UI por debajo de **0.5 ms/frame** incluso con el juego a Velocidad 5.
- **Negativas / Costos:**
  - Requiere definir los archivos de esquema de vistas UI (`UiViewPayload`) antes de construir cada panel (lo cual además actúa como documentación exacta entre backend y frontend).

---

## Implementación Progresiva (Lean MVP `v0.1` → `v0.2` → `v0.3`)

- **En MVP `v0.1` (Base):** Flujo unidireccional `UiStore` completo + solo **4 pestañas principales** (`País y Leyes`, `Armamento y Tech`, `Diplomacia y Mercado`, `Ejército`), barra superior, inspector de Estado, modal de evento, tooltips estándar claros y diccionario de textos en español `data/localization/es.ron`.
- **En `v0.2`:** Expansión a 6 pestañas separadas y migración de textos a **Fluent (`.ftl`)** con soporte inglés/mods.
- **En `v0.3`:** Tooltips bloqueables anidados estilo EU5/CK3, tutorial interactivo y pulido visual/sonoro completo.
