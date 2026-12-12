# PRD — Product Requirements Document (v1.0)
## Total Horizon — MVP México → Plataforma Mundial 1900–2100+

| Campo | Valor |
| :--- | :--- |
| **Nombre del Juego** | **Total Horizon** |
| **Desarrolladora** | **Devand** |
| **Motor** | **Kuro Engine** (`crates/kuro-*` en Rust DOD/SoA + Cliente Godot 4.6/4.7 3D/2D vía `gdext`) |
| **Repositorio** | `war` (GitHub público) |
| **Versión del PRD** | `1.0` (Línea Base MVP México) |
| **Fecha** | Diciembre 2026 |
| **Equipo objetivo** | 1 Desarrollador (Devand) + Asistentes de IA |
| **Referencias principales** | **Hearts of Iron IV** (guerra, armamento, producción) + **Europa Universalis V** (mapa híbrido 3D/2D, jerarquía territorial, control, situaciones) |
| **Horizonte temporal** | **1900 – 2100** (extensible indefinidamente a `2100 → ∞` por configuración/mods) |

---

## 1. Visión del Producto y Pilares de Experiencia

### 1.1 Declaración de Visión
Construir un juego de **Gran Estrategia accesible, ágil y profundamente rejugable** para jugadores que disfrutan **hacer políticas, construir y modernizar su país, desarrollar tecnologías, jugar política internacional y, sobre todo, diseñar armamento y librar guerras estratégicas**, con un motor ultrarrápido sin *late-game lag* y un mapa híbrido 3D/2D inspirado en *Europa Universalis V*.

### 1.2 Los 4 Pilares de Experiencia (Reglas que Gobiernan Cada Feature)
1. **Simple de jugar, profundo para dominar:** Ninguna pantalla debe sentirse como una hoja de cálculo de contabilidad. Toda acción muestra claramente su costo, su efecto inmediato y su consecuencia estratégica.
2. **La guerra y el desarrollo armamentístico son el corazón:** Diseñar armas, fabricarlas, modernizar tu ejército, elegir doctrina y ejecutar campañas militares debe ser siempre la parte más emocionante y gratificante del juego.
3. **México vivo y con personalidad propia en el MVP:** El país reacciona a tus decisiones mediante **todo tipo de eventos de México** (políticos, militares, económicos, sociales, culturales, desastres naturales, diplomáticos y futuros), haciendo cada partida memorable.
4. **Rápido hoy, escalable al mundo mañana:** Todo lo que construimos para el MVP de México (mapa, economía, política, eventos, diplomacia, IA) es **100% data-driven**, permitiendo expandir del mapa de México al mapa mundial 1900–2100+ sin reescribir el motor.

---

## 2. Alcance del Producto: MVP (México) vs. Expansión Mundial

| Módulo | MVP v0.1 — México (Alcance de este PRD) | v1.0 — Mundo 1900–2100 | v1.x+ — Horizonte Infinito (2100→∞) |
| :--- | :--- | :--- | :--- |
| **Mapa** | México completo: **32 Estados**, **~195 Localizaciones tácticas**, **~30 Zonas marítimas**, corredores e impasables estilo EU5. | Mapa mundial completo (~12,000–15,000 localizaciones con CShapes 2.1). | Paquetes de mapa / capa orbital y cislunar moddeables. |
| **Guerra y Armamento** | Cuerpos Operacionales, Diseñador de Armamento de 4 ejes + módulos, 6 familias de armas, frentes, logística ferroviaria/portuaria, aire y mar costero. | Flotas oceánicas, aviación estratégica intercontinental, Escalera Nuclear de 5 niveles, ciber y satélites ISR. | Guerra autónoma total, armas de energía dirigida, dominios custom por mods. |
| **Construcción y Economía** | 10 edificios claros a nivel Estado/Localización, 6 recursos estratégicos, cohortes POP ligeras, infraestructura visible en 3D. | Mercados dinámicos globales, 18–24 recursos, cadenas globales de suministro y comercio marítimo. | Fusión, cómputo IA masivo, megaciudades/arcologías, curvas logísticas anti-overflow. |
| **Política Interna** | 6 leyes nacionales, presupuesto de 4 barras, 5 Bloques de Poder, Gabinete de 4 ministros, Control Territorial. | Constituciones avanzadas, federaciones, elecciones/golpes detallados, partidos dinámicos. | Gobernanza asistida por IA y nuevos modelos de Estado moddeables. |
| **Política Internacional** | Diplomacia en mapa entre facciones mexicanas + **5 Actores Geopolíticos Externos** (EE.UU., Europa, Asia/Eurasia, LatAm, ONU/Mercados). | 200+ naciones en el mapa, Organizaciones Internacionales (ONU, OTAN, UE, BRICS), guerras proxy. | Alianzas continentales y bloques emergentes dinámicos. |
| **Eventos** | Catálogo inicial de **80–120 eventos de México** en 8 categorías + generador dinámico repetible. | Cientos de Situaciones Dinámicas globales y eventos regionales. | Director de Crisis Emergentes + SDK de eventos para comunidad. |
| **Tecnología** | 6 ramas tecnológicas cubriendo **4 bloques de era** en el MVP (1900, 1940, 1990, 2030+) + prototipo de tecnología repetible. | Árbol completo 1900–2100 con transiciones por hitos tecnológicos. | Tecnologías de frontera repetibles + `EraPacks` externos. |

---

## 3. Diseño del Mapa de México (Jerarquía Estilo EU5 Simplificada)

Siguiendo la estructura de *Europa Universalis V* (*Tinto Maps #29*), pero **simplificada para que sea ágil, legible y divertida (NO 1:1 municipal)**:

### 3.1 Jerarquía de 4 Niveles
1. **Localización Táctica (~195 habitables + ~12 impasables + ~10 corredores + ~30 marítimas):** Donde se mueven y combaten los ejércitos, se construyen fuertes/puertos/bases aéreas y aplican terreno (Llanura, Colina, Montaña, Selva, Desierto, Urbano) + clima.
2. **Estado / Provincia (Los 32 Estados de México):** Nivel principal de **administración y construcción civil/militar** (fábricas, energía, universidades, infraestructura) y almacenamiento logístico regional.
   - **Regla EU5 de Captura Automática:** Cada Estado tiene una **Capital Estatal**. Si un enemigo conquista la Capital Estatal y no quedan fortalezas activas en ese estado, las localizaciones vecinas desprotegidas pasan automáticamente al ocupante en 10–15 días. *Elimina la persecución tediosa de casillas vacías.*
3. **Macrorregión (8 Regiones Estratégicas):** Agrupan estados para teatros de guerra, zonas aéreas, clima regional, identidad política y el escenario *México Fragmentado*.
4. **Nación / Facción:** Entidad soberana que controla políticas, presupuesto, I+D, ejército y diplomacia.

### 3.2 Distribución de los 32 Estados y ~195 Localizaciones

| Macrorregión | Estados incluidos | Localizaciones tácticas (aprox.) | Rasgos estratégicos, corredores y recursos clave |
| :--- | :--- | :---: | :--- |
| **1. Noroeste** | Baja California, Baja California Sur, Sonora, Sinaloa | ~26 | Frontera clave (Tijuana/Mexicali), desierto de Altar (impasable), puertos del Pacífico (Ensenada, Mazatlán), agricultura y minería. |
| **2. Norte** | Chihuahua, Coahuila, Durango, Zacatecas | ~30 | Llanuras y corredores ferroviarios norte-sur, paso montañoso Durango–Mazatlán, Sierra Madre Occidental (barrera impasable parcial), acero/carbón/minería. |
| **3. Noreste** | Nuevo León, Tamaulipas | ~15 | Polo industrial pesado (**Monterrey**), corredor Monterrey–Saltillo, puertos del Golfo (Altamira/Tampico), frontera comercial clave (Nuevo Laredo/Reynosa). |
| **4. Occidente** | Jalisco, Nayarit, Colima, Michoacán | ~24 | Polo tecnológico/industrial (**Guadalajara**), puertos estratégicos del Pacífico (**Manzanillo, Lázaro Cárdenas**), Sierra Madre del Sur. |
| **5. Bajío / Centro-Norte** | Guanajuato, Querétaro, Aguascalientes, San Luis Potosí | ~18 | Corazón manufacturero, aeroespacial y automotriz; encrucijada logística vital entre el Norte y el Valle de México. |
| **6. Altiplano Central** | CDMX, Estado de México, Puebla, Hidalgo, Morelos, Tlaxcala | ~24 | Mayor densidad poblacional e industrial del país; protegido por el **Eje Neovolcánico** (pasos clave hacia Veracruz, Puebla y Toluca). |
| **7. Golfo y Sur** | Veracruz, Tabasco, Oaxaca, Guerrero, Chiapas | ~36 | **Petróleo y refinerías** (Veracruz/Tabasco), puerto histórico de **Veracruz**, **Istmo de Tehuantepec** (cuello de botella geoestratégico vital), selva y montañas difíciles. |
| **8. Península de Yucatán** | Campeche, Yucatán, Quintana Roo | ~22 | Plataformas petroleras (Sonda de Campeche), terreno plano/selvático, puertos del Caribe/Golfo (Progreso/Cancún), fuerte identidad regional. |
| **TOTAL TIERRA** | **32 Estados** | **~195** | + **~12 Zonas Impasables** (picos/desiertos que toman el color del dueño circundante), **~10 Corredores** y **~30 Zonas Marítimas**. |

---

## 4. Requisitos Funcionales Detallados (`FR`)

### `FR-01` — Mapa Híbrido 3D/2D Estilo Europa Universalis V
- **FR-01.1 Transición fluida 3D ↔ 2D:** Al acercar la cámara (`zoom_progress → 0.0`), el jugador ve relieve 3D real de México (heightmap INEGI/CEM), agua 3D animada, sombras, ciudades/fábricas y unidades 3D instanciadas. Al alejar la cámara (`zoom_progress → 1.0`), el terreno se aplana progresivamente hacia un mapa político/cartográfico 2D nítido con fronteras de alto contraste y símbolos tácticos claros.
- **FR-01.2 Modos de Mapa Instantáneos (Teclas `1` a `6`):**
  1. `Político` (facciones, fronteras gruesas y ocupación con franjas).
  2. `Terreno y Clima` (montañas, selvas, pasos, ríos, corredores).
  3. `Suministro y Logística` (ferrocarriles, hubs, nivel de abastecimiento verde/amarillo/rojo).
  4. `Control Territorial` (degradado 0%–100% estilo EU5).
  5. `Economía y Recursos` (fábricas, petróleo, acero, energía, desarrollo).
  6. `Población y Estabilidad` (densidad demográfica y focos de descontento).
- **FR-01.3 Interacción limpia:** Clic izquierdo selecciona localización/estado o unidad; clic derecho da orden de movimiento/ataque; arrastrar caja selecciona múltiples Cuerpos.

### `FR-02` — Guerra Operacional, Frentes y Logística
- **FR-02.1 Cuerpos Operacionales (Anti-*Division Spam*):** Las fuerzas terrestres se organizan en **Cuerpos** compuestos por **3 a 6 Brigadas** personalizables (Infantería, Montaña, Mecanizada/Blindada, Artillería, Antiaérea/Antidron, Ingenieros/Logística). Una potencia controla típicamente entre 6 y 30 Cuerpos (fácil de leer y comandar).
- **FR-02.2 Combate Táctico Legible:** Al entrar en batalla se muestra una tarjeta limpia con: *Ataque Blando / Duro, Defensa, Organización, Moral, Terreno, Atrincheramiento, Apoyo Aéreo y Suministro*.
- **FR-02.3 Embolsamiento y Logística Real:** Cada Cuerpo consume suministros desde el Hub/Puerto conectado más cercano por ferrocarril o carretera. Si un Cuerpo queda rodeado y sin conexión logística, pierde organización rápidamente y puede rendirse (entregando parte de su equipamiento al vencedor).
- **FR-02.4 Modos de Control Militar:**
  - *Directo:* Mover y atacar localización por localización.
  - *Frente Asistido:* Asignar un grupo de Cuerpos a una frontera y elegir postura (*Defender, Avanzar con Cautela, Ofensiva Total*) para evitar micro cansado en frentes largos.
- **FR-02.5 Dominio Aéreo y Naval (Accesible):**
  - *Aéreo:* Asignas escuadrones a una de las **8 Macrorregiones** con 3 misiones claras: **Superioridad Aérea**, **Apoyo a Tropas (CAS)** o **Bombardeo de Infraestructura/Fábricas**.
  - *Naval:* Flotas costeras en las zonas marítimas del Golfo y Pacífico con 3 misiones: **Patrulla/Combate**, **Bloqueo de Puertos** (asfixia comercio/suministro enemigo) y **Escolta de Desembarco Anfibio**.

### `FR-03` — Desarrollo Armamentístico, Diseñador Militar y Producción (Pilar Estrella)
- **FR-03.1 Familias de Armamento (6 Familias Base, extensibles por `.ron`):**
  1. `Armamento de Infantería` (Rifles de cerrojo → Fusiles de asalto → Sistemas tácticos con visión/exoesqueletos).
  2. `Artillería y Misiles` (Cañones de campaña → Obuses autopropulsados → MLRS/Misiles de precisión → Hipersónicos).
  3. `Blindados y Vehículos` (Camiones/Autos blindados → Tanques medios/pesados → MBT modernos → Blindados híbridos/autónomos).
  4. `Aviación y Drones` (Biplanos → Cazas/Bombarderos → Jets → Drones tácticos/enjambres autónomos).
  5. `Defensa Aérea y Guerra Electrónica` (Cañones AA → Radares/SAMs → Sistemas antidron/láser).
  6. `Buques y Sistemas Navales` (Cañoneros/Destructores → Fragatas misileras → Portaaviones/Drones navales).
- **FR-03.2 Diseñador Armamentístico Simple y Satisfactorio:**
  - Al desbloquear una generación tecnológica, puedes crear un **Modelo Nacional** (ej. *"Tanque Jaguar Mk.II"*, *"Fusil Mondragón-45"*, *"Dron Águila-7"*) ajustando **4 barras claras** con puntos de diseño (obtenidos por experiencia militar e I+D):
    - `Potencia de Fuego`
    - `Blindaje / Supervivencia`
    - `Movilidad / Alcance`
    - `Producción en Masa (Menor Costo / Mayor Fiabilidad)`
  - Más **1 a 2 Módulos Especiales** desbloqueables por tecnología (ej. *Blindaje Reactivo, Visión Nocturna, Radar AESA, Munición Guiada, Enlace Autónomo IA*).
  - **Sin *Stockpile Bloat*:** Las armas se agrupan por Familia + Generación + Modelo Activo; el equipo viejo se actualiza progresivamente, se pasa a guarniciones o se vende en el mercado internacional.
- **FR-03.3 Líneas de Producción Militar:** Asigna tus **Fábricas Militares** a líneas de producción con barras simples de eficiencia (crece con el tiempo si no cambias el modelo) y alertas claras cuando falte Acero, Petróleo/Energía o Manufactura/Chips.
- **FR-03.4 Doctrinas Militares:** 4 caminos claros con identidad real: *Guerra de Maniobra/Relámpago*, *Potencia de Fuego Superior*, *Defensa en Profundidad/Montaña* y *Guerra Asimétrica/Tecnológica-Autónoma*.

### `FR-04` — Políticas Internas y Administración del País
- **FR-04.1 Leyes Nacionales (6 Ejes Claros — 1 clic con costo político):**
  1. `Impuestos` (Bajos / Equilibrados / Altos / De Guerra) — balancea ingresos vs. crecimiento y felicidad.
  2. `Reclutamiento` (Voluntarios / Servicio Obligatorio / Movilización Parcial / Movilización Total) — balancea *manpower* vs. productividad civil.
  3. `Economía` (Civil / Mixta / Industria Pesada / Economía de Guerra) — regula velocidad de construcción civil vs. militar.
  4. `Inversión Científica` (Básica / Estatal / Carrera Tecnológica) — velocidad de I+D y costo presupuestario.
  5. `Forma de Gobierno` (República Federal / Centralista / Régimen Militar / Tecnocracia) — bonos distintos de control, estabilidad y costo de guerra.
  6. `Seguridad y Autonomía` (Alta Autonomía / Equilibrada / Control Estricto) — balancea Control Estatal vs. riesgo de revueltas regionales.
- **FR-04.2 Presupuesto Simple de 4 Barras:** *Defensa, Desarrollo/Construcción, Ciencia/Educación, Estabilidad/Bienestar*. Muestra al instante el saldo mensual (superávit, déficit, nivel de deuda).
- **FR-04.3 Bloques de Poder Internos (5 Bloques):** *Fuerzas Armadas, Industria, Trabajadores, Regiones/Gobernadores, Burocracia*. Cada bloque tiene `Influencia` y `Aprobación (0–100)`. Si un bloque poderoso está feliz otorga bonos claros; si cae por debajo de 25 dispara eventos de crisis (huelgas, fuga de inversión, sabotaje o amenaza de golpe).
- **FR-04.4 Gabinete de 4 Ministros:** *Defensa, Economía, Interior, Exteriores*. Cada ministro aporta un bono pasivo y puede asignarse a una **Directiva Activa** (ej. *Integrar Estado conquistado*, *Acelerar fábrica de armas*, *Negociar compra de licencias*, *Calmar disturbios*).

### `FR-05` — Construcción y Mejora del País
- **FR-05.1 10 Edificios Claros y Funcionales:**
  - *A nivel Estado (Provincias):*
    1. `Fábrica Civil` (aumenta velocidad de construcción e ingresos).
    2. `Fábrica Militar` (produce armamento para tus ejércitos).
    3. `Planta Energética / Refinería` (produce Energía/Combustible; evoluciona de carbón/petróleo a nuclear/renovable/fusión).
    4. `Complejo Extractivo / Siderúrgico` (aumenta Acero/Minerales y recursos locales).
    5. `Universidad / Centro de I+D` (acelera investigación tecnológica y eleva educación).
    6. `Infraestructura (Ferrocarril / Autopista)` (aumenta velocidad de tropas, suministro, Control y crecimiento económico).
  - *A nivel Localización Táctica:*
    7. `Hub Logístico` (extiende suministro a frentes lejanos).
    8. `Fortificación` (bono defensivo masivo + bloquea captura automática del estado hasta ser tomada).
    9. `Base Aérea` (capacidad de escuadrones/drones en la macrorregión).
    10. `Puerto / Astillero` (construye barcos, habilita comercio marítimo y suministro naval).
- **FR-05.2 Crecimiento Visual:** Al mejorar un Estado, el mapa 3D refleja visualmente el progreso (nodos urbanos más desarrollados, vías férreas visibles, fortificaciones en pasos de montaña, puertos activos).

### `FR-06` — Árbol Tecnológico (1900–2100+ Extensible)
- **FR-06.1 Estructura en 6 Ramas Limpias:**
  1. `Infantería y Doctrina`
  2. `Artillería, Cohetes y Misiles`
  3. `Blindados y Mecanización`
  4. `Aviación, Radar y Drones`
  5. `Armada y Guerra Costera`
  6. `Industria, Energía, Cómputo y Sociedad`
- **FR-06.2 Regla de Impacto Tangible:** Cada tecnología desbloquea al menos un elemento concreto (nueva generación de arma, módulo de diseño, nuevo nivel de edificio, política o mejora significativa de logística/producción).
- **FR-06.3 Extensibilidad 2100+:** El árbol se carga desde `data/tech/*.ron`, soporta requisitos cruzados, no tiene límite de año y provee nodos finales `repeatable: true` con rendimientos logarítmicos para partidas infinitas post-2100.

### `FR-07` — Política Internacional (En Mapa + Actores Externos en MVP)
- **FR-07.1 Diplomacia entre Facciones del Mapa:**
  - Acciones claras: *Mejorar/Empeorar Relaciones, Tratado Comercial, Pacto de No Agresión, Acceso Militar, Alianza Militar, Garantizar Independencia, Declarar Guerra, Enviar Voluntarios/Armas, Conferencia de Paz* (anexar estados, liberar facción, crear estado satélite, reparaciones de guerra).
- **FR-07.2 Tablero de Potencias Externas (Exclusivo para que el MVP México tenga Política Internacional Real):**
  - El MVP incluye **5 Actores Internacionales** con relación (`-100` a `+100`), postura ideológica/estratégica y acciones bidireccionales:
    1. `Estados Unidos` (comercio masivo, frontera norte, licencias militares, presión diplomática/sanciones o alianza).
    2. `Europa` (tecnología industrial, armamento naval/aéreo, acuerdos comerciales y préstamos).
    3. `Bloque Asiático / Euroasiático` (manufactura/electrónica, armas alternativas, energía e inversión en puertos).
    4. `Latinoamérica` (solidaridad regional, comercio, voluntarios/apoyo diplomático, frontera sur).
    5. `Comunidad Internacional / Mercados Globales (ONU / Banca)` (estabilidad de deuda, embargos internacionales si subes demasiado tu amenaza bélica).
  - **Acciones disponibles con Actores Externos:**
    - *Comprar armamento extranjero* (rápido si estás en guerra y te faltan tanques/aviones).
    - *Comprar licencia de diseño / transferencia tecnológica* (acelera tu propia industria armamentística).
    - *Vender excedentes de armas o petróleo* (financia tu presupuesto).
    - *Firmar tratado comercial / pedir crédito de infraestructura*.
    - *Alinearte o mantener soberanía* (gestiona presiones externas y evita sanciones o bloqueos navales).
  - **Escalado a v1.0:** Estos mismos `ExternalActorId` usan el mismo contrato de datos que las naciones del mapa; al cargar el mapa mundial, simplemente se vinculan a sus territorios físicos sin cambiar la lógica diplomática.

### `FR-08` — Sistema de Todo Tipo de Eventos de México
El MVP debe incluir un motor de eventos ágil y **80–120 eventos iniciales de México** (extensibles infinitamente vía `.ron`) cubriendo **8 categorías completas**:

| Categoría | Ejemplos concretos (1900 → 2100+) | Impacto típico en gameplay |
| :--- | :--- | :--- |
| **1. Políticos e Institucionales** | *Reforma Constitucional, Crisis Electoral, Pacto entre Gobernadores, Nacionalización vs. Privatización, Reforma Fiscal, Escándalo en el Gabinete, Centralismo vs. Federalismo.* | Cambia aprobación de Bloques de Poder, Estabilidad, Control y desbloquea leyes. |
| **2. Militares y Seguridad** | *Prototipo de Arma Nacional exitoso (ej. Fusil Mondragón / Vehículo Blindado), Creación de Escuela Militar/Aeroespacial, Insurgencia en la Sierra, Motín/Lealtad de Generales, Crisis de Seguridad Regional, Carrera Armamentística en la Frontera.* | Experiencia militar, bonos de diseño de armas, unidades élite, combate o rebeliones locales. |
| **3. Económicos e Industriales** | *Descubrimiento Petrolero en el Golfo/Campeche, Auge Manufacturero del Norte/Bajío, Crisis Financiera Internacional, Huelga Minera/Ferroviaria, Boom de Relocalización Industrial (*Nearshoring*), Escasez de Semiconductores.* | Recursos en estados, fábricas gratis, inflación/presupuesto o paros temporales. |
| **4. Infraestructura y Megaproyectos** | *Ferrocarril Transístmico / Corredor Interoceánico, Modernización del Puerto de Veracruz/Manzanillo, Presas Hidroeléctricas, Red Eléctrica Nacional, Corredor Ferroviario Norte-Sur, Planta de Fusión/Energía Limpia (Era V).* | Decisiones de inversión multimes con grandes bonos permanentes de logística y desarrollo. |
| **5. Desastres Naturales y Clima** | *Sismo Mayor en el Centro/Sur, Huracán Categoría 5 en Golfo o Pacífico, Sequía Prolongada en el Norte, Erupción Volcánica (Popocatépetl/Colima), Estrés Hídrico 2040+.* | Daño temporal a infraestructura/suministro; elegir respuesta rápida (costo dinero vs. estabilidad y Control). |
| **6. Sociales y Culturales** | *Reforma Educativa y Alfabetización, Movimiento Estudiantil/Obrero, Identidad Regional (Yucatán/Norte/Sur), Auge Científico Universitario, Transición Demográfica y Automatización (2050+).* | Educación/I+D, tasa de crecimiento POP, aprobación social, estabilidad. |
| **7. Diplomacia y Frontera Internacional** | *Incidente Fronterizo, Presión Comercial Extranjera, Oferta de Transferencia de Tecnología Militar, Cumbre Latinoamericana, Sanciones por Expansión Militar, Crisis Marítima en el Golfo/Pacífico.* | Modifica relaciones con Actores Externos, abre comercio de armas, tratados o crisis militares. |
| **8. Ciencia y Futuro (2026–2100+)** | *Consorcio Nacional de Semiconductores, Primer Enjambre de Drones Autónomos, Red Satelital Mexicana, Gobernanza Asistida por IA, Desalinización Masiva en el Noroeste, Aceleración Energética Siglo XXII.* | Desbloquea módulos de armamento avanzado, edificios de nueva era y eventos post-2100. |

- **Reglas de Calidad de Eventos:**
  - Ningún evento es puro "texto sin decisión": todos tienen **2 a 4 opciones claras** con sus consecuencias exactas visibles en el *tooltip* antes de hacer clic.
  - Soportan **Cadenas de Eventos** (una decisión hoy puede disparar un seguimiento 6 meses después) y **Eventos Dinámicos Repetibles** con enfriamiento (*cooldown*) para que una partida de 150 años nunca se quede muda.
  - Cadencia balanceada: promedio de 1 evento cada 2–4 meses (configurable por el jugador: *Normal / Intenso / Histórico*).

### `FR-09` — Inteligencia Artificial y Escenarios Jugables del MVP
- **FR-09.1 Escenarios del MVP (4 modos sobre el mismo mapa de México):**
  1. `México Fragmentado (8 Bloques Regionales)` — Guerra multifrente + alianzas + unificación.
  2. `México Unido (Desarrollo, Política y Crisis 1900–2100+)` — Construir potencia mexicana, gestionar eventos, diplomacia internacional y guerras ante crisis/rebeliones/incursiones.
  3. `Revolución Mexicana (1910)` — Campaña histórica de guerra civil, ferrocarriles y reformas.
  4. `32 Estados Libres (Sandbox Total)` — Todos los estados compitiendo desde cero.
- **FR-09.2 Requisitos de la IA:**
  - Debe cubrir sus fronteras con rivales/enemigos, atacar cuando tenga superioridad o brecha logística, retirarse si corre riesgo de embolsamiento, producir equipamiento acorde a su déficit, investigar armas acordes a la era y firmar paz razonable si está perdiendo decisivamente.
  - Jamás debe spamear unidades vacías sin armas ni ofertas diplomáticas cada 2 días.

### `FR-10` — UX / UI Simple, Limpia y Legible
- **Regla de los 3 Clics:** Cualquier acción frecuente (construir fábrica, diseñar arma, mover cuerpo, aprobar ley, negociar con EE.UU./Europa, elegir tecnología) debe alcanzarse en **máximo 2–3 clics** desde la vista principal del mapa.
- **Barra Superior Limpia (6 Indicadores Maestros):** *Presupuesto (+balance), Manpower, Estabilidad, Poder Político, Recursos Clave (resumen compacto) y Fecha/Velocidad (Pausa + Vel 1–5)*.
- **6 Pestañas Principales Únicas (menú lateral/superior compacto):**
  1. `Política y Gabinete`
  2. `Construcción y Economía`
  3. `Armamento y Producción`
  4. `Tecnología`
  5. `Diplomacia Internacional`
  6. `Ejército y Teatros`
- **Alertas Inteligentes Arriba:** Íconos claros solo cuando requiere tu atención (fábrica ociosa, sin investigación activa, división sin suministro, evento pendiente, propuesta diplomática).

---

## 5. Requisitos No Funcionales (`NFR`)

| ID | Categoría | Requisito Cuantitativo Medible |
| :--- | :--- | :--- |
| **NFR-01** | **Rendimiento de Simulación** | En MVP México (~195 locs, 32 facciones): **< 0.25 ms/día** (> 4,000 días/seg en *headless*). En escala Mundial futura (15,000 locs, 250 países): **< 1.5 ms/día** en CPU de 8 núcleos. |
| **NFR-02** | **Fluidez Gráfica (Mapa 3D/2D)** | **≥ 60–120 FPS estables** a 1080p/1440p en GPU dedicada de gama media mientras la simulación avanza a Velocidad 5, sin micro-tirones al cambiar modos de mapa. |
| **NFR-03** | **Determinismo Bit a Bit** | Mismos comandos iniciales = mismo checksum `BLAKE3` en 1 hilo o N hilos, en cualquier CPU (garantizado por `Fx64`, sin `HashMap` no determinista en simulación). |
| **NFR-04** | **Guardado y Carga Rápida** | Guardar/cargar partida binaria (`zstd`) en **< 40 ms** sin congelar la cámara ni la música. |
| **NFR-05** | **Extensibilidad Temporal** | Calendario `i64` sin límite de año; el juego corre de 1900 a 2100 y puede extenderse a 2200/2500+ sin *overflow* numérico ni caída de rendimiento. |
| **NFR-06** | **Arquitectura Data-Driven y Modding** | 100% de mapas, escenarios, armas, edificios, tecnologías, leyes y eventos cargados desde `data/` (`.ron`) con soporte de sobreescritura en `mods/` y validación en arranque. |
| **NFR-07** | **Mantenibilidad (1 Dev + IA)** | Separación estricta `crates/kuro-*` (núcleo Rust de **Kuro Engine** testeable sin GUI vía `cargo test`) y `client-godot/` (archivos de texto plano `.tscn`/`.gd`/`.gdshader`) conectados por una única clase `KuroBridge`. |
| **NFR-08** | **Estabilidad y Cero Crashes** | Cero `unwrap()` en rutas de runtime en Rust; errores de datos de mods reportados con archivo y línea en lugar de cerrar el juego. |

---

## 6. Criterios de Aceptación del MVP (*Definition of Done*)

El **MVP México v0.1** se considerará completado cuando se cumplan los 8 criterios siguientes:
1. **Mapa 3D/2D operativo:** México completo (32 estados, ~195 localizaciones, impasables, corredores, costas) con relieve 3D real que transiciona suavemente a mapa 2D cartográfico y 6 modos de mapa a ≥ 60 FPS.
2. **Ciclo completo de guerra y armamento:** El jugador puede investigar un arma, diseñar un modelo personalizado, asignarlo a fábricas militares, equipar un Cuerpo, trazar un frente, embolsar a una facción enemiga y ganar una guerra firmando un Tratado de Paz (con regla EU5 de captura por Capital Estatal funcionando).
3. **Ciclo completo de país y política:** El jugador puede construir los 10 edificios, cambiar las 6 leyes, mover el presupuesto, gestionar los 5 Bloques de Poder, usar los 4 ministros del Gabinete y ver crecer el Control Territorial.
4. **Política Internacional funcional:** El jugador puede negociar tanto con facciones del mapa como con los 5 Actores Externos (comprar armas/licencias, comerciar, recibir sanciones o alianzas).
5. **México vivo:** Al menos **80 eventos distintos de México** distribuidos en las 8 categorías disparándose coherentemente con opciones y efectos reales.
6. **IA completa:** Una partida en *Observer Mode* de 20 años corre sin crashes, con guerras, tratados de paz, evolución tecnológica y desarrollo económico equilibrado.
7. **Extensibilidad verificada:** Un test automático demuestra que cambiar la carpeta de datos carga otro escenario/era sin recompilar Rust, y que una simulación de 250 años (1900–2150) termina sin *overflow* ni degradación de velocidad.
8. **Guardar/Cargar:** El jugador puede guardar en cualquier día y retomar con estado exacto bit a bit (`checksum` idéntico).
