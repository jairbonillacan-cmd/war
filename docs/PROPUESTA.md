# Propuesta Integral: Total Horizon (Devand · Kuro Engine)
## Grand Strategy de Guerra, Política y Desarrollo (MVP México → Mundo 1900–2100+)

> **Ficha Oficial:** **Total Horizon** · Desarrollado por **Devand** · Impulsado por **Kuro Engine** (Rust DOD/SoA + Godot 4 3D/2D).  
> **Filosofía Central:**  
> **"Fácil de jugar y entender, profundo para dominar."**  
> Combinamos el atractivo visual y estratégico del mapa híbrido 3D/2D de **Europa Universalis V** con la adrenalina de la guerra y el desarrollo militar de **Hearts of Iron IV**, eliminando las hojas de cálculo tediosas y la microgestión agotadora.  
> El **MVP** se enfoca en **México** (con toda su riqueza geográfica, política, internacional y de eventos), sobre **Kuro Engine** (Rust + Godot 4), diseñado para escalar al mapa mundial de **1900 a 2100+ (extensible indefinidamente)** sin reescribir código.

---

## 1. Cómo Adaptamos la División de Mapa de Europa Universalis V a México (Sin Hacer un 1:1 Complicado)

### Qué hace EU5 en México (*Tinto Maps #29*)
Europa Universalis V divide el mapa en una jerarquía de 6 niveles (`Localización → Provincia → Área → Región → Subcontinente → Continente`) con tres mecánicas clave:
1. **Localizaciones con 3 capas** (Topografía, Clima, Vegetación).
2. **Zonas Impasables (*Wastelands*) y Corredores (*Corridors*):** Las cordilleras extremas y desiertos duros bloquean el paso; solo los corredores estratégicos permiten cruzarlos, creando cuellos de botella militares naturales.
3. **Capital Provincial con Captura Automática:** Al conquistar la capital de una provincia, las localizaciones vecinas sin fortificación caen automáticamente bajo tu control con el tiempo. **Esto reduce enormemente el micro aburrido en guerra.**

### Nuestra Adaptación Inteligente para México (Limpia, Táctica y Divertida)
No vamos a crear 2,475 municipios ni un mapa 1:1 hipercomplejo. Adoptamos **4 niveles claros** que cualquier jugador entiende en 10 segundos:

```mermaid
flowchart LR
    LOC["~195 Localizaciones Tácticas\n(Combate, Frentes, Fuertes,\nPuertos, Terreno, Corredores)"] --> PROV["32 Estados (Provincias)\n(Construcción, Fábricas,\nRecursos, Capital Estatal)"]
    PROV --> MACRO["8 Macrorregiones\n(Teatros de Guerra, Clima,\nPolítica Regional y Bloques)"]
    MACRO --> NAT["Naciones / Facciones\n(Política Nacional, I+D,\nEjército y Diplomacia)"]
```

- **Administras y construyes en los 32 Estados:** Poner fábricas en Nuevo León, refinerías en Veracruz/Tabasco, universidades en CDMX/Jalisco o puertos en Colima/Sinaloa es **inmediato, intuitivo y visual**.
- **Peleas con estrategia real en ~195 Localizaciones Tácticas (+ ~30 Zonas Marítimas):**
  - Estados grandes/estratégicos tienen 7–11 localizaciones (Chihuahua, Sonora, Coahuila, Veracruz, Jalisco, Oaxaca, Chiapas).
  - Estados compactos tienen 1–4 localizaciones (Tlaxcala, Colima, Aguascalientes, Morelos, CDMX metropolitana).
  - **Zonas Impasables + Corredores estilo EU5:** Partes escarpadas de la **Sierra Madre Occidental**, **Sierra Madre Oriental**, **Sierra Madre del Sur** y el **Desierto de Altar / Bolsón de Mapimí** actúan como barreras naturales con pasos clave (Mazatlán–Durango, Monterrey–Saltillo, Puebla–Veracruz, Istmo de Tehuantepec, Acapulco–Chilpancingo). Si rodeas una zona impasable, adopta tu color en el mapa igual que en EU5.
  - **Regla anti-micro EU5:** Tomar la **Capital Estatal** (si no hay fuertes secundarios) captura progresivamente el resto del estado.

---

## 2. Los 6 Pilares de Juego (Simple de Operar, Adictivo al Jugarlo)

| # | Pilar | Cómo se juega de forma simple y satisfactoria |
| :-: | :--- | :--- |
| **1** | **Guerra y Desarrollo Armamentístico (Protagonista)** | Diseñas tus propias armas (rifles, artillería, tanques, cazas, drones, misiles, buques) con un **Diseñador Simple de 4 ejes** (*Potencia, Protección/Alcance, Movilidad, Costo Industrial*) + módulos especiales desbloqueados por tecnología. Asignas fábricas militares, formas **Cuerpos de Ejército**, trazas frentes en el mapa 3D/2D y ejecutas ofensivas, embolsamientos, ataques aéreos y bloqueos navales. |
| **2** | **Construir y Mejorar el País** | En cada Estado ves sus ranuras claras de construcción: **Fábricas Civiles, Fábricas Militares, Astilleros, Bases Aéreas, Energía/Refinerías, Universidades/I+D, Ferrocarriles/Autopistas, Puertos y Fortificaciones**. Conforme construyes, el mapa 3D de México cobra vida (más desarrollo urbano, trenes, puertos y defensas visibles). |
| **3** | **Políticas y Administración** | **6 políticas nacionales limpias** (Impuestos, Reclutamiento, Movilización Industrial, Inversión I+D, Modelo de Gobierno, Autonomía Estatal), un **Presupuesto con 4 barras** (Ejército, Desarrollo, Ciencia, Bienestar), **5 Bloques de Poder** y **4 Ministros activos**. Decisiones claras con efectos visibles al instante, sin 50 submenús ocultos. |
| **4** | **Desarrollo Tecnológico (1900–2100+)** | **6 ramas tecnológicas** (*Armamento Terrestre, Blindados/Mecanización, Aviación/Drones/Misiles, Armada, Industria/Energía, Ciencia/Cómputo/IA*). Cada tecnología desbloquea algo emocionante y tangible (un nuevo chasis de tanque, radares, drones de combate, reactores modulares, mejoras de armas) y a partir de 2100 ofrece tecnologías de frontera repetibles + soporte de mods para siglos extra. |
| **5** | **Política Internacional (Incluso en MVP México)** | Dos capas simultáneas: **(a) Diplomacia en el mapa** entre facciones/bloques de México (alianzas, pactos, comercio, declaraciones de guerra, conferencias de paz) y **(b) Tablero de Potencias Externas** (*EE.UU., Unión Europea/Europa, Bloque Asiático/Euroasiático, Latinoamérica, ONU/Mercados Globales*) donde negocias **compra/venta de armas y licencias militares, inversión, préstamos, tratados comerciales, sanciones, apoyo militar o crisis fronterizas/marítimas**. Cuando se active el mapa mundial en v1.0, esos actores externos pasan automáticamente a tener territorio en el mapa. |
| **6** | **Todo Tipo de Eventos de México** | Un motor vivo de **8 categorías de eventos** que hacen que México se sienta auténtico y dinámico: *Políticos, Militares/Seguridad, Económicos/Industriales, Megaproyectos, Sociales/Culturales, Desastres Naturales y Clima (sismos, huracanes, sequías), Diplomacia Internacional y Eventos del Futuro (2026–2100+)*. Cada evento ofrece decisiones con consecuencias reales en tu país y en la guerra. |

---

## 3. Escenarios Jugables del MVP (Sobre el Mismo Mapa de México)

Para que disfrutes tanto **administrar y desarrollar México entero** como **librar grandes guerras**, el MVP incluye 4 modos sobre el mismo mapa y motor:

1. **México Fragmentado — Guerra de Bloques (Escenario Estándar de Guerra y Diplomacia):** 8 bloques regionales soberanos (*República del Norte, Altiplano Central, Federación del Pacífico, Bajío Industrial, Golfo Petrolero, República de Yucatán/Sureste, Sierra del Sur, Baja California*) compitiendo por unificar México, comerciando armas con potencias externas y peleando en frentes reales.
2. **México Unido — Soberanía, Desarrollo y Crisis (1900–2100+):** Controlas todo México desde el principio: haces políticas, construyes el país, desarrollas industria militar propia, manejas eventos nacionales, negocias con potencias extranjeras y enfrentas crisis internas, rebeliones, guerras proxy o incursiones/bloqueos extranjeros en fronteras y costas.
3. **Revolución Mexicana (1910–1920):** Escenario histórico enfocado en ferrocarriles, artillería, facciones revolucionarias y reforma política.
4. **32 Estados Libres (Sandbox Total):** Los 32 estados como naciones independientes — la prueba definitiva de guerra, alianzas, velocidad del motor Rust y diversión pura.

---

## 4. Stack Tecnológico Confirmado — Kuro Engine (Devand)

- **Núcleo de Simulación (`crates/kuro-*`):** **100% Rust puro** (Diseño Orientado a Datos / SoA, aritmética determinista `Fx64`, paralelismo con `rayon`, cero dependencias de Godot).
- **Cliente 3D/2D y UI (`client-godot/`):** **Godot 4.6/4.7 (Forward+)** conectado a Rust mediante el puente ultradelgado `gdext` (`KuroBridge`), renderizando el **mapa híbrido 3D ↔ 2D estilo EU5** (heightmap real INEGI/CEM + ID Map + LUT + SDF + `MultiMeshInstance3D`) y toda la UI en nodos `Control`.
- **Datos y Extensibilidad:** Archivos declarativos `.ron` + triggers compilados a bytecode + Luau opcional. **Cero lógica hardcodeada por fecha o por país**, garantizando la transición fluida de **México MVP → Mapa Mundial → 2100+ Infinito**.

---

## 5. Documentos Formales Asociados

- **[PRD.md](PRD.md):** Especificación completa (v2.0) con alcance realista en 3 cortes (`v0.3 → v0.6 → v0.9`), fórmulas de combate/economía/warscore, tabla de los 32 estados/~195 localizaciones, requisitos `FR-01` a `FR-10`, `NFR-01` a `NFR-08` y criterios de aceptación.
- **[PLAN-FASES-Y-TAREAS.md](PLAN-FASES-Y-TAREAS.md):** Plan maestro realista para **1 Dev + IA** dividido en **9 fases (~32 semanas)** y **48 tareas atómicas (`T-01` a `T-48`)** con *Polish Gate* obligatorio para pulir una por una.
- **[adr/README.md](adr/README.md):** Conjunto de **12 Architecture Decision Records (`ADR-001` a `ADR-012`)** que formalizan cada decisión técnica de **Kuro Engine** (stack, SoA/`Fx64`, mapa EU5 México, shaders 3D/2D, guerra/armamento, eventos 2100+, diplomacia externa, IA, concurrencia `KuroBridge`, saves `.kurosave`, UI reactiva y QA/benchmarks).
