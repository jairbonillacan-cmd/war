# 08 — Plan Operativo de Sprints MVP: Total Horizon — México (Devand · Kuro Engine)

> **Nota de actualización (Línea Base Oficial v2.0):** El juego oficial es **Total Horizon**, desarrollado por **Devand** sobre **Kuro Engine** (`crates/kuro-*` + `KuroBridge` en Godot 4). Las especificaciones definitivas del MVP (~195 localizaciones en los 32 estados, fórmulas de guerra/economía, 8 categorías de eventos, 5 actores internacionales), los **12 ADRs** y el **cronograma realista de 9 fases / 48 tareas pulibles** están formalizados en **[PROPUESTA.md](PROPUESTA.md)**, **[PRD.md](PRD.md)**, **[PLAN-FASES-Y-TAREAS.md](PLAN-FASES-Y-TAREAS.md)** y **[docs/adr/README.md](adr/README.md)**. El plan original de 12 semanas abajo se conserva solo como referencia histórica y fue reemplazado por el plan realista de 32 semanas.

> **Decisión estratégica confirmada:**  
> En lugar de intentar abarcar el planeta entero desde el día 1, el **MVP se enfocará exclusivamente en México**, con **administración del país, política interna/diplomacia y protagonismo absoluto en la guerra**, construido desde el primer momento con la arquitectura escalable que luego permitirá cambiar `data/maps/mexico/` por `data/maps/world/` sin reescribir el motor.

---

## 1. Veredicto del Stack para "1 Persona + IA + Máxima Velocidad + UI Densa + Mapa 3D/2D tipo EU5"

Evaluando tus restricciones exactas (**trabajas solo apoyándote en IA**, necesitas **velocidad/optimización de motor**, **excelente UI** y un **mapa híbrido 3D/2D estilo Europa Universalis V**):

### El Ganador Absoluto (Kuro Engine): **Núcleo Rust Puro (`kuro-core` SoA/DOD) + Godot 4.6/4.7 (Forward+ 3D/2D + `Control` UI vía `gdext`)**

| Requisito tuyo | Por qué **Rust Core + Godot 4** gana | Por qué **NO Bevy 0.20** ni **Custom `wgpu`** en este caso |
| :--- | :--- | :--- |
| **Máxima optimización y velocidad** | 100% de la simulación (combate, logística, POPs, economía, IA, pathfinding) corre en **Rust nativo compilado** con SoA + `rayon` + punto fijo `Fx64`. Cero GDScript en la simulación. | Misma velocidad de simulación en Rust, pero sin ventaja real sobre `sim-core` desacoplado. |
| **Mapa 3D/2D estilo EU5** | Godot 4 (Vulkan / D3D12) ya trae iluminación PBR, sombras, agua 3D, `PlaneMesh` con *heightmap displacement*, `MultiMeshInstance3D` para miles de tropas y transición fluida de cámara 3D → mapa plano 2D. | En `wgpu` custom tardarías 4–6 meses solo creando cámara, sombras, PBR, texto y agua antes de tener juego. |
| **UI densa de Grand Strategy** | Godot `Control` (Tablas, `Tree`, `ScrollContainer`, `TabContainer`, tooltips, temas escalables a 4K) + Editor Visual. | En Bevy 0.20 construir 25+ ventanas con tablas ordenables, gráficas y tooltips anidados solo con código toma 3x–4x más tiempo. |
| **Trabajar solo con IA (Factor clave)** | **Superpoder doble:** (1) En Rust puro la IA brilla porque `cargo check` y `cargo test` detectan errores al instante; (2) Godot guarda escenas `.tscn`, recursos `.tres`, scripts `.gd` y shaders `.gdshader` en **texto plano legible por IA**, y tú ajustas la estética visualmente en el editor. | Bevy cambia API cada pocos meses (0.14→0.20): las IAs mezclan sintaxis de versiones distintas y al no haber editor visual, ajustar luces 3D y UI por ensayo-error con recompilación es muy lento para 1 persona. |

### Regla de Oro de Integración (Para que la IA nunca se enrede con FFI)
Mantén la frontera `gdext` (**Rust ↔ Godot**) **ultra delgada** en una sola clase `KuroBridge`:
1. **Godot → Rust (Comandos simples):** `push_command(cmd_json_o_enum)` y `advance_simulation(days)` (corre en hilo secundario para nunca congelar FPS).
2. **Rust → Godot (Datos compactos en bloque):**
   - `get_map_lut_bytes() -> PackedByteArray`: ~2 KB en el MVP de México (~64 KB en el mapa mundial) para actualizar colores/modos de mapa en el shader GPU.
   - `get_units_render_buffer() -> PackedFloat32Array`: posiciones `(x, z)`, rotación, facción y estado de cada Cuerpo para actualizar `MultiMeshInstance3D` de un golpe.
   - `get_ui_snapshot(view_id) -> Dictionary / JSON`: solo los datos del panel que el jugador tiene abierto en ese frame.

> **Ventaja extra:** Como `sim-core` no depende de Godot, si en el futuro creces a un equipo grande y quisieras otro cliente gráfico, tu motor completo de simulación e IA se reutiliza al 100%.

---

## 2. Cómo Lograr el Mapa Híbrido 3D ↔ 2D Estilo EU5 en Godot 4

El efecto icónico de *Europa Universalis V* / *Imperator* / *Victoria 3* (terreno 3D vivo con montañas y mar al acercarte que se aplana suavemente en un mapa político/cartográfico nítido al alejarte) es muy limpio y rápido de implementar en Godot 4:

```mermaid
flowchart LR
    CAM["Altura de Cámara\n(zoom_progress: 0.0 → 1.0)"] --> VS["Vertex Shader Terreno\nDesplaza VERTEX.y por Heightmap\nmultiplicado por (1 - zoom_progress)"]
    ID["Textura IDs de México\n(R16UI Nearest, ~400 regiones)"] --> FS["Fragment Shader Híbrido"]
    LUT["LUT Dinámica desde Rust\n(Colores / Modos de Mapa)"] --> FS
    SDF["SDF de Fronteras\n(Bordes limpios a cualquier zoom)"] --> FS
    VS --> FS
    FS --> OUT["Zoom Cerca: Terreno 3D Real + Agua + Sombras\nZoom Lejos: Mapa Político 2D Cartográfico"]
```

### Piezas técnicas exactas en Godot 4
1. **Terreno 3D con Relieve Real de México:**
   - Un `MeshInstance3D` (`PlaneMesh` subdividido o malla con LOD/Clipmap) deformado en GPU por el **Heightmap real de México** (Sierra Madre Occidental, Sierra Madre Oriental, Eje Neovolcánico, Valle de México, Península de Yucatán plana).
   - Parámetro `zoom_progress` (`0.0` = vista táctica 3D inclinada; `1.0` = vista estratégica 2D plana): el *vertex shader* multiplica la altura por `(1.0 - zoom_progress)` y el *fragment shader* mezcla suavemente las texturas de terreno/relieve/sombras con una textura cartográfica limpia + color político de la LUT.
2. **Agua y Costas:**
   - Plano de mar a `Y = 0` con shader de olas/espuma costera en vista 3D que se funde a azul cartográfico con rutas navales al hacer zoom out.
3. **Fronteras y Modos de Mapa Instantáneos:**
   - Textura `R16UI` (`Nearest`) con el ID de cada una de las ~400 localizaciones de México + **LUT dinámica** escrita por Rust + **SDF de fronteras** (distingue frontera internacional/facción gruesa, frontera estatal media y límite de localización fino).
   - Al pulsar teclas `1–6` cambias instantáneamente de modo de mapa (Político, Terreno, Control, Suministro, Población, Recursos) actualizando solo unos pocos kilobytes de la LUT.
4. **Unidades 3D + Símbolos Tácticos 2D (`MultiMeshInstance3D`):**
   - De cerca: modelos 3D estilizados (infantería/vehículos/artillería/barcos/aviones) apoyados sobre la altura real del terreno, en 1–3 *draw calls* usando `MultiMeshInstance3D`.
   - De lejos: se ocultan los modelos 3D y aparecen fichas/símbolos OTAN nítidos y flechas de frente de batalla estilo HOI4.

---

## 3. Diseño del MVP: México en Guerra (Política + Administración + Guerra)

### 3.1 Escala Geográfica del Mapa de México (Datos Reales y Gratuitos)
- **Fuentes oficiales gratuitas (INEGI):**
  - **Marco Geoestadístico del INEGI** (Shapefiles `.shp` gratuitos de estados y municipios → convertidos a GeoJSON).
  - **CEM (Continuo de Elevaciones Mexicano) / SRTM** (`.tif` gratuitos para el heightmap 3D y cálculo automático de pendiente/montaña).
- **Granularidad ideal del MVP:**
  - México tiene ~2,475 municipios (demasiados y muy irregulares en Oaxaca/CDMX para un frente de guerra cómodo).
  - Nuestro `tools/map-compiler` agrupa los municipios respetando los **32 estados** para producir **~350 a 450 localizaciones tácticas** bien balanceadas + **~45 zonas marítimas** (Golfo de México, Mar Caribe, Pacífico, Mar de Cortés).
  - **Geografía militar fascinante:**
    - Cuellos de botella reales: *Istmo de Tehuantepec*, *Sierras Madres* (pocos pasos aptos para blindados), *Altiplano Central*, *Puertos estratégicos* (Veracruz, Manzanillo, Lázaro Cárdenas, Altamira, Mazatlán, Progreso), *corredores ferroviarios/carreteros* norte-sur y polos industriales/energéticos (CDMX/Edomex, Monterrey, Guadalajara, Bajío, Tabasco/Campeche).

### 3.2 ¿Cómo hay Guerras si el Mapa es Solo México? — 3 Escenarios Listos para el MVP
Como el motor es 100% data-driven, el **mismo mapa de México** soporta distintos escenarios jugables desde el MVP:

1. **Escenario MVP Principal (Recomendado): *"México Fragmentado — Guerra de Bloques"* (Sandbox 1900 / 1940 / 2030+)**
   - México dividido en **8–12 repúblicas/bloques regionales** (ej. *República del Norte*, *Altiplano Federal*, *Federación del Pacífico*, *Pacto del Bajío*, *República de Yucatán/Sureste*, *Golfo Petrolero*, *Baja California*, etc.) — o modo caos con los **32 Estados independientes**.
   - **Por qué es perfecto para el MVP:** Desde el minuto 1 pruebas **diplomacia multipolar, alianzas, guerras simultáneas en múltiples frentes, bloqueos marítimos, lucha por petróleo/acero/industria, unificación nacional y la evolución de eras 1900→2100+**.
2. **Escenario Histórico Alternativo: *"Revolución Mexicana (1910–1920)"***
   - Gobierno Federal vs. División del Norte (Villa), Ejército Libertador del Sur (Zapata), Constitucionalistas (Carranza) y facciones estatales.
   - Prueba maravillosamente ferrocarriles, artillería, logística, guerra de guerrillas y política interna.
3. **Escenario Moderno: *"Crisis Federal 2030"***
   - Prueba *Control y Proximidad* estilo EU5, guerra híbrida, drones, defensa aérea, logística energética y administración moderna.

### 3.3 Alcance Estricto del MVP v0.1 (Qué SÍ Entra vs. Qué Queda para Después)

#### SÍ ENTRA EN EL MVP v0.1 (Completo, Divertido y Sólido)
- **Guerra (Protagonista — 60% del gameplay):**
  - **Cuerpos Operacionales** con diseño modular de 3–5 Brigadas (Infantería, Montaña, Blindada/Mecanizada, Artillería, Antiaérea/Drones).
  - **Frentes y Órdenes:** Movimiento directo por localización + dibujo simple de líneas de frente y ataques coordinados; bonificaciones de atrincheramiento, terreno (montaña/selva/río/urbano), flanqueo y **embolsamientos** (cortar suministro destruye organización).
  - **Logística Física:** Suministro fluyendo desde la capital y **Hubs Logísticos / Puertos** por ferrocarriles y carreteras; cortar una línea férrea paraliza la ofensiva enemiga.
  - **Producción Militar:** Fábricas militares asignadas a producir 5 familias base (*Armamento Ligero, Artillería/Munición, Blindados, Aviación/Drones, Buques Costeros*).
  - **Soporte Aéreo y Naval Básico:** Superioridad aérea / apoyo cercano (CAS) por región y bloqueo/desembarco anfibio en costas del Golfo y Pacífico.
- **Política y Administración del País (25% del gameplay):**
  - **Control y Proximidad (estilo EU5):** Las regiones lejanas o recién conquistadas producen menos impuestos/reclutas hasta integrarlas y conectar infraestructura.
  - **5 Bloques de Poder internos:** *Fuerzas Armadas, Industria, Trabajadores, Regiones/Gobernadores, Burocracia* (satisfacción + influencia; si colapsa, huelgas o rebeliones).
  - **Gabinete (4 Ministros):** Defensa, Economía, Interior, Exteriores con acciones activas sobre el mapa o el país.
  - **Leyes clave (4 ejes):** Impuestos, Reclutamiento, Movilización Industrial, Autonomía Regional.
  - **Diplomacia esencial:** Relaciones, Alianzas, Pacto de No Agresión, Acceso Militar, Declaración de Guerra, **Conferencia de Paz** (anexar estados, crear estado satélite, reparaciones).
- **Economía, Población y Tecnología (15% del gameplay):**
  - **POPs en Cohortes agregadas** (~3,500 cohortes en México → microsegundos en Rust) que generan impuestos y *manpower*.
  - **6 Recursos Estratégicos:** Alimentos, Acero/Minerales, Petróleo/Energía, Manufactura/Tecnología, Presupuesto (Dinero), Munición/Equipamiento.
  - **Árbol Tecnológico Data-Driven (`.ron`):** 3 niveles generacionales en el MVP (ej. *Era Temprana → Era Mecanizada → Era Moderna/Drones*) para demostrar desde v0.1 que el motor evoluciona por datos y está listo para 1900–2100+.
- **IA en Rust:**
  - Administra economía, construye fábricas/ferrocarriles, entrena Cuerpos, defiende sus fronteras, aprovecha brechas, forma alianzas y firma paz si está derrotada.

#### NO ENTRA EN EL MVP v0.1 (Se enchufa en v0.2+ sobre la misma arquitectura)
- Mapa mundial completo (solo requiere compilar el mapa global con CShapes 2.1 y enchufar los datos en `data/maps/world/`).
- Guerra orbital/espacial compleja, ciberataques profundos y 24 bienes económicos.
- Organizaciones Internacionales complejas estilo ONU/UE (se añade al pasar a escala continental/mundial).
- Multijugador en red (el motor YA nace determinista con `Fx64` + comandos para activarlo sin reescritura).
- Árboles narrativos gigantes con cientos de eventos escritos a mano.

---

## 4. Plan de Ejecución del MVP de México (12 Semanas — 1 Persona + IA)

| Sprint | Semanas | Entregable Verificable | Qué hace la IA vs. Tú |
| :---: | :---: | :--- | :--- |
| **Sprint 1** | Sem 1–2 | **Núcleo Kuro Engine + Benchmark (`kuro-core`)**: Grafo sintético, SoA, punto fijo `Fx64`, scheduler Diario/Mensual paralelo y test de determinismo. | IA genera crates, structs SoA y tests unitarios; tú validas diseño y corres `cargo test`. |
| **Sprint 2** | Sem 3–4 | **Pipeline Mapa México + Shader 3D/2D en Godot 4**: Descarga INEGI/CEM, `map-compiler` generando ~400 localizaciones, terreno 3D con relieve real de México que se aplana a mapa 2D político al alejar la cámara, selección con clic y 6 modos de mapa. | IA programa `map-compiler` (Rust) y shaders `.gdshader`; tú ajustas cámara, iluminación 3D y colores en Godot. |
| **Sprint 3** | Sem 5–6 | **Guerra Básica Jugable**: Cuerpos Operacionales en `MultiMeshInstance3D`, movimiento con pathfinding, combate con terreno/atrincheramiento, captura de localizaciones, frentes y logística ferroviaria. | IA implementa combate/logística en Rust + renderizado instanciado; tú pruebas jugabilidad y balance. |
| **Sprint 4** | Sem 7–8 | **Economía, Producción Militar y POPs**: Cohortes POP, 6 recursos, fábricas civiles/militares, construcción en mapa, refuerzo de equipamiento y UI de Economía/Producción. | IA programa simulación económica + pantallas `Control` en Godot; tú pules legibilidad de la UI. |
| **Sprint 5** | Sem 9–10 | **Política, Administración, Diplomacia e IA**: Control/Proximidad, 5 Bloques de Poder, Gabinete, Leyes, Alianzas, Conferencia de Paz e IA militar/económica competitiva para todas las facciones de México. | IA escribe `sim-ai` y tests *Observer Mode* (ver a México pelear solo 10 años en 2 segundos); tú ajustas reglas políticas. |
| **Sprint 6** | Sem 11–12 | **Soporte Aéreo/Naval, 3 Eras Tecnológicas y Pulido MVP**: Aviación/drones, costas, árbol tech `.ron`, guardado/carga rápido (`zstd`), tooltips claros, sonidos y demo jugable completa. | IA optimiza con profiling y corrige bugs; tú juegas campañas completas y refinas UX. |

---

## 5. Prerrequisitos Técnicos en Tu PC para Arrancar el Sprint 1

1. **Rust toolchain (`rustup`, `cargo`, `rustc` estable)** — para todo el núcleo de simulación y `map-compiler`.
2. **Godot 4.6 / 4.7 (Standard, versión NO .NET)** — ligero, rápido y compatible con `gdext`.
3. **Git** — para versionar cada sprint y experimentar con IA sin miedo a romper nada.
4. *(Opcional para Sprint 2)* **QGIS** o **Python (`geopandas`/`rasterio`)** — para inspeccionar visualmente los shapefiles del INEGI y el heightmap CEM de México antes de compilarlos.
