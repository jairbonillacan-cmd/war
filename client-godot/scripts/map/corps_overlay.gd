extends Control

## Brand-aligned 2D-projected Operational Corps Tactical Counter Overlay (T-13, ADR-005).
## Renders crisp Obsidian Brass NATO-style counters with official Brand Kit brigade icons
## (icon_infantry / icon_artillery / icon_armor), faction color stripes, Org/Strength bars,
## marching path arrows, and drag-box marquee selection at every 3D Globe <-> Flat zoom level.

const ICON_INFANTRY: Texture2D = preload("res://assets/brand/icons/icon_infantry.png")
const ICON_ARTILLERY: Texture2D = preload("res://assets/brand/icons/icon_artillery.png")
const ICON_ARMOR: Texture2D = preload("res://assets/brand/icons/icon_armor.png")
const ICON_BATTLE: Texture2D = preload("res://assets/brand/icons/icon_alert_war.png")

const COL_BG := Color(0.082, 0.102, 0.133, 0.94)
const COL_BORDER := Color(0.270, 0.330, 0.420, 0.92)
const COL_BRASS := Color(0.949, 0.761, 0.420, 1.0)
const COL_BRASS_WASH := Color(0.851, 0.608, 0.220, 0.16)
const COL_ORG := Color(0.306, 0.604, 0.839, 0.98)
const COL_STR := Color(0.239, 0.722, 0.478, 0.98)
const COL_TROUGH := Color(0.048, 0.062, 0.088, 0.96)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 0.95)
const COL_ROUTE_OTHER := Color(0.239, 0.722, 0.478, 0.72)
const COL_FRONT_FRIENDLY := Color(0.306, 0.604, 0.839, 0.95)
const COL_FRONT_HOSTILE := Color(0.922, 0.424, 0.388, 0.95)
const COL_RAIL_INTACT := Color(0.949, 0.761, 0.420, 0.90)
const COL_RAIL_CUT := Color(0.722, 0.196, 0.180, 0.95)
const COL_HUB_MARKER := Color(0.902, 0.929, 0.961, 1.0)
const COL_CASING := Color(0.051, 0.067, 0.090, 0.82)

const MAX_VISIBLE_ALTITUDE: float = 23.0
const FADE_START_ALTITUDE: float = 17.5

@export var camera_path: NodePath
@export var map_renderer_path: NodePath

var _cam: Camera3D = null
var _map_renderer: Node3D = null
var _corps: Array = []
var _battles: Array = []
var _frontlines: Array = []
var _rails: Array = []
var _hubs: Array = []
var _map_mode: int = 0
var _selected_lookup: Dictionary = {}
var _hit_rects: Array[Dictionary] = []

var _marquee_active: bool = false
var _marquee_start: Vector2 = Vector2.ZERO
var _marquee_end: Vector2 = Vector2.ZERO

func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	if not camera_path.is_empty():
		_cam = get_node_or_null(camera_path) as Camera3D
	if not map_renderer_path.is_empty():
		_map_renderer = get_node_or_null(map_renderer_path) as Node3D

	UiStore.corps_updated.connect(_on_corps_updated)
	UiStore.battles_updated.connect(_on_battles_updated)
	UiStore.supply_overlay_updated.connect(_on_supply_overlay_updated)
	UiStore.top_bar_updated.connect(_on_top_bar_updated)
	UiStore.language_changed.connect(_on_language_changed)
	if not UiStore.corps_cache.is_empty():
		_on_corps_updated(UiStore.corps_cache, UiStore.selected_corps_cache, UiStore.last_corps_version)
	if not UiStore.battles_cache.is_empty():
		_on_battles_updated(UiStore.battles_cache, UiStore.alerts_cache, UiStore.last_battles_version)
	if not UiStore.top_bar_cache.is_empty():
		_map_mode = int(UiStore.top_bar_cache.get("map_mode", 0))
	if not UiStore.rail_segments_cache.is_empty() or not UiStore.frontline_segments_cache.is_empty():
		_on_supply_overlay_updated(UiStore.frontline_segments_cache, UiStore.rail_segments_cache, UiStore.supply_hubs_cache)

func _on_top_bar_updated(data: Dictionary) -> void:
	var next_mode: int = int(data.get("map_mode", 0))
	if next_mode != _map_mode:
		_map_mode = next_mode
		queue_redraw()

func _on_supply_overlay_updated(frontlines: Array, rails: Array, hubs: Array) -> void:
	_frontlines = frontlines
	_rails = rails
	_hubs = hubs
	queue_redraw()

func _on_battles_updated(battles: Array, _alerts: Array, _version: int) -> void:
	_battles = battles
	queue_redraw()

func _on_corps_updated(corps: Array, selected_ids: PackedInt32Array, _version: int) -> void:
	_corps = corps
	_selected_lookup.clear()
	for cid in selected_ids:
		_selected_lookup[cid] = true
	queue_redraw()

func _on_language_changed(_lang: String) -> void:
	queue_redraw()

func set_marquee(active: bool, start_pos: Vector2 = Vector2.ZERO, end_pos: Vector2 = Vector2.ZERO) -> void:
	_marquee_active = active
	_marquee_start = start_pos
	_marquee_end = end_pos
	queue_redraw()

func _process(_delta: float) -> void:
	if not _corps.is_empty() or _marquee_active:
		queue_redraw()

## Returns the CorpsId under `screen_pos` (top-most counter first), or `-1` if none hit.
func pick_corps_at_screen_pos(screen_pos: Vector2) -> int:
	for i in range(_hit_rects.size() - 1, -1, -1):
		var entry: Dictionary = _hit_rects[i]
		if (entry["rect"] as Rect2).has_point(screen_pos):
			return int(entry["corps_id"])
	return -1

## Returns all CorpsIds whose counter center falls inside `rect` (optionally filtered by owner nation).
func pick_corps_in_rect(rect: Rect2, owner_filter: int = 0) -> PackedInt32Array:
	var out := PackedInt32Array()
	var norm := rect.abs()
	for entry in _hit_rects:
		if owner_filter >= 0 and int(entry["owner"]) != owner_filter:
			continue
		var r: Rect2 = entry["rect"]
		if norm.has_point(r.get_center()):
			out.append(int(entry["corps_id"]))
	return out

## Returns projected screen center of a Corps counter for automated testing, or Vector2(-1, -1).
func get_counter_screen_pos(corps_id: int) -> Vector2:
	for entry in _hit_rects:
		if int(entry["corps_id"]) == corps_id:
			return (entry["rect"] as Rect2).get_center()
	return Vector2(-1.0, -1.0)

func _project_geo(lon: float, lat: float) -> Dictionary:
	if _cam == null or _map_renderer == null or not _map_renderer.has_method("geo_to_surface_point"):
		return {"ok": false}
	var world_pt: Vector3 = _map_renderer.call("geo_to_surface_point", lon, lat, false)
	if _cam.is_position_behind(world_pt):
		return {"ok": false}
	var screen_pt: Vector2 = _cam.unproject_position(world_pt)
	return {"ok": true, "pos": screen_pt}

func _icon_for_corps(c: Dictionary) -> Texture2D:
	var arm: int = int(c.get("armor", 0))
	var art: int = int(c.get("artillery", 0))
	var inf: int = int(c.get("infantry", 0))
	if arm > 0:
		return ICON_ARMOR
	if art >= inf and art > 0:
		return ICON_ARTILLERY
	return ICON_INFANTRY

func _draw() -> void:
	_hit_rects.clear()
	if _cam == null or _map_renderer == null:
		return

	var alt: float = float(_cam.call("get_altitude")) if _cam.has_method("get_altitude") else 9.5
	if alt <= MAX_VISIBLE_ALTITUDE:
		var alpha := 1.0 - smoothstep(FADE_START_ALTITUDE, MAX_VISIBLE_ALTITUDE, alt)
		if alpha > 0.03:
			# Pass 0a: Map Mode 3 (Supply) strategic rail corridors & hub diamonds (`tokens.json`).
			if _map_mode == 2:
				_draw_supply_network(alpha)

			# Pass 0b: Contested war frontline ribbons (`#4E9AD6` friendly / `#EB6C63` hostile).
			if not _frontlines.is_empty():
				_draw_frontline_ribbons(alpha)

			var compact := alt > 11.0
			var w: float = 40.0 if compact else 50.0
			var h: float = 26.0 if compact else 32.0
			var stack_counts: Dictionary = {}
			var draw_list: Array[Dictionary] = []

			# Pass 1: Project positions and draw marching routes underneath counters.
			for raw in _corps:
				if not (raw is Dictionary):
					continue
				var c: Dictionary = raw
				var cid: int = int(c.get("corps_id", -1))
				var lon := lerpf(float(c.get("lon", -102.0)), float(c.get("next_lon", -102.0)), float(c.get("move_progress", 0.0)))
				var lat := lerpf(float(c.get("lat", 23.5)), float(c.get("next_lat", 23.5)), float(c.get("move_progress", 0.0)))
				var proj := _project_geo(lon, lat)
				if not bool(proj["ok"]):
					continue
				var pos: Vector2 = proj["pos"]
				var loc_id: int = int(c.get("location", 0))
				var stack_idx: int = int(stack_counts.get(loc_id, 0))
				stack_counts[loc_id] = stack_idx + 1
				var offset := Vector2(float(stack_idx) * 9.0, float(stack_idx) * -7.0)
				var center := pos + offset
				var is_sel: bool = _selected_lookup.has(cid)

				var route: PackedFloat32Array = c.get("route_geo", PackedFloat32Array())
				if route.size() >= 2:
					_draw_route(center, route, is_sel, alpha)

				draw_list.append({
					"corps": c,
					"cid": cid,
					"center": center,
					"selected": is_sel,
				})

			# Pass 2: Draw unselected counters first, then selected counters on top.
			for pass_sel in [false, true]:
				for item in draw_list:
					if bool(item["selected"]) != pass_sel:
						continue
					_draw_counter(item["corps"] as Dictionary, int(item["cid"]), item["center"] as Vector2, w, h, pass_sel, alpha)

			# Pass 3: Active Battle map medallions with progress bars (`T-14`).
			for raw_b in _battles:
				if not (raw_b is Dictionary):
					continue
				var b: Dictionary = raw_b
				var bp := _project_geo(float(b.get("lon", -102.0)), float(b.get("lat", 23.5)))
				if not bool(bp["ok"]):
					continue
				var bpos: Vector2 = bp["pos"]
				var brect := Rect2(bpos - Vector2(18.0, 26.0), Vector2(36.0, 26.0))
				draw_rect(brect, Color(0.20, 0.09, 0.10, 0.95 * alpha), true)
				draw_rect(brect, Color(0.922, 0.424, 0.388, alpha), false, 1.6)
				draw_texture_rect(ICON_BATTLE, Rect2(brect.position.x + 9.0, brect.position.y + 2.0, 18.0, 18.0), false, Color(1, 1, 1, alpha))
				var pfrac := clampf(float(b.get("progress_bp", 5000)) / 10000.0, 0.0, 1.0)
				draw_rect(Rect2(brect.position.x + 2.0, brect.end.y - 4.0, brect.size.x - 4.0, 2.5), COL_TROUGH, true)
				draw_rect(Rect2(brect.position.x + 2.0, brect.end.y - 4.0, (brect.size.x - 4.0) * pfrac, 2.5), COL_STR if pfrac >= 0.5 else Color(0.922, 0.424, 0.388, alpha), true)

	# Drag-box marquee selection rectangle.
	if _marquee_active:
		var mrect := Rect2(_marquee_start, _marquee_end - _marquee_start).abs()
		draw_rect(mrect, COL_BRASS_WASH, true)
		draw_rect(mrect, COL_BRASS, false, 1.5)

func _draw_supply_network(alpha: float) -> void:
	for raw_r in _rails:
		if not (raw_r is Dictionary):
			continue
		var r: Dictionary = raw_r
		var pa := _project_geo(float(r.get("lon_a", -102.0)), float(r.get("lat_a", 23.5)))
		var pb := _project_geo(float(r.get("lon_b", -102.0)), float(r.get("lat_b", 23.5)))
		if not bool(pa["ok"]) or not bool(pb["ok"]):
			continue
		var a: Vector2 = pa["pos"]
		var b: Vector2 = pb["pos"]
		if bool(r.get("intact", true)):
			draw_line(a, b, Color(COL_CASING.r, COL_CASING.g, COL_CASING.b, 0.72 * alpha), 4.2, true)
			draw_line(a, b, Color(COL_RAIL_INTACT.r, COL_RAIL_INTACT.g, COL_RAIL_INTACT.b, 0.90 * alpha), 2.1, true)
		else:
			draw_dashed_line(a, b, Color(COL_RAIL_CUT.r, COL_RAIL_CUT.g, COL_RAIL_CUT.b, 0.95 * alpha), 2.4, 7.0, true, true)

	for raw_h in _hubs:
		if not (raw_h is Dictionary):
			continue
		var h: Dictionary = raw_h
		var ph := _project_geo(float(h.get("lon", -102.0)), float(h.get("lat", 23.5)))
		if not bool(ph["ok"]):
			continue
		var p: Vector2 = ph["pos"]
		var is_cap: bool = bool(h.get("is_national_capital", false))
		var rad: float = 6.5 if is_cap else 4.5
		var diamond := PackedVector2Array([
			p + Vector2(0.0, -rad),
			p + Vector2(rad, 0.0),
			p + Vector2(0.0, rad),
			p + Vector2(-rad, 0.0),
		])
		var outer := PackedVector2Array([
			p + Vector2(0.0, -(rad + 2.0)),
			p + Vector2(rad + 2.0, 0.0),
			p + Vector2(0.0, rad + 2.0),
			p + Vector2(-(rad + 2.0), 0.0),
		])
		draw_colored_polygon(outer, Color(COL_CASING.r, COL_CASING.g, COL_CASING.b, 0.85 * alpha))
		var fill := Color(COL_BRASS.r, COL_BRASS.g, COL_BRASS.b, alpha) if is_cap else Color(COL_HUB_MARKER.r, COL_HUB_MARKER.g, COL_HUB_MARKER.b, alpha)
		draw_colored_polygon(diamond, fill)

func _draw_frontline_ribbons(alpha: float) -> void:
	for raw_f in _frontlines:
		if not (raw_f is Dictionary):
			continue
		var f: Dictionary = raw_f
		var pa := _project_geo(float(f.get("lon_a", -102.0)), float(f.get("lat_a", 23.5)))
		var pb := _project_geo(float(f.get("lon_b", -102.0)), float(f.get("lat_b", 23.5)))
		if not bool(pa["ok"]) or not bool(pb["ok"]):
			continue
		var a: Vector2 = pa["pos"]
		var b: Vector2 = pb["pos"]
		var delta := b - a
		var dist := delta.length()
		if dist < 4.0:
			continue
		var dir := delta / dist
		var perp := Vector2(-dir.y, dir.x) * clampf(dist * 0.44, 14.0, 44.0)
		var mid := (a + b) * 0.5
		var off_a := -dir * 2.4
		var off_b := dir * 2.4
		var na: int = int(f.get("nation_a", -1))
		var nb: int = int(f.get("nation_b", -1))
		var col_a := COL_FRONT_FRIENDLY if na == 0 else (COL_FRONT_HOSTILE if nb == 0 else COL_FRONT_FRIENDLY)
		var col_b := COL_FRONT_FRIENDLY if nb == 0 else COL_FRONT_HOSTILE
		draw_line(mid - perp, mid + perp, Color(COL_CASING.r, COL_CASING.g, COL_CASING.b, 0.72 * alpha), 7.5, true)
		draw_line(mid + off_a - perp, mid + off_a + perp, Color(col_a.r, col_a.g, col_a.b, 0.92 * alpha), 2.8, true)
		draw_line(mid + off_b - perp, mid + off_b + perp, Color(col_b.r, col_b.g, col_b.b, 0.92 * alpha), 2.8, true)

func _draw_route(origin: Vector2, route_geo: PackedFloat32Array, selected: bool, alpha: float) -> void:
	var pts := PackedVector2Array()
	pts.append(origin)
	var i := 0
	while i + 1 < route_geo.size():
		var p := _project_geo(route_geo[i], route_geo[i + 1])
		if bool(p["ok"]):
			pts.append(p["pos"] as Vector2)
		i += 2
	if pts.size() < 2:
		return
	var col := Color(COL_BRASS.r, COL_BRASS.g, COL_BRASS.b, 0.92 * alpha) if selected else Color(COL_ROUTE_OTHER.r, COL_ROUTE_OTHER.g, COL_ROUTE_OTHER.b, 0.65 * alpha)
	var width := 2.6 if selected else 1.8
	draw_polyline(pts, Color(0.04, 0.06, 0.10, 0.65 * alpha), width + 2.0, true)
	draw_polyline(pts, col, width, true)

	# Crisp directional arrowhead at final waypoint.
	var tip := pts[pts.size() - 1]
	var prev := pts[pts.size() - 2]
	var dir := (tip - prev).normalized()
	if dir.length_squared() > 0.01:
		var perp := Vector2(-dir.y, dir.x)
		var head := PackedVector2Array([tip, tip - dir * 10.0 + perp * 5.0, tip - dir * 10.0 - perp * 5.0])
		draw_colored_polygon(head, col)

func _draw_counter(c: Dictionary, cid: int, center: Vector2, w: float, h: float, selected: bool, alpha: float) -> void:
	var rect := Rect2(center - Vector2(w * 0.5, h * 0.5), Vector2(w, h))
	_hit_rects.append({"corps_id": cid, "owner": int(c.get("owner", -1)), "rect": rect})

	var faction_col := Color(
		float(c.get("color_r", 120)) / 255.0,
		float(c.get("color_g", 160)) / 255.0,
		float(c.get("color_b", 210)) / 255.0,
		alpha
	)
	if selected:
		draw_rect(rect.grow(2.5), Color(COL_BRASS.r, COL_BRASS.g, COL_BRASS.b, 0.28 * alpha), true)

	draw_rect(rect, Color(COL_BG.r, COL_BG.g, COL_BG.b, COL_BG.a * alpha), true)
	# Left 4px faction banner stripe.
	draw_rect(Rect2(rect.position.x + 1.0, rect.position.y + 1.0, 4.0, rect.size.y - 2.0), faction_col, true)
	# Outer chamfer-like hairline border (brass when selected, crimson warning if starving supply < 25%).
	var low_sup: bool = int(c.get("supply_bp", 10000)) < 2500
	var bcol := Color(COL_BRASS.r, COL_BRASS.g, COL_BRASS.b, alpha) if selected else (Color(COL_FRONT_HOSTILE.r, COL_FRONT_HOSTILE.g, COL_FRONT_HOSTILE.b, alpha) if low_sup else Color(COL_BORDER.r, COL_BORDER.g, COL_BORDER.b, COL_BORDER.a * alpha))
	draw_rect(rect, bcol, false, 2.0 if (selected or low_sup) else 1.2)

	# Assisted Frontline posture micro-badge on top-right corner (`1=Defend` blue, `2=Attack` crimson).
	var fl_order: int = int(c.get("frontline_order", 0))
	if fl_order > 0:
		var badge_col := Color(COL_FRONT_FRIENDLY.r, COL_FRONT_FRIENDLY.g, COL_FRONT_FRIENDLY.b, alpha) if fl_order == 1 else Color(COL_FRONT_HOSTILE.r, COL_FRONT_HOSTILE.g, COL_FRONT_HOSTILE.b, alpha)
		draw_rect(Rect2(rect.end.x - 6.0, rect.position.y + 1.5, 4.5, 4.5), badge_col, true)

	# Official Brand Kit brigade icon.
	var icon_sz := 16.0 if h < 28.0 else 19.0
	var icon_rect := Rect2(rect.position.x + 7.0, rect.position.y + (h - icon_sz - 4.0) * 0.5, icon_sz, icon_sz)
	draw_texture_rect(_icon_for_corps(c), icon_rect, false, Color(1.0, 1.0, 1.0, alpha))

	# Brigade total badge on right half.
	var total_b: int = int(c.get("infantry", 0)) + int(c.get("artillery", 0)) + int(c.get("armor", 0))
	var font := ThemeDB.fallback_font
	if font != null:
		var badge_text := str(total_b)
		var fsize := 11 if h < 28.0 else 12
		var text_pos := Vector2(icon_rect.end.x + 4.0, rect.position.y + h * 0.5 + 2.0)
		draw_string(font, text_pos, badge_text, HORIZONTAL_ALIGNMENT_LEFT, -1, fsize, Color(COL_TEXT.r, COL_TEXT.g, COL_TEXT.b, alpha))

	# Dual Org (#4E9AD6) + Strength (#3DB87A) micro-bars along bottom edge.
	var bar_x := rect.position.x + 6.0
	var bar_w := rect.size.x - 8.0
	var bar_y := rect.end.y - 5.5
	var org_frac := clampf(float(c.get("org_bp", 10000)) / 10000.0, 0.0, 1.0)
	var str_frac := clampf(float(c.get("strength_bp", 10000)) / 10000.0, 0.0, 1.0)
	draw_rect(Rect2(bar_x, bar_y, bar_w, 2.0), Color(COL_TROUGH.r, COL_TROUGH.g, COL_TROUGH.b, alpha), true)
	draw_rect(Rect2(bar_x, bar_y, bar_w * org_frac, 2.0), Color(COL_ORG.r, COL_ORG.g, COL_ORG.b, alpha), true)
	draw_rect(Rect2(bar_x, bar_y + 2.5, bar_w, 2.0), Color(COL_TROUGH.r, COL_TROUGH.g, COL_TROUGH.b, alpha), true)
	draw_rect(Rect2(bar_x, bar_y + 2.5, bar_w * str_frac, 2.0), Color(COL_STR.r, COL_STR.g, COL_STR.b, alpha), true)
