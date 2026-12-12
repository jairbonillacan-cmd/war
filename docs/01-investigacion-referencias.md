# 01 — Investigación de Referencias y Autopsia Técnica (HOI4, EU5 y GSG Modernos)

> **Propósito de este documento:** Analizar a fondo las referencias solicitadas (**Hearts of Iron IV** y **Europa Universalis V**), junto con referentes clave del género moderno y de optimización (*Victoria 3*, *Project Alice*, *Millennium Dawn*, *Terra Invicta* y *Supreme Ruler*), para extraer **qué mecánicas adoptar**, **qué fallos de diseño evitar** al cubrir 1900–2100+, y **qué causas técnicas producen el infame *late-game lag*** en los motores tradicionales.

---

## 1. Análisis de Referencia #1: Hearts of Iron IV (HOI4)

**Motor:** Clausewitz Engine (C++, arquitectura heredada altamente dependiente de un solo hilo principal en el *tick* de simulación).  
**Ventana temporal diseñada:** ~12 años (1936–1948), centrada casi exclusivamente en **Guerra Total Industrial**.

### Qué hace brillantemente bien (qué heredar)
1. **Frentes Operacionales y Guerra de Maniobra:** Los planes de batalla, líneas de frente, embolsamientos (*encirclements*) y el *planning bonus* hacen que dirigir campañas continentales sea tácticamente adictivo y legible.
2. **Producción Industrial y Logística Física:** Las armas no aparecen por arte de magia por pagar "oro". Se fabrican en líneas con eficiencia acumulativa, consumen recursos estratégicos reales (acero, petróleo, caucho, tungsteno) y viajan por ferrocarril, hubs de suministro y convoyes marítimos.
3. **Guerra Combinada por Dominios:** Interacción real entre tierra, superioridad aérea/CAS y control naval/convoyes.
4. **Diseño Modular de Fuerzas:** Plantillas de divisiones y diseñadores de equipamiento (tanques, aviones, barcos) que dan identidad doctrinaria a cada país.

### Dónde falla para un juego de 1900 a 2100+ (qué evitar)
1. **Árboles de Enfoque (*Focus Trees*) rígidos:** Funcionan para 10 años de guion histórico, pero colapsan en un horizonte de 200+ años. Requieren miles de nodos escritos a mano, rompen la coherencia cuando ocurre historia alternativa y se quedan sin contenido tras 15–20 años.
2. **Solo entiende "Paz" o "Guerra Total":** En HOI4 la paz es solo la sala de espera para la guerra. Al intentar llevarlo al siglo XXI (como hace el mod *Millennium Dawn*), el juego se vuelve lento y artificial porque no tiene sistemas nativos de **disuasión nuclear escalonada**, **guerra en zona gris/proxies**, **guerra financiera/sanciones**, ni **política interna viva**.
3. **Microgestión explosiva en escala larga:** Manejar 400 divisiones individuales + 50 variantes de tanques obsoletos + 200 alas aéreas durante 200 años provoca fatiga extrema al jugador y colapsa la CPU.

### Autopsia del *Late-Game Lag* en HOI4
El estancamiento de HOI4 a partir de 1942–1944 no es un problema gráfico; es una **tormenta perfecta de arquitectura de CPU y memoria**:

| Causa raíz en HOI4 | Qué pasa internamente | Consecuencia |
| :--- | :--- | :--- |
| **Cuello de botella mono-hilo** | El bucle principal de *tick* horario/diario ejecuta combate, logística, frentes e IA de forma secuencial para mantener determinismo. | Una CPU de 16 núcleos rinde casi igual que una de 4; todo depende del IPC de un solo núcleo y la caché L3 (ej. procesadores X3D). |
| **Explosión de entidades (*Division Spam*)** | Países menores y mayores entrenan miles de divisiones innecesarias (>10,000 batallones activos). | El pathfinding, las comprobaciones horarias de combate, desgaste y suministro crecen superlinealmente. |
| **Fragmentación de inventarios (*Stockpile Bloat*)** | Miles de variantes de equipamiento propio y capturado/prestado (*Lend-Lease*) acumuladas en arreglos dispersos. | Bucle diario recorriendo millones de registros fragmentados para mantenimiento y refuerzo. |
| **Evaluación diaria de IA y scripts** | Triggers interpretados de focos, decisiones, diplomacia $O(N^2)$ entre facciones y reevaluación constante de frentes. | Spikes diarios severos que convierten Velocidad 5 en Velocidad 2. |

---

## 2. Análisis de Referencia #2: Europa Universalis V (EU5 / *Project Caesar*)

**Lanzamiento:** Noviembre de 2025 (Paradox Tinto, dirección de Johan Andersson; con iteraciones de optimización 1.2 durante 2026).  
**Motor:** Clausewitz + Jomini (con mejoras de paralelización, pero aún bajo arquitectura híbrida pesada).  
**Ventana temporal diseñada:** 500 años (1337–1837), transición de feudalismo a estados modernos.

### Qué hace brillantemente bien (qué heredar)
1. **Granularidad Territorial (*Locations*):** Más de 27,000 localizaciones con tres capas físicas (*Clima, Topografía, Vegetación*), pasillos estratégicos, zonas impasables y corrientes/presencia marítima. La geografía dicta la estrategia real.
2. **Población Real (*POPs*):** El poder de una nación no viene de botones mágicos ("subir desarrollo con maná"). Los POPs dictan impuestos, reclutamiento, consumo y producción; una guerra sangrienta vacía fábricas y campos, generando consecuencias generacionales reales.
3. **Control y Proximidad:** El gobierno central no ejerce el 100% de poder en todo su territorio. El control decae con la distancia, el terreno y la falta de infraestructura/conectividad desde la capital o nodos administrativos. **Esto destruye el *snowballing* irrealista** donde conquistar medio mundo te hace infinitamente más fuerte al instante.
4. **Mercados Dinámicos:** En lugar de rutas comerciales fijas, las regiones gravitan hacia polos económicos según atracción de mercado, oferta, demanda real de bienes y acceso logístico. Permite guerra comercial y embargos orgánicos.
5. **Política Interna Sistémica (*Estates* + *Cabinet*):** Grupos de poder reales que negocian privilegios, impuestos y leyes, combinados con un **Gabinete activo** de ministros ejecutando acciones continuas (estabilización, asimilación, reformas, inteligencia).
6. **Organizaciones Internacionales (*IOs*) y *Situations*:** Marcos dinámicos reutilizables (como el SIR en EU5) que modelan bloques políticos con reformas, votaciones y crisis vivas. **Esto es oro puro para modelar ONU, OTAN, UE, Pacto de Varsovia, BRICS y alianzas creadas por el jugador en 1900–2100+.**
7. **Automatización Nativa para el Jugador:** EU5 reconoció que tanta profundidad abruma si el jugador debe microgestionarlo todo, e integró delegación controlada por políticas a la IA en comercio, frentes y gestión interna.

### Qué problemas demostró EU5 (qué debemos superar técnicamente)
1. **Aun con Jomini mejorado, sufre *tick lag* tardío:** Simular cientos de miles de grupos POP individuales fragmentados por micro-culturas/religiones en 27,000 localizaciones sigue estresando el ancho de banda de memoria y la CPU en siglos avanzados.
2. **Sobrecarga de UI (*Menu Fatigue*):** La interconexión extrema de pantallas sin jerarquía visual clara crea una curva de aprendizaje muy empinada.
3. **Combate pensado para eras pre-modernas:** Su sistema de levas/regulares y asedios no sirve tal cual para guerra mecanizada, frentes continuos, guerra aérea, drones ni disuasión nuclear.

---

## 3. Referencias Adicionales Clave (Siglo XX–XXII y Optimización)

### A. *Millennium Dawn* (Mod de HOI4) y *Supreme Ruler*
- **Lección:** Meter el mundo moderno (deuda, PIB, influencia, ciberataques, armas nucleares) a la fuerza en un motor de Segunda Guerra Mundial genera un lag insoportable y una IA incapaz de entender el conflicto no cinético. La guerra económica, diplomática e híbrida **debe ser ciudadana de primera clase en el núcleo del motor**, no un parche de scripts encima.

### B. *Terra Invicta* (Pavonis Interactive)
- **Lección:** Demostró cómo hacer divertida la geopolítica moderna y futura **sin que "pintar el mapa" sea el único objetivo**: escalada controlada en zona gris, influencia política interna, carreras tecnológicas con impacto civil/militar, y transición orgánica de la geopolítica terrestre al **dominio orbital/espacial**.
- **Qué evitar de Terra Invicta:** La microgestión excesiva de agentes individuales cada quince días que se vuelve repetitiva tras 30 horas. Nosotros preferimos **operaciones estratégicas de agencia/gabinete por presupuesto y objetivo** (como el Gabinete de EU5 + operaciones encubiertas automatizables).

### C. *Project Alice* (Reimplementación Open-Source de Victoria 2)
- **Lección de Ingeniería Suprema:** Demostró que un Grand Strategy de economía y población masiva puede correr **órdenes de magnitud más rápido** (años enteros en segundos) cuando se abandona la Programación Orientada a Objetos clásica (*pointer chasing* en el heap) y se adopta **Diseño Orientado a Datos (DOD)** con arreglos **Structure of Arrays (SoA)** contiguos en memoria, **vectorización SIMD** y **procesamiento por fases paralelas**.

---

## 4. Síntesis: La Fórmula Ganadora para Nuestro Juego (1900–2100+)

```mermaid
flowchart LR
    HOI4["HOI4\nFrentes, Logística,\nProducción, Guerra Combinada"] --> CORE["NUESTRO JUEGO\n1900–2100+ Extensible"]
    EU5["EU5\nPOPs, Control/Proximidad,\nMercados, Gabinete, IOs,\nSituaciones, Automatización"] --> CORE
    TI["Terra Invicta / Guerra Fría\nEscalation Ladder Nuclear,\nZona Gris/Proxies, Órbita"] --> CORE
    ALICE["Project Alice / Rust DOD\nSoA, SIMD, Multi-Hilo Determinista,\nCero Late-Game Lag"] --> CORE
```

### Los 6 Mandamientos Derivados de la Investigación

1. **Simulación orientada a datos (SoA en Rust) desde el día 1:** Ningún objeto disperso en el heap en bucles calientes. La CPU debe procesar arreglos planos contiguos en paralelo con determinismo bit a bit.
2. **Escala militar inteligente (Anti-*Division Spam*):** Operar a nivel de **Cuerpos / Brigadas Operacionales / Fuerzas de Tarea** escalables por era (máximo ~2,500–3,500 formaciones activas en todo el planeta) en vez de 15,000 micro-divisiones.
3. **Política y conflictos sistémicos (Anti-*Focus Trees* rígidos):** Sustituir árboles guionizados lineales por **Situaciones Dinámicas + Organizaciones Internacionales + Agendas de Bloques de Poder**, permitiendo partidas coherentes tanto en 1914 como en 2085 o 2250.
4. **Guerra Evolutiva Multi-Dominio:** El motor no asume "guerra de 1940" ni "guerra de 2050". Cada dominio (Tierra, Mar, Aire, Nuclear, Ciber/Info, Orbital y dominios custom post-2100) es un **módulo de reglas activable por tecnología/era**.
5. **Escalera de Escalada (*Escalation Ladder*) para el dilema nuclear:** Evitar el "Game Over instantáneo" y el "nuke sin consecuencias". La disuasión nuclear redefine las reglas del conflicto hacia proxies, guerra limitada, sanciones y superioridad tecnológica/anti-misil.
6. **UI de alta densidad pero legible + Automatización nativa:** Un GSG es 80% interfaz; la tecnología elegida debe permitir tablas, mapas y alertas claras, y permitir delegar sectores a la IA sin perder control estratégico.
