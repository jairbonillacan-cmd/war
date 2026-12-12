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
2. **Coloreado y Modos de Mapa en GPU (Cero Trabajo de Geometría):**
   - Textura estática `province_id_map` (`R16UI` / `RG8`, filtro `Nearest` obligatorio para evitar artefactos en bordes).
   - Textura dinámica pequeña `map_lut` (`RGBA8`, `Nearest`) actualizada desde Rust vía `KuroBridge` solo cuando cambia el dueño, ocupación o modo de mapa (`1–6`).
   - Textura **SDF de fronteras** (precalculada en `map-compiler` o en *Compute Shader* vía *Jump Flooding Algorithm*) para dibujar fronteras estatales, nacionales y franjas de ocupación con grosor constante en pantalla (`fwidth`) a cualquier zoom.
3. **Picking (Selección con el Mouse en O(1)):**
   - Raycast matemático sobre el plano del mapa (o lookup directo sobre el buffer de IDs en RAM en Rust/Godot) usando las coordenadas UV del cursor → devuelve instantáneamente el `LocationId` exacto sin necesidad de colisionadores físicos por provincia.
4. **Unidades y Edificios Visuales (`MultiMeshInstance3D` + LOD por Zoom):**
   - Un `MultiMeshInstance3D` por categoría visual (Cuerpos Terrestres, Aviones, Barcos, Ciudades/Fuertes) lee el buffer de posiciones de Rust.
   - Cuando `zoom_progress < 0.65` muestra modelos 3D estilizados apoyados sobre la altura interpolada del terreno; cuando `zoom_progress >= 0.65` transiciona limpiamente a fichas/símbolos OTAN 2D y líneas de frente nítidas.

---

## Consecuencias

- **Positivas:**
  - Look visual moderno tipo EU5 con rendimiento extremo (120 FPS tanto en México como al escalar al mapa mundial).
  - Cambiar de modo de mapa (Político ↔ Suministro ↔ Control ↔ Recursos) es instantáneo (< 0.05 ms).
- **Negativas / Costos:**
  - La precisión del raycast al hacer clic sobre montañas muy altas en vista 3D inclinada requiere un pequeño paso de *raymarching* contra el heightmap (10–15 líneas de código en el script de cámara) para que el clic siempre acierte exactamente bajo el cursor.
