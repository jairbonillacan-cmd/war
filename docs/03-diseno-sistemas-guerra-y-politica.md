# 03 — Diseño de Sistemas: Guerra Evolutiva, Política Sistémica y Economía Real

> **Principio rector:** Cada mecánica debe cumplir dos leyes simultáneas:
> 1. **Profundidad estratégica real** (decisiones con consecuencias interconectadas al nivel de HOI4 + EU5).
> 2. **Complejidad computacional acotada** (ninguna mecánica debe crear explosión $O(N^2)$ de entidades en el *late game*).

---

## 1. Sistema Militar: Guerra Multi-Dominio y Evolutiva (1900–2100+)

### 1.1 Solución al *Division Spam*: Cuerpos Operacionales (*Operational Corps*)
En HOI4 el lag y la microgestión explotan porque cada país spamea cientos de divisiones pequeñas. Nuestro diseño reemplaza las micro-divisiones por **Formaciones Operacionales Escalonadas**:

- **Unidad de mapa:** El **Cuerpo Operacional / Fuerza de Tarea** (*Corps / Task Force*), compuesto por **3 a 6 Brigadas/Módulos** internos (ej. *2x Infantería Mecanizada + 1x Blindada + 1x Artillería/Cohetes + 1x Defensa Aérea/Anti-Dron + 1x Logística*).
- **Impacto en diseño y rendimiento:**
  - Una potencia mundial en guerra total controla **15 a 40 Cuerpos** bien diferenciados (en vez de 350 divisiones clonadas).
  - En todo el planeta rara vez superan las **2,000–3,500 formaciones activas simultáneas**, reduciendo el costo de *pathfinding* y combate en **más de 10x** respecto a HOI4 mientras mantiene frentes continuos, bolsas (*encirclements*) y guerra de maniobra.
- **Evolución por era de la misma entidad:**
  - *1900:* Cuerpo de Infantería + Caballería + Artillería de Campaña.
  - *1940:* Cuerpo Panzer / Mecanizado con soporte aéreo cercano (CAS).
  - *1980:* Cuerpo de Armas Combinadas con helicópteros, SAMs y misiles tácticos.
  - *2030+:* Cuerpo Híbrido Humano-Autónomo (menos reclutas humanos, alto consumo de chips/baterías/ancho de banda orbital; vulnerable a guerra electrónica/ciber).

### 1.2 Equipamiento Modular sin *Stockpile Bloat*
En lugar de guardar 400 variantes históricas separadas de "Rifle capturado de Luxemburgo 1938" que destruyen el rendimiento diario:
- Cada país gestiona **Familias de Equipamiento** (~18–25 clases globales extensibles por mods: *Armamento Ligero, Blindados, Artillería/Misiles, Cazas, Drones, Buques Escolta, Capitales/Portaaviones, Sistemas Espaciales, etc.*).
- Dentro de cada familia existen **Generaciones Tecnológicas** (Gen 1 a Gen N) y un **Perfil Doctrinario** (ej. *Blindaje Pesado vs. Movilidad vs. Bajo Costo* ajustado mediante 3–4 parámetros de diseño).
- El equipamiento capturado o viejo se **consolida automáticamente por generación equivalente** (o se recicla en reservas estratégicas / venta a proxies), manteniendo los inventarios en arreglos planos de tamaño fijo por país.

### 1.3 Logística Real, Frentes y Mapa Operacional
Combinamos lo mejor de los frentes de HOI4 con la infraestructura y proximidad de EU5:
- **Red de Suministro (Grafo Vivo):** El suministro fluye desde los **Hubs Industriales y Puertos** a través de **Ferrocarriles, Carreteras, Oleoductos/Redes Eléctricas y Rutas Marítimas** hasta el frente.
- **Consumo Diferenciado por Era:**
  - *1900–1920:* Munición + Alimentos + Carbón (flota).
  - *1920–2025:* Munición + Combustible + Repuestos.
  - *2025–2100+:* Munición/Drones + Energía Eléctrica/Combustible Sintético + Cómputo/Enlace Satelital.
- **Frentes Dinámicos con Dos Modos de Control:**
  1. *Modo Directo (HOI4):* Trazas frentes, puntas de lanza (*spearheads*) y bolsas manualmente.
  2. *Modo Delegado (EU5 / Teatro):* Asignas un General/Estado Mayor al Teatro con una postura (*Defensa Elástica, Ofensiva Relámpago, Guerra de Desgaste, Contrainsurgencia*) y techo de bajas/escalada.

### 1.4 Dominios de Guerra Modulares (Activables por Era)

| Dominio | Desbloqueo típico | Mecánica estratégica central |
| :--- | :--- | :--- |
| **1. Terrestre** | 1900 (Base) | Frentes, atrincheramiento, ruptura, logística, ocupación, insurgencia urbana. |
| **2. Marítimo** | 1900 (Base) | Control de rutas comerciales, bloqueos (asfixian mercados dinámicos), proyección anfibia, submarinos, portaaviones. |
| **3. Aéreo y Misiles** | ~1912 / 1944 | Zonas aéreas, superioridad, interdicción logística, bombardeo industrial, defensa aérea integrada (IADS), misiles crucero/hipersónicos. |
| **4. Nuclear / Disuasión** | ~1945 | **Escalera de Escalada** (ver sección 1.5), tríada nuclear (silos, bombarderos, SSBNs), defensa antimisil. |
| **5. Ciber e Información** | ~1990 | Sabotaje de redes eléctricas/logísticas, robo de I+D, desinformación electoral, cegar radares/drones, guerra electrónica. |
| **6. Orbital / Espacial** | ~1960 (recon) → 2030+ (combate) | Constelaciones ISR (visibilidad total del mapa), comunicaciones militares, ASAT (cegar al enemigo), riesgo de **Síndrome de Kessler** si se abusa de armas cinéticas en órbita. |
| **7+. Dominios Custom** | >2100 / Mods | Registrables por datos/plugins (ej. Cislunar, Defensa Planetaria, Guerra Algorítmica Profunda). |

### 1.5 Solución al Dilema Nuclear: La Escalera de Escalada (*Escalation Ladder*)
Inspirado en la teoría estratégica real (Herman Kahn) y las lecciones de *Terra Invicta*:

```mermaid
stateDiagram-v2
    [*] --> Nivel0: Nivel 0 — Competencia Pacífica
    Nivel0 --> Nivel1: Sanciones / Ciber / Espionaje
    Nivel1 --> Nivel2: Nivel 2 — Zona Gris y Guerras Proxy
    Nivel2 --> Nivel3: Nivel 3 — Conflicto Convencional Limitado
    Nivel3 --> Nivel4: Nivel 4 — Guerra Total Convencional / Nuclear Táctico
    Nivel4 --> Nivel5: Nivel 5 — Intercambio Estratégico (MAD)
```

- **Nivel 0–1 (Paz Armada y Coerción):** Aranceles, sanciones financieras, bloqueos de tecnología, ciberespionaje, influencia política en terceros países.
- **Nivel 2 (Zona Gris y Guerras Proxy):** Financiar insurgencias, enviar armamento y asesores/contratistas con **nivel de atribución** (si te descubren, sube la tensión y habilita represalias), sabotaje encubierto de infraestructura.
- **Nivel 3 (Guerra Convencional Limitada):** Combate directo acotado a un teatro periférico o disputa fronteriza *sin atacar territorio núcleo metropolitano* de una potencia nuclear. Las armas nucleares permanecen bloqueadas por doctrina/disuasión.
- **Nivel 4 (Guerra Total / Umbral Táctico):** Invasión del territorio núcleo o uso de armas nucleares tácticas. Dispara alertas máximas globales, fuga de capitales, colapso de comercio internacional y ventanas de negociación de emergencia.
- **Nivel 5 (Intercambio Estratégico / MAD):** Si ambos bandos poseen capacidad de **Segundo Golpe** (SSBNs / silos endurecidos), lanzar un ataque estratégico desencadena represalia automatizada, destrucción demográfica/industrial masiva, invierno nuclear parcial (impacto global en agricultura) y estatus de paria internacional. **Resultado:** Ninguna IA racional (ni jugador que quiera sobrevivir) pulsa el botón sin estar acorralado, obligando a competir de forma fascinante en los Niveles 1, 2 y 3 — o a buscar tecnologías disruptivas (defensa antimisil orbital, neutralización ciber de silos, superioridad de primer golpe).

---

## 2. Sistema Político: Estado Vivo, Bloques de Poder y Geopolítica (Estilo EU5 Modernizado)

### 2.1 Política Interna: Bloques de Poder (*Power Blocs / Estates*) y Regímenes Modulares
En lugar de elegir entre 4 etiquetas planas (*Democrático / Fascista / Comunista / No Alineado*), cada nación tiene una **Arquitectura Constitucional** (Forma de Estado, Elecciones/Sucesión, Libertad de Prensa, Modelo Económico, Autonomía Regional) y **6 a 8 Bloques de Poder Internos** cuya influencia nace directamente de los **POPs** y la **Economía**:

1. **Fuerzas Armadas / Complejo Militar:** Crecen con presupuesto de defensa y guerras; exigen doctrina y equipamiento; si están muy insatisfechos y poderosos pueden intentar golpes de Estado.
2. **Industria y Capital Financiero:** Crecen con manufactura/banca; impulsan libre comercio o proteccionismo según competitividad.
3. **Trabajadores y Sindicatos:** Crecen con industrialización; exigen salarios, bienestar social y derechos laborales; fuente de huelgas o revoluciones.
4. **Agrarios / Élites Territoriales:** Muy fuertes en 1900; pierden peso con urbanización salvo en economías primarias.
5. **Burocracia / Estado Profundo:** Determina capacidad administrativa y resistencia a reformas bruscas.
6. **Academia / Sector Tecnológico (y desde ~2035: Consorcios de IA):** Clave en I+D, semiconductores, transición energética y gobernanza algorítmica.
7. **Movimientos Identitarios / Regionales / Religiosos:** Dinámicos según cultura/región; impulsan cohesión nacional o separatismo si el *Control* es bajo.

### 2.2 El Gabinete Activo (*Active Cabinet*, inspirado en EU5)
Tu gobierno cuenta con **3 a 8 espacios de Ministerio/Gabinete** (Defensa, Exteriores, Economía, Inteligencia, Interior, Ciencia/Tecnología, Energía/Clima).
- Cada ministro es un personaje ligero (atributos, lealtad a un Bloque de Poder, rasgo único — sin simular árboles genealógicos de 50,000 cortesanos tipo CK3 que queman CPU).
- Puedes asignarles **Directivas Activas** en el mapa o a nivel nacional: *Aumentar Control en región rebelde, Negociar tratado comercial, Dirigir operación encubierta en país X, Acelerar transición energética, Contener inflación, Purgar corrupción*.

### 2.3 Control, Proximidad y Legitimidad (Herencia directa de EU5)
Cada localización tiene un valor de **Control Estatal (0%–100%)**:
- En 1900 depende de distancia física, ferrocarriles, puertos y guarniciones → **explica por qué mantener un imperio colonial es caro y vulnerable a rebeliones**.
- En 2000–2100 depende además de **conectividad digital, infraestructura energética y legitimidad política** → un ciberataque o corte de energía masivo puede desplomar el *Control* de una megaciudad en días.
- Conquistar una región con cultura hostil da muy poco control inicial: requiere inversión, administración o crear un **Estado Satélite / Autonomía**.

### 2.4 Organizaciones Internacionales (*IOs*) y Bloques Supranacionales
Adoptando y ampliando el sistema de *International Organizations* de EU5:
- Toda organización internacional es una **entidad de datos configurable** con: *Miembros, Líderes/Consejo con Veto, Carta de Reglas (Defensa Mutua, Mercado Común, Moneda Única, Control de Armas, Sanciones Conjuntas), Nivel de Integración y Cohesión*.
- **Ejemplos históricos y emergentes:**
  - *1900–1945:* Triple Alianza, Entente, Sociedad de Naciones, Eje, Aliados.
  - *1946–2025:* ONU (Consejo de Seguridad con veto), OTAN, Pacto de Varsovia, Unión Europea (capaz de evolucionar hacia Federación o fracturarse), OPEP, BRICS+, ASEAN.
  - *2026–2100+:* Pactos de Gobernanza de IA, Alianzas Energéticas/Orbitales, Federaciones Continentales creadas dinámicamente por el jugador o la IA.

### 2.5 Situaciones Dinámicas (El reemplazo superior a los *Focus Trees*)
En vez de árboles de botones rígidos que se acaban en 1945, el motor usa **Situaciones Sistémicas** (al estilo EU5) + **Agendas Nacionales**:
- **Una Situación** se activa cuando el estado del mundo cumple condiciones reales (ej. *"Crisis de Deuda Soberana"*, *"Carrera Armamentística Naval"*, *"Descolonización Acelerada"*, *"Escalada de Misiles"*, *"Guerra de Semiconductores"*, *"Crisis Hídrica Regional"*, *"Síndrome de Kessler Orbital"*).
- Involucra a varios países a la vez con una interfaz compartida de barra de progreso, decisiones diplomáticas/militares y desenlaces múltiples.
- **Resultado:** Funciona tanto para recrear la Crisis de Julio de 1914 o la Crisis de los Misiles de 1962 como para generar una Crisis Energético-Orbital completamente orgánica en el año 2135.

---

## 3. Demografía y Economía: Profundidad Real con Presupuesto de CPU Acotado

### 3.1 POPs por Cohortes Agregadas (Anti-Explosión de Victoria 3 / EU5)
El error de rendimiento de *Victoria 3* y los picos de EU5 ocurre cuando una provincia tiene 80 micro-grupos POP distintos (ej. 12 personas de cultura X, religión Y, profesión Z).
- **Nuestra regla arquitectónica:** Cada localización almacena una **tabla compacta de Cohortes Agregadas** (máximo **8–12 cohortes por localización**).
- Cada cohorte se define por `(Estrato Social: 5 tipos) × (Grupo Identitario principal o "Minoría integrada")` con atributos numéricos continuos: `población`, `edad_media/tasa_crecimiento`, `educación`, `riqueza`, `radicalismo`.
- **Matemática:** 12,000 localizaciones × ~10 cohortes = **~120,000 cohortes globales** (vs. >1,000,000+ en Vic3/EU5). En formato SoA en Rust, actualizar TODA la demografía mundial mensual toma **< 0.4 milisegundos**.

### 3.2 Mercados Dinámicos y Recursos Estratégicos Evolutivos
Adoptamos los **Mercados Dinámicos** de EU5, pero con un conjunto limpio y altamente estratégico de **~20–24 bienes clave** (en lugar de 80 bienes triviales) cuya relevancia cambia según la era:

| Categoría | Bienes (extensibles por datos/mods) | Era de máximo protagonismo |
| :--- | :--- | :--- |
| **Básicos / Vida** | Alimentos, Agua/Fertilizantes, Bienes de Consumo | Todas (Agua crítica en Era V+) |
| **Industria Pesada** | Carbón, Hierro/Acero, Químicos, Cemento/Construcción | Eras I–III (base permanente) |
| **Energía** | Petróleo/Gas, Uranio/Fisión, Energía Renovable/Red, Fusión (Era V+) | Era II → Era VI+ |
| **Alta Tecnología** | Electrónica/Semiconductores, Tierras Raras, Robótica/IA (Cómputo) | Eras IV–VI+ |
| **Militar / Espacial** | Munición/Explosivos, Sistemas Terrestres, Navales, Aeroespaciales/Drones, Capacidad de Lanzamiento Orbital | Progresivo por Era |

### 3.3 Guerra Económica y Financiera
- **Sanciones y Embargos Dirigidos:** Bloquean acceso a bienes críticos (chips, petróleo, finanzas) dentro de tu mercado o el de tu Organización Internacional.
- **Moneda de Reserva y Deuda Soberana:** Emitir deuda financia guerras, pero si pierdes confianza financiera o sufres bloqueo marítimo, los intereses disparan la inflación y enfurecen a los Bloques de Poder.
- **Cadenas de Suministro Reales:** Si dependes de semiconductores importados de un rival y estalla una guerra, tu producción de drones y misiles guiados cae en picada hasta que construyas industria nacional o consigas proveedores alternativos.

---

## 4. Automatización Nativa y Anti-Fatiga (Lección Clave de EU5)

Un juego de 200+ años debe permitirte hacer zoom en lo que amas y delegar el resto sin perder agencia:
- **Políticas de Delegación por Sector:** Puedes activar/desactivar gestión asistida en:
  1. *Construcción civil y equilibrio energético* (con presupuesto máximo y prioridad: Crecimiento / Militar / Verde).
  2. *Comercio y aranceles tácticos* (manteniendo tus embargos manuales bloqueados).
  3. *Teatros militares secundarios* (defensa de fronteras pasivas, patrulla antisubmarina, contrainsurgencia).
  4. *Mantenimiento de infraestructura y mejora generacional de equipamiento*.
- Todo lo automatizado utiliza la **misma IA transparente y determinista** del motor, con explicaciones claras ("El Ministerio de Economía construyó 2 plantas de semiconductores en Bavaria por déficit del 18%").
