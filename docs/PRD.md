# PRD — Product Requirements Document (v2.0)
## Total Horizon — MVP México → Plataforma Mundial 1900–2100+

| Campo | Valor |
| :--- | :--- |
| **Nombre del Juego** | **Total Horizon** |
| **Desarrolladora** | **Devand** |
| **Motor** | **Kuro Engine** (`crates/kuro-*` en Rust DOD/SoA + Cliente Godot 4.6/4.7 3D/2D vía `gdext` `KuroBridge`) |
| **Repositorio** | [`war`](https://github.com/jairbonillacan-cmd/war) (GitHub público) |
| **Versión del PRD** | `2.0` (Revisión profunda: fórmulas, bordes, alcance por niveles y calidad verificable) |
| **Fecha** | Diciembre 2026 |
| **Equipo objetivo** | 1 Desarrollador (**Devand**) + Asistentes de IA |
| **Referencias principales** | **Hearts of Iron IV** (guerra, armamento, producción) + **Europa Universalis V** (mapa 3D/2D, jerarquía territorial, control, auto-captura, situaciones) |
| **Horizonte temporal** | **1900 – 2100** (extensible indefinidamente a `2100 → ∞` mediante datos y mods) |

---

## 1. Visión, Jugador Objetivo y Principios de Diseño

### 1.1 Declaración de Visión
**Total Horizon** es un juego de **Gran Estrategia accesible, ágil y profundamente satisfactorio** para jugadores que disfrutan **gobernar un país con políticas claras, construir infraestructura e industria, investigar tecnologías, hacer política internacional y, sobre todo, diseñar su propio armamento y librar guerras estratégicas**, todo sobre un mapa híbrido 3D/2D estilo *Europa Universalis V* y un motor propio ultrarrápido (**Kuro Engine**) sin *late-game lag*.

### 1.2 Perfil del Jugador Objetivo
- **Jugador principal:** Fan de *HOI4*, *EU4/EU5*, *Age of History* o *Civilization* que ama la guerra, el desarrollo militar y administrar su país, pero **se cansa del *late-game lag*, los menús infinitos de contabilidad y las reglas opacas**.
- **Regla de Accesibilidad ("Fácil de leer, profundo de dominar"):** Un jugador nuevo debe entender en sus primeros **10 minutos** cómo construir una fábrica, diseñar un arma, mover un Cuerpo y aprobar una ley — sin sacrificar la satisfacción táctica de un embolsamiento, un bloqueo naval o una jugada diplomática maestra.

### 1.3 Los 5 Principios Inquebrantables del Producto
1. **Guerra y Armamento primero:** Toda mejora económica, política o tecnológica debe conectarse de forma clara con tu capacidad de construir una nación poderosa y ganar guerras.
2. **Cero hojas de cálculo tediosas:** Números limpios, barras visuales claras, alertas accionables y causas-efectos explícitos en cada tooltip.
3. **México vivo y auténtico en el MVP:** Geografía estratégica reconocible (32 Estados, Sierras Madres, puertos, Istmo de Tehuantepec) y **todo tipo de eventos de México** que hacen cada partida única.
4. **Pulido incremental (una pieza perfecta antes de la siguiente):** Construimos el MVP por niveles verificables (`Vertical Slice → MVP Core → MVP Pulido`), sin acumular sistemas a medio terminar.
5. **Escala sin reescritura:** Lo que construimos para México es exactamente el mismo motor `100% data-driven` que después cargará el mapa mundial `1900–2100+` y paquetes de eras infinitas.

---

## 2. Bucle Jugable Central (*Core Gameplay Loop*)

```mermaid
flowchart LR
    ADMIN["1. Administrar y Construir\n(Leyes, Presupuesto, Fábricas,\nInfraestructura en 32 Estados)"] --> TECH["2. Investigar y Diseñar Armas\n(6 Ramas Tech + Diseñador 4 Ejes\n+ Líneas de Producción Militar)"]
    TECH --> DIPLO["3. Política Internacional y Eventos\n(Alianzas, Compra/Venta Armas,\n5 Potencias Externas, Eventos MX)"]
    DIPLO --> WAR["4. Librar Guerras Estratégicas\n(Cuerpos, Frentes, Logística,\nEmbolsamientos, Aire y Mar)"]
    WAR --> PEACE["5. Paz, Integración y Evolución\n(Conferencia de Paz, Control EU5,\nNueva Era 1900 → 2100+)"]
    PEACE --> ADMIN
```

---

## 3. Definición Realista del Alcance (MVP por Niveles vs. Expansión Mundial)

Para que **1 desarrollador + IA** logre un producto realmente pulido y sin *burnout*, el alcance del MVP se divide en **3 Cortes Progresivos** (ver cronograma detallado por tareas en [PLAN-FASES-Y-TAREAS.md](PLAN-FASES-Y-TAREAS.md)):

| Módulo | **Corte 1: Vertical Slice (`v0.3`, Sem 1–13)** | **Corte 2: MVP Core (`v0.6`, Sem 14–25)** | **Corte 3: MVP Pulido (`v0.9`, Sem 26–32)** | **Post-MVP (`v1.0+`, Mundo 1900–2100+)** |
| :--- | :--- | :--- | :--- | :--- |
| **Mapa 3D/2D** | Mapa real de México (~195 locs, 32 estados, impasables, corredores, transición 3D↔2D, 6 modos de mapa). | Crecimiento visual de ciudades/fábricas/vías férreas/fuertes en 3D. | Pulido de iluminación, agua, clima visual, etiquetas cartográficas dinámicas. | Mapa Mundial (~12k–15k locs con CShapes 2.1 + capa orbital). |
| **Guerra y Armamento** | Cuerpos terrestres, movimiento, terreno, combate, frentes visuales, logística ferroviaria, captura automática EU5. | **Diseñador de Armamento 4 ejes + módulos**, 6 familias, líneas de producción, doctrinas militares. | Dominio **Aéreo** (8 macrorregiones) y **Naval costero** (Golfo/Pacífico, bloqueos, desembarcos). | Flotas oceánicas, Escalera Nuclear 5 niveles, Ciber y Dominio Orbital. |
| **País, Economía y Tech** | Estructura básica de Estado y recursos fijos de prueba. | **10 edificios**, **6 recursos**, cohortes POP ligeras, **Árbol Tech de 6 ramas** (1900–2040+ y repetible). | Balance económico fino, bancarrota controlada, gráfica histórica de PIB/poder. | Mercados globales dinámicos (18–24 bienes), cadenas mundiales. |
| **Política y Diplomacia** | Estados de paz/guerra binarios para probar combate. | **6 leyes**, Presupuesto 4 barras, **5 Bloques de Poder**, **4 Ministros**, Control EU5, Conferencia de Paz, **5 Actores Externos**. | Pulido diplomático, sanciones/préstamos/licencias militares afinadas. | 200+ naciones en mapa, IOs (ONU, OTAN, UE, BRICS), guerras proxy. |
| **Eventos de México** | Hook de eventos en `kuro-core` listo. | Motor `.ron` + Bytecode con **40 eventos base** (8 categorías) probados. | **80–120 eventos de México** con cadenas, cooldowns y localización completa. | Situaciones Dinámicas globales + generador de crisis post-2100. |
| **IA y Escenarios** | IA de prueba básica que cubre fronteras. | **Utility AI de 3 niveles** completa + Escenario principal (*México Fragmentado: 8 Bloques*). | Escenarios adicionales (*México Unido*, *Revolución 1910*, *32 Estados*), saves `zstd` + *Timelapse* + Modding SDK. | Multijugador Lockstep (`kuro-net`) + campañas históricas 1900/1936/1950/1991/2026/2060. |

> **Regla Anti-Scope Creep:** Ninguna funcionalidad de `v1.0+` (mapa mundial, guerra orbital, multijugador en red) se implementa antes de cerrar `v0.9`, pero **Kuro Engine ya nace preparado arquitectónicamente** para todas ellas (ver ADRs).

---

## 4. Diseño Geográfico del Mapa de México (Estilo EU5 Simplificado)

Inspirado directamente en **Europa Universalis V (*Tinto Maps #29*)**, pero diseñado para ser **claro, estratégico y sin micro-caos municipal 1:1**:

### 4.1 Jerarquía de 4 Niveles
1. **Localización Táctica (`LocationId`):** **~195 habitables + ~12 impasables + ~10 corredores + ~30 zonas marítimas** (~247 nodos totales en el grafo CSR).
   - Lleva: Topografía (`Llanura`, `Colina`, `Montaña`, `Altiplano`), Vegetación/Bioma (`Urbano`, `Cultivo`, `Bosque`, `Selva`, `Desierto`), Clima, Ríos fronterizos (aristas marcadas con `BIT_RIVER`), Puerto, Base Aérea, Fortificación y Hub Logístico.
2. **Estado / Provincia (`StateId`):** Los **32 Estados de México**.
   - Nivel único para construir industria, energía, minería, universidades e infraestructura, y agrupar POPs.
   - **Regla EU5 de Capital Estatal:** Cada Estado tiene 1 `capital_location_id`. Si una fuerza enemiga ocupa la Capital Estatal y no quedan localizaciones con `Fortificación >= 1` defendidas en ese Estado, el resto de localizaciones vacías del Estado pasan automáticamente al ocupante en **12 días** (o al instante si quedan sin suministro).
3. **Macrorregión (`MacroRegionId`):** **8 Macrorregiones** que definen Zonas Aéreas, Teatros de Guerra, Clima/Desastres regionales y las facciones del escenario principal.
4. **Nación / Facción (`NationId`):** Entidad soberana en mapa (`OnMap`) o potencia externa (`OffMap`).

### 4.2 Conectividad Marítima y Pasos Críticos (Anti-Aislamiento)
- **Estrechos y Cruces del Mar de Cortés (`BIT_STRAIT` / Rutas de Ferry):** Conexiones navales directas *La Paz ↔ Topolobampo/Mazatlán* y *Santa Rosalía ↔ Guaymas* para que Baja California participe activamente en la guerra sin quedar aislada si hay control naval.
- **Zonas Impasables (*Wastelands*) estilo EU5:** Crestas abruptas de la Sierra Madre Occidental, Sierra Madre Oriental, Sierra Madre del Sur y Gran Desierto de Altar. No permiten paso militar y **adoptan automáticamente el color político del dueño circundante** para mantener fronteras elegantes.
- **Corredores Estratégicos (*Corridors*):** Pasos de montaña/istmo defendibles y cruciales: *Durango–Mazatlán*, *Monterrey–Saltillo*, *Puebla–Veracruz (Cumbres de Maltrata)*, *Istmo de Tehuantepec (Coatzacoalcos–Salina Cruz)*, *Chilpancingo–Acapulco*, *Tepic–Guadalajara*.

### 4.3 Tabla Completa de los 32 Estados y ~195 Localizaciones

| Macrorregión | Estados (32 total) | Locs | Capitales clave y rasgos estratégicos |
| :--- | :--- | :-: | :--- |
| **1. Noroeste** | Baja California, Baja California Sur, Sonora, Sinaloa | 26 | Tijuana, Mexicali, Hermosillo, Culiacán, Mazatlán; Desierto de Altar (impasable), cruces del Mar de Cortés, puertos Pacífico, minería y agricultura. |
| **2. Norte** | Chihuahua, Coahuila, Durango, Zacatecas | 30 | Chihuahua, Cd. Juárez, Saltillo, Torreón, Durango, Zacatecas; corredor ferroviario central del norte, acero/carbón/minería, pasos de Sierra Madre Occidental. |
| **3. Noreste** | Nuevo León, Tamaulipas | 15 | **Monterrey** (motor siderúrgico/industrial), Tampico/Altamira (puerto Golfo), Nuevo Laredo/Reynosa (nodos fronterizos). |
| **4. Occidente** | Jalisco, Nayarit, Colima, Michoacán | 24 | **Guadalajara** (hub tecnológico/industrial), puertos clave de **Manzanillo** y **Lázaro Cárdenas**, Sierra Madre del Sur. |
| **5. Bajío** | Guanajuato, Querétaro, Aguascalientes, San Luis Potosí | 18 | León, Querétaro, SLP, Aguascalientes; manufactura avanzada/aeroespacial y nudo logístico central norte-sur. |
| **6. Altiplano Central** | CDMX, Estado de México, Puebla, Hidalgo, Morelos, Tlaxcala | 24 | **CDMX / Valle de México** (mayor densidad poblacional e industrial), protegido por el Eje Neovolcánico y pasos hacia Puebla/Toluca/Veracruz. |
| **7. Golfo y Sur** | Veracruz, Tabasco, Oaxaca, Guerrero, Chiapas | 36 | **Veracruz** (puerto vital), **Tabasco/Veracruz** (petróleo y refinerías), **Istmo de Tehuantepec**, selvas y montañas de alta defensa. |
| **8. Península de Yucatán** | Campeche, Yucatán, Quintana Roo | 22 | Mérida, Campeche (petróleo marino), Progreso/Cancún (puertos Golfo/Caribe), selva y fuerte identidad regional. |
| **TOTAL** | **32 Estados** | **195** | + **~12 Impasables**, **~10 Corredores** y **~30 Zonas Marítimas**. |

---

## 5. Requisitos Funcionales Detallados (`FR`) y Fórmulas Base

### `FR-01` — Mapa Híbrido 3D/2D Estilo Europa Universalis V
- **FR-01.1 Transición 3D ↔ 2D:** `zoom_progress` (`0.0` cerca → `1.0` lejos) interpola suavemente:
  - Altura del terreno: `height_scale * (1.0 - zoom_progress)`.
  - Ángulo de cámara: de inclinación táctica (~42°) a vista cenital cartográfica (~85°).
  - Material del mapa: de terreno 3D con relieve, sombras y agua animada a mapa político 2D limpio con bordes SDF nítidos y tipografía de nombres de facciones/estados.
- **FR-01.2 6 Modos de Mapa Instantáneos (Teclas `1`–`6`):**
  1. `Político` (colores de facción, fronteras de facción/estado, franjas de ocupación).
  2. `Terreno` (biomas, montañas, pasos, ríos, corredores).
  3. `Logística y Suministro` (ferrocarriles, hubs, cobertura verde/amarillo/rojo).
  4. `Control Territorial` (gradiente 0%–100% estilo EU5).
  5. `Economía y Recursos` (densidad industrial + íconos de Petróleo/Acero/Energía/Manufactura).
  6. `Población y Estabilidad` (densidad demográfica y focos de riesgo/rebelión).
- **FR-01.3 Controles y Selección:** Clic izquierdo selecciona localización/unidad; doble clic en unidad selecciona todos los Cuerpos del mismo tipo en pantalla; arrastrar caja selecciona múltiples Cuerpos; clic derecho ordena mover/atacar (Shift+clic encadena ruta); rueda/teclas `WASD` controlan cámara con inercia suave.

### `FR-02` — Guerra Operacional, Combate, Frentes y Logística
- **FR-02.1 Cuerpos Operacionales:** Cada Cuerpo (`CorpsId`) se compone de **3 a 6 Brigadas** (*Infantería, Montaña, Blindada/Mecanizada, Artillería/Misiles, Antiaérea/Antidron, Ingenieros/Logística*). Tope natural por costo/manpower: ~8–30 Cuerpos por potencia regional.
- **FR-02.2 Modelo Matemático de Combate (Transparente y Legible):**
  - Cada Cuerpo agrega de sus brigadas y armas equipadas:
    - `soft_attack` (contra infantería), `hard_attack` (contra blindados), `defense` (al defender), `breakthrough` (al atacar), `armor_ratio` (proporción blindada), `organization` (`0–100`, capacidad de seguir combatiendo) y `strength` (`0–100%`, personal y equipo real).
  - **Modificadores explícitos mostrados en la tarjeta de combate:**
    - *Terreno del defensor:* Llanura `0%`, Colina `-15%`, Bosque `-20%`, Desierto `-10%` (+desgaste), Selva `-30%`, Urbano `-35%`, Montaña `-40%`. *(Brigadas de Montaña reducen penalización de montaña a la mitad).*
    - *Cruce de río:* `-25%` ataque (mitigado por Ingenieros).
    - *Atrincheramiento:* hasta `+30%` defensa (acumula `+3%/día` estando quieto).
    - *Fortificación:* `+15%` defensa por nivel (niveles 1–5).
    - *Flanqueo:* `+15%` ataque por cada dirección adicional desde la que atacas la misma localización.
    - *Suministro:* `>= 75%` sin penalización; `25%–74%` escala hasta `-35%` combate; `< 25%` hasta `-60%` combate + desgaste diario de organización.
    - *Apoyo Aéreo (CAS) / Superioridad:* hasta `+25%` ataque / `-15%` velocidad enemiga (reducido por Brigadas Antiaéreas/Antidron).
  - **Resolución:** Un bando se retira de la localización cuando `organization == 0`. Si no tiene ninguna localización adyacente aliada a la que retirarse (**Embolsamiento**), el Cuerpo se rinde y pierde el 100% de su fuerza (entregando el 35% de su armamento remanente al vencedor).
- **FR-02.3 Frentes Asistidos vs. Control Directo:**
  - *Directo:* Clic derecho sobre destino o enemigo.
  - *Frente Asistido:* Seleccionas 2–10 Cuerpos, los asignas a la frontera contra una facción enemiga y eliges postura (`Defender`, `Avanzar Equilibrado`, `Ofensiva Total`). Se dibuja una cinta de frente clara sobre el mapa 3D/2D.
- **FR-02.4 Logística Ferroviaria y Portuaria:**
  - Los suministros nacen en la Capital Nacional, Hubs Logísticos y Puertos conectados, y viajan por el grafo CSR con costo reducido por nivel de Infraestructura/Ferrocarril.
  - Si un Cuerpo queda sin suministro (`0%`) durante 12–15 días seguidos, colapsa su organización aunque no sea atacado.
- **FR-02.5 Dominio Aéreo y Naval (Corte 3 — `v0.9`):**
  - *Aéreo:* Escuadrones asignados a cualquiera de las **8 Macrorregiones** con 3 misiones (`Superioridad Aérea`, `Apoyo a Tropas / CAS`, `Bombardeo Estratégico de Fábricas/Logística`).
  - *Naval:* Flotas en las **~30 Zonas Marítimas** con 3 misiones (`Patrulla/Combate`, `Bloqueo de Puertos`, `Soporte Anfibio`). Los desembarcos anfibios requieren superioridad naval en la zona marítima adyacente y toman 7–14 días de preparación.

### `FR-03` — Desarrollo Armamentístico, Diseñador Militar y Producción (Pilar Estrella)
- **FR-03.1 6 Familias de Armamento (1900 → 2100+, extensibles por `.ron`):**
  1. `Infantry` (Rifles → Fusiles de asalto → Sistemas tácticos avanzados).
  2. `ArtilleryMissile` (Cañones → Obuses autopropulsados → MLRS/Misiles tácticos → Hipersónicos).
  3. `Armor` (Autos blindados → Tanques medios/pesados → MBT modernos → Blindados autónomos).
  4. `AirDrone` (Biplanos → Cazas/Bombarderos → Jets → Drones de combate y enjambres IA).
  5. `AirDefenseEW` (Cañones AA → Radares/SAM → Sistemas antidron y guerra electrónica).
  6. `Naval` (Cañoneros/Destructores → Fragatas misileras → Buques de asalto/Drones navales).
- **FR-03.2 Diseñador de Armamento Simple de 4 Ejes + Módulos:**
  - Al investigar una Generación (`Gen 1` a `Gen N`), el jugador puede nombrar y diseñar su **Modelo Nacional** (ej. *"Tanque Jaguar Mk.II"*, *"Fusil Mondragón-48"*, *"Dron Águila-7"*) distribuyendo **Puntos de Diseño** (ganados por Experiencia Militar e I+D) en **4 ejes claros (`0–5` niveles cada uno)**:
    - `Potencia de Fuego` (aumenta ataque blando/duro; sube costo industrial).
    - `Protección / Blindaje` (aumenta defensa/supervivencia; sube costo y consumo energético).
    - `Movilidad / Alcance` (aumenta velocidad/radio aéreo; sube consumo de energía/combustible).
    - `Producción en Masa` (reduce costo de fabricación y mejora fiabilidad en terreno difícil).
  - Más **1 a 2 ranuras de Módulos Especiales** desbloqueados por tecnología (ej. *Blindaje Reactivo, Visión Nocturna, Radar AESA, Munición Guiada, Enlace Autónomo IA*).
  - **Sin *Stockpile Bloat*:** Inventario consolidado por `[Familia][Nivel]` (`Actual`, `Anterior`, `Reserva`). Al diseñar un modelo mejorado, el equipo antiguo pasa automáticamente a reserva/guarniciones o puede venderse en el mercado internacional.
- **FR-03.3 Líneas de Producción Militar:**
  - Cada Fábrica Militar asignada a una línea produce unidades/día según `Eficiencia de Línea` (`30%` inicial → `100%` tras 120 días estables).
  - Si faltan recursos estratégicos (Acero, Energía/Petróleo o Manufactura/Chips), la producción no se congela abruptamente a 0: sufre penalización proporcional clara (`-10%` a `-75%`) con un botón directo para **comprar el déficit a un Actor Externo o construir minas/refinerías**.
- **FR-03.4 4 Doctrinas Militares:** *Guerra de Maniobra*, *Potencia de Fuego Superior*, *Defensa de Montaña y Profundidad* y *Guerra Tecnológica/Autónoma*.

### `FR-04` — Políticas Internas y Administración del País
- **FR-04.1 6 Leyes Nacionales (1 clic, costo en Poder Político, sin laberintos):**
  1. `Impuestos` (Bajos / Equilibrados / Altos / De Guerra).
  2. `Reclutamiento` (Voluntarios / Servicio Obligatorio / Movilización Parcial / Movilización Total).
  3. `Economía` (Civil / Mixta / Industria Pesada / Economía de Guerra).
  4. `Inversión en Ciencia` (Básica / Estatal / Carrera Tecnológica).
  5. `Forma de Gobierno` (República Federal / Centralista / Régimen Militar / Tecnocracia).
  6. `Autonomía y Seguridad` (Alta Autonomía / Equilibrada / Control Estricto).
- **FR-04.2 Presupuesto Simple de 4 Barras:** *Defensa*, *Construcción/Desarrollo*, *Ciencia/I+D* y *Estabilidad/Bienestar*.
  - Muestra claramente `Ingresos - Gastos = Saldo Mensual`.
  - **Regla de Deuda y Bancarrota Controlada (Borde Cubierto):** Si el tesoro cae bajo `0`, el país emite deuda automática con intereses mensuales. Si la deuda supera `2.5x` el PIB anual, se dispara el evento **"Reestructuración de Deuda"** (no es *Game Over* instantáneo: recorta deuda pero aplica penalización temporal de construcción, moral y aprobación de Bloques durante 2 años).
- **FR-04.3 5 Bloques de Poder Internos:** *Fuerzas Armadas, Industria, Trabajadores, Regiones/Gobernadores, Burocracia*.
  - Cada bloque tiene `Influencia (0–100%)` y `Aprobación (0–100)`.
  - `Aprobación >= 70`: otorga bono activo visible (ej. Industria feliz = `+12%` producción; Militares felices = `+10%` experiencia y velocidad de entrenamiento).
  - `Aprobación < 25`: habilita eventos de crisis reales (huelgas, paros, rebelión estatal o ultimátum militar).
- **FR-04.4 Gabinete de 4 Ministros:** *Defensa, Economía, Interior, Exteriores*. Cada uno otorga un bono pasivo y puede asignarse a **1 Directiva Activa** (ej. *Integrar Estado Conquistado*, *Acelerar Producción Militar*, *Negociar Licencia de Armas*, *Estabilizar Región*).
- **FR-04.5 Control Territorial (Estilo EU5 Simplificado):**
  - Cada Estado tiene `Control (0%–100%)` con un objetivo de equilibrio basado en `Distancia/Infraestructura desde Capital + Ley de Gobierno + Integración`.
  - Un Estado recién anexado empieza en `~25% Control` (produce pocos impuestos/reclutas y puede sufrir sabotaje) hasta que lo conectas con infraestructura y asignas al Ministro del Interior o apruebas integración.

### `FR-05` — Construcción y Mejora del País (10 Edificios Claros + 6 Recursos)
- **6 Recursos Estratégicos:** `Presupuesto (Dinero)`, `Alimentos`, `Acero/Minerales`, `Petróleo/Energía`, `Manufactura/Chips`, `Manpower (Reclutas)`.
- **10 Edificios con Función Única y Clara:**
  - *A nivel Estado (32 Estados):*
    1. `Fábrica Civil` (construcción e ingresos fiscales).
    2. `Fábrica Militar` (producción de armamento).
    3. `Planta Energética / Refinería` (Petróleo/Energía → Renovable/Nuclear/Fusión según era).
    4. `Complejo Minero / Siderúrgico` (Acero y minerales estratégicos).
    5. `Universidad / Centro de I+D` (velocidad tecnológica y educación POP).
    6. `Infraestructura (Ferrocarril / Autopista)` (velocidad de tropas, suministro, Control y crecimiento).
  - *A nivel Localización Táctica (~195 Localizaciones):*
    7. `Hub Logístico` (nuevo centro emisor de suministro en frentes alejados).
    8. `Fortificación` (defensa +15%/nivel y bloquea auto-captura del Estado).
    9. `Base Aérea` (capacidad de escuadrones en la Macrorregión).
    10. `Puerto / Astillero` (construcción naval, suministro marítimo y comercio).
- **Cohortes POP Ligeras:** Cada Estado agrupa su población en **4 estratos simples** (*Campesinos/Obreros, Técnicos/Industriales, Profesionales/Ciencia, Élite/Administración*) con tasa de crecimiento, educación y radicalismo. Suficiente para que guerras sangrientas y universidades tengan impacto real sin micro-abrumar al jugador.

### `FR-06` — Árbol Tecnológico 1900–2100+ (6 Ramas)
- **6 Ramas Limpias:** (1) *Infantería y Doctrina*, (2) *Artillería y Misiles*, (3) *Blindados y Mecanización*, (4) *Aviación, Radar y Drones*, (5) *Armada y Guerra Costera*, (6) *Industria, Energía, Cómputo y Sociedad*.
- **2–4 Espacios Simultáneos de Investigación** (escalables con Universidades y Ley de Ciencia).
- **Impacto Real por Nodo:** Cada nodo desbloquea una generación de arma, un módulo de diseño, un nivel de edificio, una mejora logística o una capacidad de nueva era (`CapabilityFlag`).
- **Extensibilidad Infinita Post-2100:** Definido al 100% en `data/tech/*.ron`, con nodos terminales `repeatable: true` de rendimiento logarítmico decreciente (para partidas de 200+ años sin romper el balance).

### `FR-07` — Política Internacional (Mapa + 5 Actores Externos en MVP)
- **FR-07.1 Diplomacia entre Facciones en Mapa:**
  - Acciones: *Mejorar Relaciones, Tratado Comercial, Pacto de No Agresión, Acceso Militar, Alianza Militar, Garantizar Independencia, Enviar Armas/Voluntarios, Declarar Guerra, Conferencia de Paz*.
  - **Cálculo de Warscore (`0–100%`) y Conferencia de Paz:**
    - Se calcula con: `65%` ocupación de Capitales Estatales (ponderadas por importancia) + `20%` victorias/bajas en batallas + `15%` bloqueo de puertos / hastío bélico.
    - **Capitulación automática** cuando una facción pierde `>= 75%` de sus Puntos de Victoria estatales.
    - **Reglas Anti-Bordergore:** En la Conferencia de Paz solo puedes demandar **Estados completos** (o estados costeros/adyacentes a tu territorio o aliados), además de *Crear Estado Satélite*, *Desmilitarizar* o *Reparaciones de Guerra*.
- **FR-07.2 Tablero de 5 Actores Internacionales (*Off-Map* en MVP, Promovibles a Mapa en v1.0):**
  1. `Estados Unidos` — comercio masivo, frontera norte, licencias militares de alta gama, presión/sanciones o alianza.
  2. `Europa` — industria, astilleros/aviación, créditos y acuerdos tecnológicos.
  3. `Bloque Asiático / Euroasiático` — electrónica/manufactura, armamento alternativo, inversión portuaria.
  4. `Latinoamérica` — solidaridad regional, comercio, voluntarios y diplomacia de frontera sur.
  5. `Comunidad Internacional (ONU / Mercados)` — estabilidad financiera y sanciones globales si escalas demasiado tu amenaza bélica.
  - **Acciones Bidireccionales:** *Comprar Lote de Armas*, *Comprar Licencia de Diseño/I+D*, *Vender Excedente de Armas o Petróleo*, *Tratado Comercial / Préstamo*, *Alineación Diplomática* y *Responder a Sanciones/Presiones*.

### `FR-08` — Motor de Todo Tipo de Eventos de México
- **8 Categorías Completas (80–120 eventos en MVP Pulido `v0.9`, 40 en `v0.6`):**
  1. *Políticos e Institucionales* (Reforma Constitucional, Pacto de Gobernadores, Crisis Electoral, Nacionalización/Privatización, Federalismo vs. Centralismo).
  2. *Militares y Seguridad* (Prototipo de Arma Nacional como Fusil Mondragón o Vehículo Blindado, Academia Militar/Aeroespacial, Insurgencia en la Sierra, Crisis de Seguridad Regional, Lealtad de Generales).
  3. *Económicos e Industriales* (Descubrimiento Petrolero en Golfo/Campeche, Boom Industrial del Norte/Bajío, *Nearshoring*, Huelga Minera/Ferroviaria, Crisis Financiera, Escasez de Chips).
  4. *Infraestructura y Megaproyectos* (Corredor Interoceánico del Istmo, Modernización de Veracruz/Manzanillo, Trenes Norte-Sur, Presas Hidroeléctricas, Red Eléctrica/Fusión).
  5. *Desastres Naturales y Clima* (Sismo Mayor, Huracán Cat. 5 en Golfo/Pacífico, Sequía en el Norte, Erupción Volcánica, Estrés Hídrico 2040+).
  6. *Sociales y Culturales* (Alfabetización y Universidades, Identidad Regional, Movimiento Obrero/Estudiantil, Transición Demográfica/Automatización 2050+).
  7. *Diplomacia y Frontera Internacional* (Incidente Fronterizo, Presión Comercial Extranjera, Oferta de Transferencia Militar, Cumbre LatAm, Sanciones Internacionales).
  8. *Ciencia y Futuro (2026–2100+)* (Consorcio de Semiconductores, Enjambres de Drones Autónomos, Red Satelital Mexicana, Gobernanza Asistida por IA, Desalinización Masiva en el Noroeste).
- **Reglas de Diseño de Eventos:**
  - **2 a 4 opciones con consecuencias explícitas** en el tooltip antes de decidir.
  - **Cadenas de Eventos** (ej. *Invertir en Corredor del Istmo* → 12 meses después *Inauguración / Sobrecosto / Sabotaje*) y **Eventos Dinámicos Repetibles** con *cooldown* para campañas de 100–200+ años.
  - **Ritmo configurable:** *Tranquilo / Normal (1 cada 2–4 meses) / Intenso*.

### `FR-09` — Inteligencia Artificial, Escenarios y Condiciones de Victoria
- **Escenarios del MVP (en orden de construcción):**
  1. `México Fragmentado (8 Bloques Regionales)` — **Escenario Principal de `v0.3` y `v0.6`**: guerra multifrente, diplomacia, alianzas y unificación desde 1900, 1936 o 2026.
  2. `México Unido (Desarrollo, Política y Crisis 1900–2100+)` — **En `v0.9`**: administrar todo México, eventos nacionales, diplomacia internacional, rebeliones/crisis y defensa soberana.
  3. `Revolución Mexicana (1910)` — **En `v0.9`**: campaña histórica ferroviaria y política.
  4. `32 Estados Libres (Sandbox)` — **En `v0.9`**: todos los estados compitiendo en caos estratégico.
- **Metas de Partida Seleccionables (Opcionales):** *Unificación Nacional*, *Potencia Económica/Tecnológica*, *Hegemonía Militar* o *Modo Horizonte Infinito* (nunca te obliga a terminar en 2100).
- **Estándar de Calidad de IA:** Juega sin trampas invisibles en Normal; cubre fronteras, construye fábricas según déficit, diseña y actualiza armas cuando investiga una nueva generación, ataca puntos débiles, se retira antes de ser embolsada y negocia paz lógica.

### `FR-10` — UX/UI Accesible, Clara y Reactiva
- **Regla de los 3 Clics:** Toda acción frecuente ocurre en `<= 3 clics` desde el mapa.
- **Barra Superior Limpia:** Presupuesto (`+saldo`), Manpower, Estabilidad, Poder Político, Resumen de 4 Recursos Clave y Control de Tiempo (`Espacio` = Pausa, `1–5` = Velocidad).
- **6 Pestañas Principales Únicas:** `Política`, `Construcción`, `Armamento`, `Tecnología`, `Diplomacia`, `Ejército`.
- **Tooltips con Bloqueo (estilo EU5/CK3):** Al pasar el cursor muestra explicación clara; tras 0.5 s (o clic medio) se fija para inspeccionar conceptos anidados.
- **Audio y Feedback Táctil:** Confirmaciones claras de órdenes, alarmas discretas de combate/eventos, sonido sutil de cámara/mapa y música ambiental adaptable a paz vs. guerra.

---

## 6. Requisitos No Funcionales (`NFR`)

| ID | Categoría | Métrica Exacta Verificable |
| :--- | :--- | :--- |
| **NFR-01** | **Velocidad de Simulación** | MVP México (~195 locs, 32 estados): **`p99 < 0.25 ms/día`** (> 4,000 días/s *headless*). Escala Mundial futura (15,000 locs, 250 países): **`p99 < 1.5 ms/día`** en 8 núcleos. |
| **NFR-02** | **Fluidez Gráfica 3D/2D** | **`>= 60 FPS` mínimo / `120 FPS` objetivo** a 1080p/1440p mientras el juego avanza a Velocidad 5; cambio de modo de mapa en `< 1 ms`. |
| **NFR-03** | **Determinismo Bit a Bit** | Checksum `BLAKE3` idéntico corriendo 10 años en `1 hilo == N hilos` y `correr seguido == guardar + cargar + continuar`. |
| **NFR-04** | **Guardado y Carga** | Guardado/carga atómico (`postcard + zstd`) en **`< 40 ms`**, con autosave rotativo de 3 slots y cero riesgo de corrupción. |
| **NFR-05** | **Extensibilidad `1900 → ∞`** | Calendario `i64` ilimitado; test de estrés de **250 años (1900–2150)** sin *overflow*, sin caída de velocidad y con economía estable. |
| **NFR-06** | **100% Data-Driven y Modding** | Todos los mapas, armas, edificios, leyes, tecnologías y eventos cargan desde `data/` (`.ron` + `.ftl`), sobreescribibles en `mods/` con reporte exacto de errores en arranque. |
| **NFR-07** | **Mantenibilidad (1 Dev + IA)** | `crates/kuro-*` 100% testeable con `cargo test` sin GUI; `client-godot/` modular en texto plano conectado solo por `KuroBridge`; archivos fuente idealmente `< 500 líneas`. |
| **NFR-08** | **Confiabilidad** | `#![deny(clippy::unwrap_used, clippy::float_arithmetic)]` en `kuro-core`; **0 crashes** en corridas *Observer Mode* de 50 años. |

---

## 7. Criterios de Aceptación por Corte (*Definition of Done*)

- **Gate Corte 1 (`v0.3` — Vertical Slice, Sem 13):** Mapa 3D/2D real de México a >= 60 FPS + puedes mover Cuerpos, trazar frentes, combatir con terreno/logística, embolsar enemigos y conquistar Estados con la regla EU5 de Capital Estatal.
- **Gate Corte 2 (`v0.6` — MVP Core, Sem 25):** Campaña completa jugable en *México Fragmentado*: construyes los 10 edificios, investigas en 6 ramas, diseñas y produces tus armas, manejas las 6 leyes/5 Bloques/4 Ministros, negocias con los 5 Actores Externos, resuelves 40+ eventos de México y la IA compite de principio a fin hasta Conferencia de Paz.
- **Gate Corte 3 (`v0.9` — MVP México Pulido, Sem 32):** Aire y Naval costero integrados, 80–120 eventos de México pulidos, 4 escenarios jugables, guardado/carga + *Timelapse*, prueba automática de 250 años aprobada, 0 bugs bloqueantes y documentación de Modding lista.
