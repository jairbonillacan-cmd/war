# ADR-006: Motor de Eventos Data-Driven (`.ron` + Bytecode + Luau) y Extensibilidad Temporal `1900 → ∞`

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Relacionado con:** [PRD.md](../PRD.md) (`FR-06`, `FR-08`, `NFR-05`, `NFR-06`)

---

## Contexto

El proyecto tiene dos requisitos de contenido inseparables:
1. **"Tiene que haber todo tipo de eventos de México"** (8 categorías: políticos, militares, económicos, megaproyectos, desastres naturales/clima, sociales/culturales, diplomáticos y futuros 2026–2100+).
2. **"De los 1900 a los 2100 y se pueda extender más si el usuario quiere"** sin que el juego se quede sin contenido, sin que haya fechas hardcodeadas y sin repetir el lag por scripts interpretados de HOI4.

---

## Opciones Consideradas

### Opción 1: Eventos y Eras en `.ron` + Triggers Compilados a Bytecode en Arranque + Capa Opcional Luau (`mlua`) (ELEGIDA)
- **Pros:** Crear o editar un evento de México toma 20 líneas de `.ron` legibles por humanos e IA; al iniciar el juego se compilan las condiciones a un bytecode compacto sobre índices enteros (`u32`) que evalúa cientos de eventos en microsegundos sin *string hashing*; y Luau opcional permite lógica compleja a modders de conversión total.
- **Contras:** Requiere implementar un compilador pequeño de expresiones/triggers (~400 líneas en `kuro-script`).

### Opción 2: Hardcodear eventos y eras en código Rust
- **Pros:** Velocidad nativa directa.
- **Contras:** Cada evento nuevo requiere recompilar; imposible que el usuario o la comunidad extiendan el juego más allá de 2100 con nuevos packs de eras/eventos.

### Opción 3: Interpretar texto/Lua crudo cada día para cada nación
- **Pros:** Fácil de prototipar al inicio.
- **Contras:** Principal fuente de *late-game lag* en mods pesados como *Millennium Dawn*.

---

## Decisión

1. **Cero Fechas Límite ni Reglas Hardcodeadas en Rust:**
   - El calendario interno es `SimDate { day_index: i64 }` (soporta siglos ilimitados).
   - Ninguna mecánica pregunta `if year >= 1945`. Todas las capacidades (aviación, blindados, drones, misiles, energía nuclear/fusión, dominios futuros) se activan por **`CapabilityFlags`** desbloqueadas desde `data/tech/*.ron` y `data/eras/*.ron`.
2. **Esquema Declarativo Unificado de Eventos (`data/events/mexico/*.ron`):**
   - Cada evento declara: `id`, `category` (una de las 8 categorías del PRD), `era_min / era_max` (opcional), `cooldown_days`, `weight` (probabilidad base ponderada), `trigger` (árbol booleano declarativo sobre estado de nación/estado/era), `options` (2 a 4 elecciones con efectos explícitos y `next_event_chain` opcional).
   - **Ejemplo de contrato real `.ron` (Evento de México):**
     ```ron
     EventDef(
         id: "mx_corredor_istmo_propuesta",
         category: InfrastructureMegaproject,
         era_min: Some("era_01_1900"),
         era_max: None, // Válido hasta 2100+
         cooldown_days: 3650,
         weight: 40,
         trigger: AllOf([
             ControlsState("veracruz"),
             ControlsState("oaxaca"),
             TreasuryAtLeast(500),
             Not(HasFlag("istmo_corredor_activo")),
         ]),
         options: [
             EventOption(
                 label_key: "evt_istmo_opt_construir",
                 effects: [
                     AddTreasury(-450),
                     SetFlag("istmo_corredor_activo"),
                     AddStateInfra("veracruz", 2),
                     AddStateInfra("oaxaca", 2),
                     AddBlocApproval(Industry, 12),
                     ScheduleEvent(id: "mx_corredor_istmo_inauguracion", delay_days: 360),
                 ],
             ),
             EventOption(
                 label_key: "evt_istmo_opt_posponer",
                 effects: [
                     AddPoliticalPower(25),
                     AddBlocApproval(Regions, -6),
                 ],
             ),
         ],
     )
     ```
   - Al cargar, `kuro-data` resuelve todos los nombres (`"veracruz"`, `"oaxaca"`, `"Industry"`) a índices numéricos densos (`u16`/`u32`) y compila cada `trigger` a una secuencia corta de opcodes (`Op::ControlsState(u16)`, `Op::TreasuryAtLeast(i64)`, `Op::AtWar`, `Op::ExternalRelBelow(u8, i16)`).
3. **Evaluación Escalonada sin Lag:**
   - Los eventos se evalúan **mensualmente** (y de forma reactiva solo ante hooks discretos como `OnWarDeclared`, `OnCapitalCaptured`, `OnTechCompleted`), nunca en bucles diarios sobre texto.
   - Incluye un **Controlador de Ritmo (*Event Pacing Director*)** por nación para evitar tanto silencios largos como spam de 5 pop-ups el mismo día.
4. **Extensibilidad Infinita Post-2100:**
   - Carpeta `mods/` con misma estructura que `data/` y manifiesto `mod.ron`.
   - Tecnologías finales con `repeatable: true` (crecimiento de costo exponencial suave y bono logarítmico) + eventos dinámicos con `era_max: None` garantizan campañas activas indefinidamente.

---

## Consecuencias

- **Positivas:**
  - Añadir 100 eventos nuevos de México (o un paquete comunitario de "México y el Mundo 2100–2300") es tan simple como soltar archivos `.ron` en una carpeta, con validación inmediata de errores al arrancar.
  - Evaluar 500 eventos mensuales toma **< 0.05 ms**.
- **Negativas / Costos:**
  - Los textos de eventos se almacenan separados en archivos de localización Fluent (`data/localization/es/events_mx.ftl`) referenciados por clave, evitando duplicar cadenas en la simulación y facilitando traducción a inglés u otros idiomas.

---

## Implementación Progresiva (Lean MVP `v0.1` → `v0.2` → `v1.0+`)

- **En MVP `v0.1` (Base):** Se construye el compilador de triggers `.ron → Bytecode`, cooldowns, cadenas `ScheduleEvent` y **15–20 eventos representativos de México** (usando textos localizados en diccionario simple `es.ron`), más **1 tecnología repetible** probando el calendario `i64` sin límite.
- **En `v0.2`:** Se amplía el catálogo a **80–120 eventos de México** (puro contenido `.ron`), se migran los textos a Fluent `.ftl` y se habilita la capa opcional **Luau (`mlua`)** para mods complejos.
- **En `v1.0+`:** Director de Crisis Emergentes y paquetes comunitarios de eras post-2100 en `mods/`.
