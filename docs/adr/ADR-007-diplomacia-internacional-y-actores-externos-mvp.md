# ADR-007: Política Internacional en MVP México mediante *Off-Map Geopolitical Actors* Promovibles a Mapa Mundial

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Relacionado con:** [PRD.md](../PRD.md) (`FR-07`, Sección 2)

---

## Contexto

El usuario quiere dos cosas que parecen opuestas en un MVP:
1. **"Sólo vamos a centrarnos en México para tener un buen MVP."**
2. **"Para los que le gusta hacer políticas, construir, mejorar el país, desarrollar tecnologías, hacer política internacional y hacer guerras sobre todo."**

Si el mapa del MVP solo muestra a México y no existe ninguna interacción con el exterior, la **política internacional** quedaría reducida únicamente a conflictos internos. Por otro lado, dibujar y poblar el resto del planeta en el MVP destruiría el alcance realista para 1 persona.

---

## Opciones Consideradas

### Opción 1: Entidad Unificada `DiplomaticActor` con 5 Actores Externos (*Off-Map*) en MVP Promovibles a Mapa en v1.0 (ELEGIDA)
- **Pros:** Permite **política internacional auténtica desde el MVP** (comprar/vender armas y licencias tecnológicas con EE.UU., Europa o Asia; recibir inversión/préstamos; sufrir sanciones o bloqueos marítimos; formar alianzas) sin renderizar 195 países en v0.1, y usa exactamente el mismo contrato de datos que las naciones del mapa mundial en v1.0.
- **Contras:** Las intervenciones militares directas de un Actor Externo en el MVP se representan como fuerzas expedicionarias/bloqueos entrando por nodos fronterizos o portuarios designados, no marchando desde Washington o Pekín.

### Opción 2: Sin política internacional real en el MVP (solo facciones mexicanas)
- **Pros:** Menos interfaz diplomática inicial.
- **Contras:** Deja incompleta una de las fantasías clave pedidas por el usuario (*"hacer política internacional"*) y retrasa diseñar el contrato diplomático global.

### Opción 3: Añadir EE.UU. y Centroamérica completos en el mapa del MVP
- **Pros:** Fronteras visibles en 3D.
- **Contras:** Duplica o triplica el trabajo de compilación GIS, datos históricos, eventos y balance (especialmente equilibrar el peso masivo de EE.UU. en el mapa) antes de validar el núcleo del juego.

---

## Decisión

1. **Modelo Unificado de Actor Geopolítico (`NationTable`):**
   - Toda nación o bloque en `kuro-core` tiene un atributo `presence: TerritoryPresence`:
     - `OnMap { states: Range }` — Facciones/estados sobre el mapa de México en MVP (y todas las naciones del mundo en v1.0).
     - `OffMap { border_entry_ports: SmallVec<[LocationId; 4]>, external_profile: ExternalPowerStats }` — Actores Internacionales en el MVP (**EE.UU., Europa, Bloque Asiático/Euroasiático, Latinoamérica, ONU/Mercados Globales**).
2. **Acciones Internacionales Soportadas desde el MVP:**
   - **Mercado Internacional de Armas:** Comprar lotes de armamento extranjero, adquirir **Licencias de Diseño/Transferencia Tecnológica** (desbloquea o acelera I+D militar) o vender excedentes nacionales para recaudar divisas.
   - **Comercio y Finanzas:** Tratados comerciales, créditos de desarrollo, inversión industrial en estados mexicanos, o **Sanciones / Embargos** si tu nivel de tensión/amenaza supera umbrales.
   - **Seguridad y Alianzas:** Pactos de defensa, envío de voluntarios/asesores militares, crisis fronterizas o bloqueos navales en puertos mexicanos vinculados a `border_entry_ports`.
3. **Ruta de Migración sin Reescritura hacia v1.0:**
   - Cuando se cargue el paquete de datos del mapa mundial (`data/maps/world/`), esos mismos `NationId` cambian en los archivos de escenario de `OffMap` a `OnMap` conservando toda la UI diplomática, reglas de comercio de armas, tratados, sanciones y eventos internacionales intactos.

---

## Consecuencias

- **Positivas:**
  - El escenario *"México Unido"* resulta inmediatamente apasionante incluso antes de que exista el mapa mundial: puedes desarrollar tu industria militar comprando licencias a Europa/EE.UU./Asia, equilibrar relaciones internacionales y enfrentar presiones o crisis reales.
  - El diseño diplomático nace probado y escalable al mundo entero desde v0.1.
- **Negativas / Costos:**
  - La UI de Diplomacia necesita mostrar dos secciones limpias en una misma pestaña: *"En el Mapa"* y *"Potencias Internacionales"* (muy fácil y claro para el jugador).

---

## Implementación Progresiva (Lean MVP `v0.1` → `v0.2` → `v1.0`)

- **En MVP `v0.1` (Base):** Se implementa el atributo `TerritoryPresence::OffMap` con **1 solo Actor Externo unificado ("Mercado Internacional")** para comprar/vender armas y material industrial con Dinero, más diplomacia esencial en mapa (*Relaciones, Alianza, Guerra, Tratado de Paz simple anexando Estados ocupados*).
- **En `v0.2`:** Sobre ese mismo modelo de datos se registran los **5 Actores Internacionales** (*EE.UU., Europa, Bloque Asiático/Euroasiático, LatAm, ONU/Mercados*) añadiendo licencias tecnológicas, préstamos, sanciones y Conferencia de Paz completa (satélites/reparaciones).
- **En `v1.0`:** Los actores `OffMap` pasan a `OnMap` al cargar el mapa mundial.
