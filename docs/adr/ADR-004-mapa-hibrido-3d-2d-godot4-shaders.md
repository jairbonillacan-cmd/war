# ADR-004: Renderizado Híbrido 3D ↔ 2D Estilo EU5 en Godot 4 (Heightmap + LUT + SDF + MultiMesh)

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Relacionado con:** [PRD.md](../PRD.md) (`FR-01`, `NFR-02`)

---

## Contexto

El usuario desea un mapa visualmente atractivo que soporte **3D y 2D al estilo de *Europa Universalis V*** (terreno 3D real con relieve y agua al acercarse, que se transforma limpiamente en un mapa cartográfico/político 2D al alejarse) manteniendo **60–120 FPS constantes** y cambios instantáneos de modo de mapa.

---

## Opciones Consideradas

### Opción 1: Malla Única de Terreno con Displacement Heightmap + ID Lookup + LUT Dinámica + SDF + `MultiMeshInstance3D` (ELEGIDA)
- **Pros:** 1 *draw call* para todo el mapa, 0 reconstrucción de geometría cuando cambian fronteras o modos de mapa, transición 3D ↔ 2D controlada por un único uniform `zoom_progress`, y cientos/miles de unidades 3D en 1–3 *draw calls*.
- **Contras:** Requiere escribir 2–3 shaders `.gdshader` limpios (terreno híbrido, agua y bordes SDF).

### Opción 2: Crear un `MeshInstance3D` individual por cada localización (~195 en México / 15,000 en Mundo)
- **Pros:** Fácil de clickear con colisionadores 3D básicos.
- **Contras:** Colapsa al escalar a miles de provincias (exceso de *draw calls*, costuras visibles entre polígonos y consumo alto de memoria).

### Opción 3: Solo Mapa 2D Plano (`Sprite2D` / `Polygon2D`)
- **Pros:** Más simple de programar.
- **Contras:** No cumple el requisito del usuario de soportar vista 3D/2D tipo EU5.

---

## Decisión

1. **Superficie Híbrida 3D ↔ 2D (`map_surface.gdshader`):**
   - Una malla de terreno subdividida lee `heightmap.r16` (proveniente de INEGI CEM / SRTM) en el *vertex shader* y desplaza `VERTEX.y = h * height_scale * (1.0 - zoom_progress)`.
   - Al alejar la cámara (`zoom_progress` de `0.0 → 1.0`), el relieve 3D se aplana suavemente, el ángulo de cámara pasa de inclinado (~45°) a cenital (~85°), y el *fragment shader* hace `mix()` entre el terreno 3D sombreado (montañas, selva, desierto, relieve) y la textura cartográfica 2D limpia con colores políticos de alto contraste.
2. **Indirección de 2 Texturas y Fronteras SDF/JFA en GPU (Estilo *Imperator: Rome / Intel Jomini*):**
   - **Nivel 1 — Textura Estática `map_ids.r16ui`** (`Nearest` obligatorio para evitar artefactos en bordes): codifica el `LocationId` único por píxel.
   - **Nivel 2 — `Color LUT` Dinámica de 3 Filas** (`RGBA8`, tamaño `N_locs_aligned × 3`, `Nearest`, actualizada desde Rust vía `KuroBridge` solo cuando `lut_version` cambia):
     - *Fila 0 (`y = 0`):* **Color Primario** (dueño político o color del modo de mapa activo: Terreno / Suministro).
     - *Fila 1 (`y = 1`):* **Color Secundario** (ocupante militar para dibujar franjas diagonales en shader; igual al primario si no está ocupada).
     - *Fila 2 (`y = 2`):* **Máscara de Estado/Resaltado** (`R` = seleccionada/hover, `G` = perteneciente a Estado activo, `B` = frontera en guerra, `A` = opacidad de overlay).
   - **Fronteras nítidas (SDF + suavizado estilo *gs-map-editor* / JFA con *Dirty Regions*):** En `v0.1` usamos un **SDF precalculado** en `map-compiler` (0 ms GPU en runtime, líneas nítidas con `fwidth()` y suavizado de bordes raster para evitar dientes de sierra al acercar). En `v0.2`/`v0.3` activamos un **Compute Shader JFA (*Jump Flooding Algorithm*) limitado a *Dirty Regions*** (solo los rectángulos donde cambió una frontera) para degradados nacionales dinámicos estilo *Imperator / EU5* sin micro-stutters.
   - **Etiquetas Cartográficas Cacheadas (lección *Victoria 3 DD #76*):** Las posiciones y rotaciones de los nombres de facciones/estados en el mapa se calculan en Rust **únicamente cuando cambia `labels_version`** (al cambiar fronteras), evitando recalcular texto en cada frame.
3. **Picking Preciso en Terreno 3D Inclinado (Algoritmo en 2 Pasos, O(1)):**
   - *Paso A:* Intersección del rayo de cámara con la caja delimitadora vertical del terreno (`Y ∈ [0, max_height * (1 - zoom_progress)]`).
   - *Paso B:* Si `zoom_progress > 0.85` (mapa casi plano), lectura directa de UV en `Y = 0`; si es vista 3D inclinada, *raymarch* rápido de 24 pasos + 4 iteraciones de bisección sobre el `heightmap` en memoria CPU (~microsegundos). La coordenada UV resultante lee el `LocationId` exacto del buffer `map_ids.r16ui` en RAM, sin colisionadores físicos por provincia.
4. **Renderizado de Líneas de Frente sobre Terreno 3D (`FrontlineRibbonMesh`):**
   - `tools/map-compiler` precalcula la polilínea de frontera compartida de cada par de localizaciones adyacentes `(loc_a, loc_b)`.
   - Cuando `owner[a]` está en guerra con `owner[b]`, Godot construye una cinta de frente (`ImmediateMesh` / malla dinámica solo regenerada cuando `frontlines_version` cambia) cuyo *vertex shader* muestrea el mismo `heightmap` + pequeño sesgo vertical (`+0.03`), logrando frentes nítidos estilo HOI4 pegados perfectamente a montañas y valles en 3D y 2D.
5. **Unidades y Edificios Visuales (`MultiMeshInstance3D` + LOD por Zoom):**
   - Un `MultiMeshInstance3D` por categoría visual (Cuerpos Terrestres, Aviones, Barcos, Ciudades/Fuertes) lee el buffer de posiciones de Rust.
   - Cuando `zoom_progress < 0.65` muestra modelos 3D estilizados apoyados sobre la altura interpolada del terreno; cuando `zoom_progress >= 0.65` transiciona limpiamente a fichas/símbolos OTAN 2D y líneas de frente nítidas.

---

## Consecuencias

- **Positivas:**
  - Look visual moderno tipo EU5 con rendimiento extremo (120 FPS tanto en México como al escalar al mapa mundial).
  - Cambiar de modo de mapa (Político ↔ Suministro ↔ Control ↔ Recursos) es instantáneo (< 0.05 ms).
- **Negativas / Costos:**
  - La precisión del raycast al hacer clic sobre montañas muy altas en vista 3D inclinada requiere un pequeño paso de *raymarching* contra el heightmap (10–15 líneas de código en el script de cámara) para que el clic siempre acierte exactamente bajo el cursor.

---

## Implementación Progresiva (Lean MVP `v0.1` → `v0.3`)

- **En MVP `v0.1` (Base):** Ya se construye sobre la escena `Node3D` real de Godot 4 con `map_surface.gdshader` (relieve 3D suave ↔ mapa 2D cartográfico + ID Map + LUT + bordes SDF + **3 modos de mapa**: Político, Terreno, Suministro) y **fichas tácticas 2D limpias** para los Cuerpos + líneas de frontera en guerra.
- **En `v0.3` (Pulido Visual 3D):** Se enchufan en la misma escena sin refactorizar el motor: modelos 3D instanciados (`MultiMeshInstance3D`), shader de agua 3D animada con espuma costera, edificios 3D visibles en mapa y los 6 modos de mapa completos.
