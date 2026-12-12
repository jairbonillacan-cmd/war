# 02 — Visión del Juego, Propuestas de Concepto y Línea Temporal 1900–2100+ (Extensible)

> **Nota de decisión oficial:** El nombre oficial elegido para el juego es **Total Horizon** (desarrollado por **Devand** sobre **Kuro Engine**), arrancando con un MVP accesible y enfocado en México antes de escalar al mundo completo 1900–2100+ — ver **[PROPUESTA.md](PROPUESTA.md)** y **[PRD.md](PRD.md)**.

> **Objetivo:** Presentar **3 propuestas concretas de enfoque y alcance** para que puedas elegir qué tipo de juego quieres construir primero, junto con el **diseño maestro de las 6 Eras (1900–2100+)** y el **mecanismo arquitectónico para extender la partida indefinidamente** (2100, 2200, 2500 o universos alternativos) sin que el juego se rompa ni se quede sin contenido.

---

## 1. Tres Propuestas de Concepto (Elige tu Dirección)

Antes de escribir código, la decisión más importante es **el equilibrio entre profundidad operacional militar (estilo HOI4) y profundidad geopolítica/sistémica (estilo EU5)** según el tamaño del equipo y el tipo de fantasía que quieras priorizar.

### Propuesta A (RECOMENDADA): *"Sovereign Century"* — Híbrido Equilibrado HOI4 + EU5
- **Fantasía central:** Dirigir un Estado-nación desde la era de los imperios ferroviarios (1900) hasta el siglo XXII (2100+), viviendo cómo la guerra evoluciona de trincheras y acorazados a blitzkrieg, proxies nucleares, guerra de drones, ciberataques y superioridad orbital — mientras sostienes la estabilidad interna, la economía y tus alianzas.
- **Escala de mapa:** ~10,000 a 14,000 localizaciones terrestres y marítimas (suficiente para frentes tipo HOI4 y control geográfico tipo EU5, pero 2x más liviano que EU5).
- **Guerra:** Frentes operacionales con **Cuerpos / Grupos de Combate** (no micro-divisiones), logística ferroviaria/marítima/energética y dominios desbloqueables por era.
- **Política:** Bloques de Poder internos, Gabinete activo, Control/Proximidad, Organizaciones Internacionales (ONU/OTAN/UE/etc.) y Situaciones Dinámicas.
- **Ideal para:** Un equipo indie pequeño (1–4 personas) con visión de producto comercial serio y desarrollo por hitos claros.

### Propuesta B: *"Escalation Protocol"* — Geopolítica, Guerra Fría/Híbrida y Teatros Operacionales
- **Fantasía central:** Ser el gran estratega en la Sala de Situación (*Situation Room*). Menos microgestión de mover fichas provincia por provincia; más enfoque en **doctrina, presupuestos, diplomacia, bloques de poder, guerra en zona gris, sanciones y campañas militares a nivel de Teatro/Frente**.
- **Escala de mapa:** ~4,000 a 6,000 regiones estratégicas + nodos críticos (capitales, estrechos, hubs industriales, bases).
- **Guerra:** Los combates ocurren en **Teatros y Frentes automatizados por órdenes estratégicas** (objetivo, intensidad, doctrina, prioridad logística, techo de escalada), con visualización en vivo en el mapa de cómo se mueve la línea de frente.
- **Política:** Máxima profundidad en política interna, elecciones/golpes, medios/desinformación, tratados, guerra financiera y espionaje.
- **Ideal para:** **Desarrollador en solitario (*Solo Dev*)** que quiere lanzar un juego increíblemente rápido, profundo y pulido en 12–18 meses sin ahogarse en el balanceo táctico de 15,000 provincias.

### Propuesta C: *"Total Horizon"* — Simulación Sistémica Total (1900–2300+ Tierra + Órbita)
- **Fantasía central:** El simulador definitivo de civilización estatal moderna y futura: combina la granularidad de EU5 (20,000+ localizaciones, demografía detallada), la táctica militar de HOI4 (diseñador completo de armamento y frentes), y una capa **Orbital/Cislunar jugable** desde 1960 en adelante (satélites, estaciones, constelaciones de sensores, defensa antimisiles orbital, minería espacial en el siglo XXII).
- **Escala de mapa:** ~20,000+ localizaciones terrestres + mapa orbital en capas (LEO / MEO / GEO / Cislunar).
- **Ideal para:** Proyecto ambicioso a largo plazo (equipo de 4–10+ personas o desarrollo modular por expansiones donde se empieza con la Propuesta A y se evoluciona hacia C).

### Matriz Comparativa de Propuestas

| Criterio | Propuesta A (*Sovereign Century*) | Propuesta B (*Escalation Protocol*) | Propuesta C (*Total Horizon*) |
| :--- | :---: | :---: | :---: |
| **Sensación HOI4 (Frentes y guerra táctica)** | Alta | Media (nivel Teatro) | Muy Alta |
| **Sensación EU5 (Política, POPs, IOs, Mercados)** | Alta | Muy Alta | Máxima |
| **Rendimiento esperado (Velocidad 5 en año 2100)** | Ultra rápido (<1.5 ms/día) | Instantáneo (<0.5 ms/día) | Muy rápido (~2.5 ms/día) |
| **Viabilidad para 1–2 devs** | Media-Alta (con Vertical Slice) | Muy Alta | Baja (requiere fases/equipo) |
| **Escalabilidad post-2100** | Nativa (modular) | Nativa (modular) | Nativa + Capa Espacial |

> **Recomendación pragmática:** Diseñar la **arquitectura del motor para soportar la Propuesta A (con puertas abiertas a la C)**, pero validar el primer *Vertical Slice* con la simplicidad enfocada de la **Propuesta B**. En arquitectura de software, es fácil escalar datos cuando el motor es SoA; lo que mata proyectos es intentar crear 200 años de contenido a mano desde el mes 1.

---

## 2. Arquitectura Temporal: Las 6 Eras (1900–2100) y la Era Infinita (2100+)

El mayor reto de diseño de un juego de 1900 a 2100+ es que **las reglas de la guerra y la política cambian radicalmente cada 30–50 años**. Un juego donde 2070 se juega exactamente igual que 1914 (solo con "tanques +500% ataque") fracasa.

Nuestra solución es un **Sistema de Paradigmas de Era Dinámicos**: las eras no cambian por una fecha mágica del calendario, sino cuando la **tecnología global, las instituciones y las doctrinas** cruzan umbrales observables (aunque existen escenarios iniciales históricos en 1900, 1936, 1950, 1991, 2026 y 2050).

```mermaid
flowchart LR
    E1["Era I (1900–1918)\nImperios y Trincheras"] --> E2["Era II (1919–1945)\nIdeologías y Guerra Total"]
    E2 --> E3["Era III (1946–1991)\nGuerra Fría y MAD"]
    E3 --> E4["Era IV (1992–2025)\nGlobalización y Zona Gris"]
    E4 --> E5["Era V (2026–2100)\nIA Autónoma, Clima y Órbita"]
    E5 --> E6["Era VI+ (2100–∞)\nHorizonte Extensible / Mods"]
```

### Era I (c. 1900–1918): La Era de los Imperios y el Acero
- **Política:** Monarquías imperiales, colonias con bajo *Control*, redes rígidas de alianzas secretas, ascenso del sindicalismo y nacionalismos.
- **Guerra:** Movilización masiva por ferrocarril, artillería pesada, estancamiento en trincheras, acorazados (*Dreadnoughts*), primeros submarinos y aviación de reconocimiento.
- **Economía:** Carbón, acero, agricultura, expansión ferroviaria, patrón oro.
- **Tensión central:** Sobrevivir a una gran guerra industrial de desgaste sin que colapse el frente interno (revoluciones).

### Era II (c. 1919–1945): Choque de Ideologías y Guerra Total
- **Política:** Crisis financieras globales, radicalización (Democracia Liberal, Comunismo, Fascismo, Autoritarismo), propaganda de masas, primeras organizaciones supranacionales débiles (Sociedad de Naciones).
- **Guerra:** Doctrina de armas combinadas (*Blitzkrieg* / Operación Profunda), tanques, portaaviones, radar, bombardeo estratégico, guerra anfibia, carrera por la fisión nuclear.
- **Economía:** Petróleo, caucho, aluminio, conversión total de industria civil a militar.
- **Tensión central:** Producir y maniobrar más rápido que el enemigo antes de agotar recursos estratégicos y mano de obra.

### Era III (c. 1946–1991): Guerra Fría, Disuasión y Descolonización
- **Política:** Bloques bipolares o multipolares (OTAN, Pacto de Varsovia, Movimiento No Alineado), ONU con veto, colapso de imperios coloniales, golpes de Estado, guerra ideológica y cultural.
- **Guerra:** **Se activa la Escalera Nuclear (MAD)**. Las guerras directas entre superpotencias son existenciales; el combate se traslada a **Guerras Proxy**, contrainsurgencia, aviación a reacción, misiles balísticos/submarinos lanzamisiles (tríada nuclear) y carrera espacial (satélites espía).
- **Economía:** Energía nuclear, petroquímica, electrónica temprana, ayuda externa y bloques comerciales cerrados.
- **Tensión central:** Expandir tu esfera de influencia mediante proxies y tecnología sin cruzar el umbral de aniquilación nuclear.

### Era IV (c. 1992–2025): Hiperglobalización y Guerra Híbrida
- **Política:** Interdependencia financiera global, sanciones económicas como arma estratégica, instituciones multilaterales (UE, OMC, BRICS), guerra informativa/desinformación en redes digitales, polarización interna.
- **Guerra:** **Se activa el Dominio Ciber/Información y Guerra de Precisión.** Munición guiada, drones tácticos/estratégicos, guerra electrónica (EW), contratistas privados, operaciones encubiertas con negación plausible.
- **Economía:** Semiconductores, cadenas de suministro globales frágiles, tierras raras, finanzas digitales, gas/energía.
- **Tensión central:** Armar la interdependencia (sanciones, cadenas de chips, energía) mientras tus ejércitos se adaptan a campos de batalla transparentes (satélites + drones).

### Era V (c. 2026–2100): Era Autónoma, Climática y Orbital
- **Política:** Crisis demográfica (envejecimiento en economías desarrolladas vs. crecimiento en otras), migración y estrés climático/hídrico, gobernanza asistida por IA, alianzas energéticas/tecnológicas, surgimiento de megaciudades y actores corporativos/tecnocráticos con peso de *Estate*.
- **Guerra:** **Se activa el Dominio Orbital y Guerra Autónoma.** Enjambres de drones IA, guerra robótica con menos bajas humanas pero enorme consumo energético y de chips, armas hipersónicas/energía dirigida (láseres anti-dron/anti-misil), armas antisatélite (ASAT) que ciegan a un país entero si pierde su red orbital.
- **Economía:** Energía limpia masiva / reactores modulares / fusión comercial, cómputo de IA como recurso estratégico, robótica industrial (sustituye parcialmente mano de obra escasa), agua dulce y minerales críticos.
- **Tensión central:** Mantener la cohesión social ante la automatización y el cambio climático mientras compites por supremacía computacional, energética y orbital.

### Era VI+ (2100 → ∞): Horizonte Extensible (Juego Infinito y Moddeable)
El usuario especificó que **"se pueda extender más si el usuario quiere"**. Muchos juegos de estrategia mueren al llegar a su fecha final (1948 en HOI4, 1837 en EU5) porque:
- Los árboles de tecnología terminan en un muro.
- Las cifras económicas hacen *overflow* o se disparan al infinito.
- No existen crisis ni eventos nuevos tras la fecha límite.

#### Cómo diseñamos la Extensibilidad Infinita desde la arquitectura:
1. **Sin Fecha de Fin Hardcodeada:** El calendario usa un entero con signo de 64 bits (`Tick(i64)` / años ilimitados). El jugador elige al crear la partida (o cambia en caliente):
   - *Modo Histórico Acotado* (ej. 1900–2100 con pantalla de victoria opcional + botón "Continuar indefinidamente").
   - *Modo Horizonte Abierto* (sin fin).
2. **Tecnologías de Frontera (*Frontier & Repeatable Techs*) + Paquetes de Era Modulares:**
   - A partir de 2100, el juego base incluye una **Capa de Frontera Post-2100** (arcologías, defensa planetaria/orbital profunda, fusión avanzada, geoingeniería, gobernanza post-escasez o federaciones continentales) más tecnologías iterativas con rendimientos decrecientes logarítmicos (evita romper el balance).
   - **Paquetes de Era Plug-and-Play (`EraPack`):** Un usuario o modder puede crear una carpeta `mods/era_2100_2300/` que añade Era VII (Cislunar/Interplanetaria), nuevos recursos, nuevos dominios de combate y nuevas crisis **sin recompilar el motor Rust**.
3. **Estabilidad Matemática a Largo Plazo (Anti-Explosión Numérica):**
   - La economía usa curvas logísticas (capacidad de carga demográfica, costos de mantenimiento de infraestructura creciente, rendimientos decrecientes de eficiencia y desgaste climático/tecnológico) para que en el año 2250 los números sigan siendo legibles y desafiantes, nunca `999,999,999,999`.
4. **Generador de Crisis y Situaciones Emergentes (*Dynamic Crisis Director*):**
   - En lugar de guiones con año fijo, un director sistémico monitorea tensiones reales del mundo (desigualdad extrema, hegemonía unipolar, colapso demográfico, guerra comercial, carrera de IA sin control, proliferación nuclear, fallo orbital/síndrome de Kessler) y **dispara Situaciones Geopolíticas globales orgánicas** tanto en 1975 como en 2180.
5. **Reconfiguración Dinámica de Naciones y Bloques:**
   - Imperios y superestados pueden federarse (ej. Unión Europea federal, Federación Africana, Pacto del Pacífico) o fracturarse por bajo *Control*, manteniendo el mapa políticamente vivo siglos después del inicio.

---

## 3. Escenarios de Inicio (*Bookmarks*) Sugeridos

Para que el juego sea disfrutable sin obligar siempre a jugar 200 años desde 1900, el formato de datos permite cargar **cualquier año histórico (1900–2026) o futuro (2050, 2100)** como punto de partida modular:

1. **1900 — *El Crepúsculo de los Imperios*** (Campaña Completa Clásica).
2. **1936 — *Tormenta Industrial*** (Para fans de HOI4 que quieren entrar directo a la guerra total y seguir hasta 2100+).
3. **1950 — *Telón de Acero*** (Guerra Fría, proxies, descolonización y disuasión nuclear).
4. **2026 — *Mundo Multipolar*** (Era actual: drones, chips, IA, transición energética y tensiones multipolares).
5. **2060 — *Horizonte Autónomo*** (Futuro cercano listo para saltar hacia el siglo XXII).
6. **Sandbox Custom / Generador de Era:** Permite empezar en cualquier fecha moddeada o crear escenarios alternativos.
