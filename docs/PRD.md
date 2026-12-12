# PRD — Product Requirements Document (v3.0 — Lean MVP Base)
## Total Horizon — Base Sólida Jugable (México) → Expansión Progresiva 1900–2100+

| Campo | Valor |
| :--- | :--- |
| **Nombre del Juego** | **Total Horizon** |
| **Desarrolladora** | **Devand** |
| **Motor** | **Kuro Engine** (`crates/kuro-*` en Rust DOD/SoA + Cliente Godot 4.6/4.7 3D/2D vía `KuroBridge`) |
| **Repositorio** | [`war`](https://github.com/jairbonillacan-cmd/war) (GitHub público) |
| **Versión del PRD** | `3.0` (**Lean MVP**: recortado a lo esencial, ultra realista y 100% extensible) |
| **Equipo objetivo** | 1 Desarrollador (**Devand**) + Asistentes de IA |
| **Horizonte del MVP v0.1** | **~10–12 semanas** (5 Fases · 22 Tareas atómicas pulibles una por una) |
| **Visión Final del Juego** | **1900 – 2100+** extensible indefinidamente, escalable de México al Mapa Mundial sin reescribir **Kuro Engine** |

---

## 1. Filosofía del Lean MVP: "Pequeño, Rápido, Pulido y Listo para Crecer"

El error #1 en Grand Strategy indie es querer construir en la versión `0.1` aviación, marina, 5 potencias extranjeras, 100 eventos, 10 edificios, modelos 3D animados y 200 provincias al mismo tiempo.

Nuestra regla para **Total Horizon v0.1 (MVP Base)** es implacable:
1. **Construimos la arquitectura definitiva de Kuro Engine desde el día 1** (Rust SoA, `Fx64`, `KuroBridge` lock-free, mapa 3D/2D en Godot 4, 100% data-driven `.ron`, calendario `i64` sin fin).
2. **Pero llenamos esa arquitectura solo con el mínimo núcleo divertido, simple y pulido:**
   - Mapa de México limpio (**~80 localizaciones tácticas en los 32 Estados**).
   - **Guerra terrestre realmente buena** (Cuerpos, terreno, frentes, suministro, embolsamientos, captura automática EU5 por Capital Estatal).
   - **Desarrollo armamentístico base** (3 familias terrestres + diseñador simple de 3 ejes + fábricas militares).
   - **País simple y satisfactorio** (3 recursos, 4 edificios, 3 leyes, 3 ramas tech + 1 nodo repetible 2100+).
   - **Diplomacia esencial + Mercado Internacional simple** (alianza, guerra, paz por Estados y compra externa de armas/materiales).
   - **Motor de Eventos de México funcionando** con **15–20 eventos variados** listos para multiplicarse después solo editando `.ron`.
   - **1 único escenario súper pulido** (*México Fragmentado: 8 Bloques Regionales*) con **IA funcional**.
3. **Todo lo pesado sale del MVP v0.1 y entra como módulos limpios en `v0.2`, `v0.3` y `v1.0`** sobre exactamente la misma base, sin tirar código a la basura.

---

## 2. Frontera Estricta: Qué SÍ Entra en MVP v0.1 vs. Qué Se Pospone

| Área | **SÍ ENTRA en MVP v0.1 (Base Sólida — 10–12 sem)** | **NO ENTRA en v0.1 (Expansiones Modulares)** |
| :--- | :--- | :--- |
| **Mapa** | México: **32 Estados** divididos en **~80 localizaciones tácticas** (1–4 por estado) + ~4 crestas impasables de Sierra Madre + **3 modos de mapa** (*Político, Terreno, Suministro*). | **v0.2:** Subdivisión fina (~195 locs), 30 zonas marítimas, Mar de Cortés, 6 modos de mapa.<br>**v1.0:** Mapa mundial (~12k–15k locs con CShapes 2.1). |
| **Gráficos 3D/2D** | Escena **3D real en Godot 4** con relieve 3D sutil (heightmap) que se aplana a 2D al alejar + bordes SDF nítidos + fichas tácticas 2D limpias sobre el mapa. | **v0.3:** Modelos 3D animados (`MultiMeshInstance3D`), shader de agua 3D avanzada, edificios 3D creciendo en mapa, clima visual. |
| **Guerra** | **Solo Tierra (pulida al 100%):** Cuerpos (3–5 brigadas), movimiento, combate con terreno/atrincheramiento, logística desde Capital/Hubs, embolsamientos, captura automática por Capital Estatal (EU5) y línea de frente visual simple. | **v0.3:** Dominio Aéreo (8 macrorregiones), Dominio Naval costero, bloqueos y desembarcos anfibios.<br>**v1.0+:** Escalera Nuclear, Ciber, Órbita. |
| **Armamento y Producción** | **3 familias terrestres** (*Infantería, Artillería, Blindados*), **Diseñador Simple de 3 ejes** (*Ataque, Defensa, Costo Industrial*) con nombre propio, líneas de producción y stockpile consolidado. | **v0.2:** Módulos especiales (*Visión Nocturna, Blindaje Reactivo, IA*), 4 doctrinas militares.<br>**v0.3:** 3 familias extra (*Aviación/Drones, AA/EW, Naval*). |
| **País y Economía** | **3 recursos** (*Dinero, Material Industrial, Manpower*), **4 edificios** (*Fábrica Civil, Fábrica Militar, Infraestructura/Ferrocarril, Fortificación*), población simple por Estado, **3 leyes** (*Impuestos, Reclutamiento, Economía*) y Control Territorial básico. | **v0.2:** 6 recursos separados (Petróleo, Acero, Alimentos, Chips), 10 edificios, 4 estratos POP, 5 Bloques de Poder, 4 Ministros, presupuesto 4 barras y bancarrota. |
| **Tecnología** | **3 ramas limpias** (*Infantería, Artillería/Blindados, Industria/Logística*) cubriendo 3 niveles generacionales + **1 tecnología repetible** (prueba de `2100+`). | **v0.2:** 6 ramas completas 1900–2100.<br>**v1.0+:** `EraPacks` 2100–2300+. |
| **Política Internacional** | Diplomacia en mapa (*Relación, Alianza, Guerra, Paz simple anexando Estados ocupados*) + **1 Mercado Internacional Simple** (comprar armas o material con dinero). | **v0.2:** 5 Potencias Externas (*EE.UU., Europa, Asia, LatAm, ONU*), licencias tech, sanciones, préstamos, Conferencia de Paz completa (satélites/reparaciones). |
| **Eventos de México** | Motor `.ron` + triggers compilados a bytecode + modal UI con **15–20 eventos de México** (políticos, militares, económicos, desastres como sismo/huracán, infraestructura). | **v0.2:** 80–120 eventos con cadenas largas, localización Fluent `.ftl` completa y Layer 3 Luau para mods complejos. |
| **Escenarios e IA** | **1 Escenario Pulido:** *México Fragmentado (8 Bloques Regionales)* + **IA de 2 niveles** (construye, fabrica armas, investiga, cubre frontera y ataca). | **v0.2:** Escenarios *México Unido*, *Revolución 1910* y *32 Estados Libres* + IA de 3 niveles con mapas de influencia avanzados. |
| **UI, Saves y Extras** | **4 pestañas limpias** (`País`, `Armamento y Tech`, `Diplomacia`, `Ejército`), tooltips simples claros, **Save/Load `.kurosave`** básico (1 slot + autosave). | **v0.2:** 6 pestañas, tooltips bloqueables estilo CK3/EU5, tutorial interactivo, audio completo, reproductor *Timelapse* y Modding SDK. |

---

## 3. Bucle Jugable del MVP v0.1

```mermaid
flowchart LR
    DEV["1. Desarrollar País\n(32 Estados · 4 Edificios\n3 Leyes · 3 Recursos)"] --> ARM["2. Investigar y Armar\n(3 Ramas Tech · 3 Familias\nDiseñador Simple · Fábricas)"]
    ARM --> DIPLO["3. Diplomacia y Eventos\n(Alianzas · Mercado Externo\n15–20 Eventos de México)"]
    DIPLO --> WAR["4. Guerra Terrestre\n(Cuerpos · Terreno · Logística\nEmbolsamientos · Auto-Captura EU5)"]
    WAR --> PEACE["5. Paz y Expansión\n(Anexar Estados · Subir Control\nPreparar Siguiente Campaña)"]
    PEACE --> DEV
```

---

## 4. Diseño del Mapa del MVP v0.1 (México Limpio — Estilo EU5 Simplificado)

Conservamos la **jerarquía exacta de 4 niveles** de *Kuro Engine* (`Location → State → MacroRegion → Nation`), pero con una granularidad rápida de compilar y muy cómoda de jugar:

- **32 Estados de México** (donde construyes fábricas e infraestructura, cobras impuestos y reclutas *manpower*).
- **~80 Localizaciones Tácticas terrestres** (1 a 4 por Estado según su tamaño e importancia: ej. Chihuahua `4`, Sonora `4`, Veracruz `4`, Jalisco `3`, Oaxaca `3`, Chiapas `3`, Nuevo León `2`, CDMX `1`, Tlaxcala `1`, Colima `1`) + **~4 barreras impasables** de la Sierra Madre Occidental/Oriental/Sur que adoptan el color del dueño circundante igual que en EU5.
- **8 Macrorregiones** que forman las 8 facciones jugables del escenario *México Fragmentado*:
  1. *Noroeste* (BC, BCS, Sonora, Sinaloa) — ~11 locs
  2. *Norte* (Chihuahua, Coahuila, Durango, Zacatecas) — ~13 locs
  3. *Noreste* (Nuevo León, Tamaulipas) — ~5 locs
  4. *Occidente* (Jalisco, Nayarit, Colima, Michoacán) — ~9 locs
  5. *Bajío* (Guanajuato, Querétaro, Aguascalientes, SLP) — ~7 locs
  6. *Altiplano Central* (CDMX, Edomex, Puebla, Hidalgo, Morelos, Tlaxcala) — ~10 locs
  7. *Golfo y Sur* (Veracruz, Tabasco, Oaxaca, Guerrero, Chiapas) — ~15 locs
  8. *Península de Yucatán* (Campeche, Yucatán, Quintana Roo) — ~8 locs
- **Regla EU5 de Captura Automática:** Cada uno de los 32 Estados tiene 1 **Capital Estatal**. Si conquistas la Capital Estatal y no hay ninguna Fortificación enemiga activa en ese Estado, el resto de sus localizaciones vacías caen automáticamente en **10 días**.

---

## 5. Requisitos Funcionales del MVP v0.1 (`FR-01` a `FR-08`)

### `FR-01` — Mapa 3D/2D Base de México (Godot 4 + Rust LUT)
- Escena `Node3D` en Godot 4 con relieve 3D sutil (`heightmap` real de México) que se aplana suavemente a mapa cartográfico 2D al alejar la cámara (`zoom_progress: 0 → 1`).
- Coloreado por GPU usando `map_ids.r16ui` + `LUT` dinámica desde Rust + bordes SDF limpios.
- **3 Modos de Mapa (Teclas `1`, `2`, `3`):** `1. Político`, `2. Terreno`, `3. Suministro`.
- Cámara fluida (`WASD`, rueda hacia cursor, arrastre medio) y selección precisa de localización/Estado con clic izquierdo.

### `FR-02` — Guerra Terrestre Pulida y Logística Real
- **Cuerpos Operacionales (`CorpsId`):** 3 tipos de brigadas en MVP (*Infantería, Artillería, Blindada*), de 3 a 5 brigadas por Cuerpo.
- **Órdenes y Frentes:** Clic derecho para mover/atacar (Shift para encadenar) + opción de asignar Cuerpos a una frontera enemiga en postura *Defender* o *Atacar*. Línea visual de frontera en guerra sobre el mapa.
- **Fórmulas claras de Combate (mostradas en Tarjeta de Combate):**
  - Terreno: Llanura `0%`, Colina `-15%`, Bosque/Selva `-25%`, Urbano `-30%`, Montaña `-40%`.
  - Atrincheramiento: hasta `+25%` defensa (`+2.5%/día` quieto). Fortificación: `+15%/nivel` (niveles 1–3). Flanqueo: `+15%` por dirección extra.
  - Suministro desde Capital o nodo conectado (mejorado por Infraestructura): `< 50%` penaliza combate hasta `-50%`; sin conexión (`0%`) pierde organización diaria y **se rinde por embolsamiento** entregando 35% de su armamento.

### `FR-03` — Desarrollo Armamentístico y Producción Base
- **3 Familias Terrestres** definidas en `.ron`: `Infantry`, `Artillery`, `Armor`.
- **Diseñador Armamentístico Simple (3 Ejes):** Al desbloquear una generación tecnológica puedes crear un **Modelo Nacional con nombre propio** repartiendo puntos de diseño en:
  - `Ataque` (potencia ofensiva)
  - `Defensa / Blindaje` (supervivencia)
  - `Producción en Masa` (menor costo industrial)
- **Líneas de Producción:** Asignas tus Fábricas Militares a producir modelos; la eficiencia sube de `40% → 100%` en 90 días; el equipo fluye automáticamente a reforzar Cuerpos en campaña.

### `FR-04` — País, Construcción, Leyes y Tecnología Base
- **3 Recursos claros:** `Dinero`, `Material Industrial` (acero/energía unificado en v0.1) y `Manpower`.
- **4 Edificios:** `Fábrica Civil`, `Fábrica Militar`, `Infraestructura/Ferrocarril` (a nivel Estado) y `Fortificación` (a nivel Localización).
- **3 Leyes Nacionales (1 clic con Poder Político):** `Impuestos` (Bajo/Normal/Alto), `Reclutamiento` (Voluntario/Obligatorio/Total) y `Economía` (Civil/Mixta/Guerra).
- **Control Territorial básico (`0–100%`):** Estados recién anexados empiezan al `30%` y suben mensualmente hacia `100%` según Infraestructura y Estabilidad.
- **Árbol Tecnológico de 3 Ramas (`data/tech/*.ron`):** *Infantería*, *Artillería y Blindados*, *Industria y Logística* — con **3 generaciones** (Temprana → Moderna → Avanzada) + **1 nodo repetible infinito** (`repeatable: true`) para demostrar la arquitectura `1900 → 2100+`.

### `FR-05` — Diplomacia Base y Mercado Internacional Simple
- **En Mapa:** Relaciones (`-100` a `+100`), `Alianza Militar`, `Declarar Guerra`, `Warscore (0–100%)`, capitulación automática al perder `>= 75%` de Capitales Estatales y **Tratado de Paz Simple** (anexar Estados ocupados o Paz Blanca).
- **Mercado Internacional Simple (`OffMap` base):** Comprar lotes de armas o Material Industrial pagando con Dinero (o vender excedentes). Esta interfaz sienta el contrato que en `v0.2` se expande a los 5 Actores Internacionales completos.

### `FR-06` — Motor de Eventos de México (Base Data-Driven)
- Motor `.ron` + triggers compilados a bytecode en `kuro-script` con `cooldown_days` y soporte de cadenas (`ScheduleEvent`).
- **15–20 Eventos de México incluidos en v0.1** repartidos en las áreas clave (ej. *Sismo Mayor*, *Huracán en el Golfo*, *Prototipo de Fusil/Tanque Nacional*, *Auge Industrial en Monterrey/Bajío*, *Huelga Ferroviaria*, *Corredor del Istmo*, *Pacto de Gobernadores*, *Oferta de Armas Extranjeras*), cada uno con 2–3 decisiones claras y efectos visibles antes de elegir.

### `FR-07` — IA Funcional de 2 Niveles y Escenario Único Pulido
- **Escenario único de v0.1:** *México Fragmentado (8 Bloques Regionales)*.
- **IA en `kuro-ai` (sin trampas invisibles):**
  - *Nivel Estratégico (Mensual):* Construye fábricas según necesidad, asigna producción militar, investiga tecnologías, actualiza modelos de armas y decide declarar guerras o aceptar paz cuando pierde.
  - *Nivel Táctico (Diario en guerra):* Cubre fronteras con enemigos, ataca cuando tiene ventaja numérica/terreno y evita dejar su capital desprotegida.

### `FR-08` — UI Limpia de 4 Pestañas y Guardado Rápido
- **Barra Superior:** Dinero (`+balance`), Material Industrial, Manpower, Estabilidad, Poder Político, Fecha y Velocidad (`Espacio` + `1–5`).
- **4 Pestañas Únicas (solo 1 abierta a la vez):** `1. País y Leyes`, `2. Armamento y Tech`, `3. Diplomacia y Mercado`, `4. Ejército`.
- **Inspector inferior de Estado/Localización** + **Modal de Evento**.
- **Guardar / Cargar (`.kurosave`):** Guardado binario `postcard + zstd` en `< 40 ms` con escritura atómica + 1 autosave anual.

---

## 6. Requisitos No Funcionales del MVP v0.1 (`NFR`)

| ID | Requisito Cuantitativo |
| :--- | :--- |
| **NFR-01** | **Rendimiento:** `< 0.20 ms/día` en MVP México (`~80` locs) y `< 1.5 ms/día` en benchmark sintético mundial (`15,000` locs) en 8 núcleos. |
| **NFR-02** | **Fluidez:** `>= 60 FPS` (objetivo `120 FPS`) en Godot 4 con Velocidad 5 corriendo en `SimWorkerThread`. |
| **NFR-03** | **Determinismo:** Checksum `BLAKE3` idéntico (`RAYON_NUM_THREADS=1 == 2 == 4 == 8` estilo *Factorio FFF #415*, y `correr seguido == save + load + continuar`). |
| **NFR-04** | **Persistencia:** Guardar/cargar `.kurosave` atómico en `< 40 ms`. |
| **NFR-05** | **Extensibilidad `1900 → ∞`:** Calendario `i64` ilimitado y prueba *headless* de 150 años sin *overflow* ni caída de rendimiento. |
| **NFR-06** | **100% Data-Driven:** Mapa, escenario, armas, edificios, leyes, tech y eventos en `data/*.ron` sin lógica hardcodeada por país o año. |
| **NFR-07** | **Calidad (1 Dev + IA):** `#![deny(clippy::unwrap_used, clippy::float_arithmetic)]` en `kuro-core`; 0 crashes en corridas de 20 años. |
| **NFR-08** | **Herramientas de Iteración Rápida (Estilo Jomini):** Consola Debug ultraligera (`F1`) con `observe`, `reload_data`, `fire_event`, `give_resources`, `toggle_debug_ids` y `dump_checksum` desde `v0.1` (ver [09-analisis-referencias-y-mejoras-kuro.md](09-analisis-referencias-y-mejoras-kuro.md)). |

---

## 7. Criterio de Aceptación del MVP v0.1 (*Definition of Done*)

**Total Horizon v0.1 (MVP Base)** está **LISTO** cuando puedes:
1. Abrir el juego, ver el mapa real 3D/2D de México (32 Estados / ~80 localizaciones) a >= 60 FPS y cambiar entre los 3 modos de mapa sin tirones.
2. Elegir cualquiera de los **8 Bloques Regionales**, construir los 4 edificios, cambiar las 3 leyes, investigar tecnología y **diseñar + fabricar tu propio modelo de arma**.
3. Comprar armas/material en el Mercado Internacional, responder a eventos de México que realmente afectan tu partida, formar una alianza y **declarar la guerra**.
4. Dirigir Cuerpos en el mapa, embolsar enemigos cortando suministro, ver la auto-captura de Estados al tomar su Capital, ganar la guerra, firmar la paz anexando territorio y **guardar/cargar tu partida** con estado exacto.
5. Verificar que `tools/verify.ps1` pasa al 100% (tests, determinismo, benchmark y corrida *headless* de 20 años sin crashes).
