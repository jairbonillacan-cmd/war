# ADR-005: Cuerpos Operacionales, Diseñador Armamentístico Simple de 4 Ejes y Consolidación Anti-*Stockpile Bloat*

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Relacionado con:** [PRD.md](../PRD.md) (`FR-02`, `FR-03`, `NFR-01`)

---

## Contexto

El usuario enfatizó dos prioridades clave que a menudo chocan entre sí en los GSG:
1. **"Hacer guerras sobre todo, el desarrollo armamentístico y militar es importante."**
2. **"El juego lo quiero para jugar simple" + "muy bien optimizado."**

En *Hearts of Iron IV*, el diseñador de tanques/aviones/barcos es divertido, pero genera dos problemas severos: (a) *division spam* (cientos de divisiones por país que causan microgestión agotadora y lag en pathfinding/combate) y (b) *stockpile bloat* (cientos de variantes obsoletas y extranjeras acumuladas en inventarios dispersos que hunden el tick diario).

---

## Opciones Consideradas

### Opción 1: Cuerpos Operacionales + Diseñador de 4 Ejes/Módulos + Stockpile Consolidado por Familia/Generación (ELEGIDA)
- **Pros:** Mantiene intacta la fantasía emocionante de diseñar tus propias armas y doctrinas militares, es fácil de entender en segundos (4 barras + 1–2 módulos especiales), limita el conteo de unidades activas (~8–30 por potencia) y mantiene los inventarios en arreglos planos de tamaño fijo `O(1)`.
- **Contras:** Menos micro-granularidad de piezas individuales (no eliges 14 tipos distintos de suspensión o remaches).

### Opción 2: Diseñador Ultra-Granular por 15 ranuras tipo HOI4 *No Step Back* + Divisiones individuales
- **Pros:** Profundidad enciclopédica para veteranos de 2,000 horas.
- **Contras:** Abruma a jugadores que quieren jugar simple, multiplica el esfuerzo de balanceo y UI, y reintroduce el *stockpile bloat*.

### Opción 3: Sin diseñador de armamento (solo botones de subir nivel +10% ataque)
- **Pros:** Trivial de implementar.
- **Contras:** Incumple el requisito clave del usuario (*"el desarrollo armamentístico y militar es importante"*).

---

## Decisión

1. **Unidad Táctica Única: El Cuerpo Operacional (`CorpsId`):**
   - Cada Cuerpo contiene un vector compacto fijo `[BrigadeSlot; 6]` (entre 3 y 6 brigadas activas de tipos: *Infantería, Montaña, Blindada/Mecanizada, Artillería/Misiles, Antiaérea/Antidron, Ingenieros/Logística*).
   - Las plantillas son claras y reusables; el jugador puede dar órdenes manuales o asignar Cuerpos a un **Frente Asistido** con postura (*Defender / Avanzar / Ofensiva Total*).
2. **Diseñador Armamentístico Simple de 4 Ejes (`WeaponDesign`):**
   - 6 Familias base extensibles por `.ron`: `Infantry`, `ArtilleryMissile`, `Armor`, `AirDrone`, `AirDefenseEW`, `Naval`.
   - Cada diseño nacional (`ModelId`) se basa en una `Generation (1..N)` desbloqueada por tecnología, con nombre personalizable por el jugador y **4 ejes balanceados por puntos de diseño**:
     - `firepower` (Ataque blando/duro)
     - `protection` (Defensa/Blindaje/Supervivencia)
     - `mobility_range` (Velocidad/Alcance operativo)
     - `mass_production` (Reduce costo industrial y mejora fiabilidad)
   - Más `modules: [Option<ModuleId>; 2]` desbloqueables por I+D (ej. *Visión Nocturna, Blindaje Reactivo, Radar AESA, Munición Guiada, Enlace Autónomo IA*).
3. **Stockpile Plano Anti-Bloat:**
   - Cada nación almacena inventario en una matriz compacta fija `stockpile[FamilyIdx][TierBucket]` (donde `TierBucket` guarda *Modelo Actual*, *Generación Anterior* y *Reserva Obsoleta*).
   - Al capturar equipo enemigo o importar armas de un Actor Externo, se normaliza a su generación equivalente (o se etiqueta como lote comercializable), garantizando búsqueda y reparto de refuerzos en tiempo constante `O(1)` por Cuerpo.
4. **Logística Física Sencilla pero Letal + Vista Previa de Combate Transparente (*Panzer Corps*):**
   - El suministro se propaga por Dijkstra incremental solo cuando cambia propiedad o infraestructura desde Capital/Hubs/Puertos por ferrocarriles y carreteras.
   - Si un Cuerpo queda cortado del grafo logístico, su organización cae diariamente hasta la rendición (habilitando embolsamientos memorables estilo HOI4 sin micro complejo de camiones individuales).
   - **Contrato `CombatForecast` / `CombatSnapshot`:** Tanto la vista previa al pasar el ratón sobre un enemigo como la Tarjeta de Batalla activa usan **la misma función pura `evaluate_combat_modifiers()` en `kuro-core`**, devolviendo una estructura transparente (`terrain_bp`, `entrench_bp`, `fort_bp`, `flank_bp`, `supply_bp`, `verdict: ClearWin | Contested | Disadvantage`). Así el jugador siempre sabe exactamente por qué gana o pierde sin "cajas negras".

---

## Consecuencias

- **Positivas:**
  - Diseñar un *"Tanque Jaguar Mk.II"* o *"Dron Águila-7"* y verlo aplastar un frente enemigo es inmediato, comprensible y adictivo.
  - Mantiene el combate y la producción militar por debajo de **0.1 ms/día** en MVP México y **< 0.3 ms/día** en escala mundial.
- **Negativas / Costos:**
  - Requiere un balanceo cuidadoso de las fórmulas de los 4 ejes para evitar que exista un único "meta roto" (por ejemplo, maximizar siempre `firepower`); se controla exigiendo que subir `firepower` o `protection` eleve el costo industrial y consumo de combustible/energía salvo que se compense con `mass_production` o tecnología superior.

---

## Implementación Progresiva (Lean MVP `v0.1` → `v0.2` → `v0.3`)

- **En MVP `v0.1` (Base):** Solo **guerra terrestre** con **3 familias** en `.ron` (`Infantry`, `Artillery`, `Armor`), Cuerpos de 3–5 brigadas y **Diseñador Simple de 3 ejes** (*Ataque, Defensa, Costo Industrial*) sobre la misma matriz de *stockpile* consolidado.
- **En `v0.2`:** Se activan los **Módulos Especiales** (`modules: [Option<ModuleId>; 2]`), el cuarto eje (*Movilidad/Alcance*) y las **4 Doctrinas Militares**.
- **En `v0.3`:** Se añaden las 3 familias restantes (`AirDrone`, `AirDefenseEW`, `Naval`) solo registrándolas en `data/weapons/*.ron` y activando los sistemas aéreo y naval.
