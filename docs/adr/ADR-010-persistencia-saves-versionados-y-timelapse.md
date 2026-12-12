# ADR-010: Persistencia, Formato Binario Versionado (`kuro-save`), Migración de Esquemas y Timelapse

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Proyecto / Estudio / Motor:** Total Horizon · Devand · Kuro Engine
- **Relacionado con:** [ADR-002](ADR-002-motor-dod-soa-y-determinismo-fx64.md), [PRD.md](../PRD.md) (`NFR-03`, `NFR-04`)

---

## Contexto

Los juegos de Gran Estrategia sufren dos problemas notorios con los guardados (*savegames*):
1. Archivos de texto gigante (30–80 MB) que congelan el juego 2–5 segundos en cada autosave mensual.
2. Partidas corruptas al ocurrir un fallo eléctrico durante escritura, o incompatibilidad silenciosa cuando el juego se actualiza o se activa/desactiva un mod.

Además, **Total Horizon** cubre de 1900 a 2100+, donde los jugadores adoran revisar la evolución histórica de su campaña mediante un **Timelapse**.

---

## Opciones Consideradas

### Opción 1: Contenedor Binario Versionado (Header Legible + `postcard` + `zstd` + Escritura Atómica) en `kuro-save` (ELEGIDA)
- **Pros:** Guardado/carga en **< 40 ms**, archivos de ~1–5 MB, la pantalla "Cargar Partida" lee la metadata en microsegundos sin descomprimir el estado completo, detección exacta de mods/versión y cero partidas corruptas.
- **Contras:** No es editable con Bloc de Notas (se provee un subcomando `kuro-headless inspect-save --json` para depuración).

### Opción 2: Texto plano JSON / RON sin compresión
- **Pros:** Editable a mano.
- **Contras:** 15x–30x más lento de guardar/cargar y archivos enormes cuando el juego escale al mapa mundial.

### Opción 3: Base de datos SQLite por partida
- **Pros:** Consultas flexibles.
- **Contras:** Desajuste total con tablas SoA contiguas en memoria; serializar/deserializar 150,000 cohortes hacia filas SQL es muchísimo más lento que volcar `Vec<T>` con `postcard` + `zstd`.

---

## Decisión

1. **Estructura del Archivo `.kurosave`:**
   - **Bloque 1 — Cabecera Fija (`16 bytes`):** Magic `b"KURO"`, `format_version: u32`, `header_json_len: u32`, `flags: u32`.
   - **Bloque 2 — Metadata de Vista Previa (JSON compacto sin comprimir):**
     - `game_version`, `scenario_id`, `player_nation_name`, `sim_date`, `map_id`, `active_mods: Vec<(ModId, Version)>`, `state_checksum_blake3`, `played_seconds`.
     - Permite listar 50 partidas en el menú "Cargar" en < 5 ms y advertir al jugador si le falta un mod antes de cargar.
   - **Bloque 3 — Payload Comprimido (`postcard` + `zstd` nivel 3):**
     - `WorldState` completo (tablas SoA + PRNG state + colas activas + eventos/cooldowns).
     - `TimelapseLog` compacto: lista append-only de deltas discretos `(day_index: i32, kind: u8, loc_or_nation: u32, value: u32)` (cambios de propietario de localización, declaraciones de guerra, tratados de paz y PIB anual).
2. **Guardado sin Pausa y Atómico:**
   - Al recibir `KuroCommand::SaveGame(path)`, `SimWorkerThread` serializa en memoria (en MVP México < 2 ms), entrega el buffer a un hilo I/O dedicado que comprime con `zstd`, escribe a `archivo.kurosave.tmp`, ejecuta `sync_all()` y realiza un `rename` atómico sobre `archivo.kurosave`.
3. **Autosave Rotativo:**
   - 3 ranuras rotativas configurables (`autosave_1`, `autosave_2`, `autosave_3`) con cadencia seleccionable (*Mensual / Semestral / Anual / Desactivado*).
4. **Migración de Esquemas:**
   - Cada cambio rompedor en `WorldState` incrementa `format_version`. `kuro-save` mantiene migradores secuenciales (`v1 -> v2 -> v3`) para actualizaciones menores durante desarrollo y rechaza con mensaje claro versiones antiguas incompatibles.
5. **Garantía de Determinismo en Carga:**
   - Test automatizado obligatorio: `correr(100 días) == correr(50 días) -> save -> load -> correr(50 días)` verificando igualdad bit a bit de `state_checksum_blake3`.

---

## Consecuencias

- **Positivas:**
  - Autosaves completamente invisibles para el jugador (< 40 ms en segundo plano).
  - *Timelapse* gratuito de campañas de 200+ años con menos de 200 KB adicionales por partida.
- **Negativas / Costos:**
  - Todo estado relevante de la simulación (incluyendo semillas PRNG y cooldowns de eventos) debe estar centralizado dentro de `WorldState` y derivar `Serialize + Deserialize` — disciplina que a la vez refuerza el determinismo global.

---

## Implementación Progresiva (Lean MVP `v0.1` → `v0.3`)

- **En MVP `v0.1` (Base):** Contenedor `.kurosave` completo con cabecera `KURO`, preview JSON, payload `postcard + zstd` atómico (`tmp → rename`) en < 40 ms, 1 slot rápido + 1 autosave anual y test de determinismo en carga.
- **En `v0.3`:** Se añaden los 3 autosaves rotativos, migradores automáticos de esquema (`v1 → v2`) y la grabación + reproductor visual del **Timelapse**.
