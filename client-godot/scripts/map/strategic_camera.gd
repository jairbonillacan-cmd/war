extends Camera3D

## Stage B Hardened Globe <-> Flat Strategic Grand Strategy Camera (ADR-004):
## - Focus-centered tangent frame: Earth smoothly rotates/translates beneath (0, 0, 0)
## - Altitude 0.75 (deep Mexico state close-up) <-> 42.0 (full 3D Planet Earth)
## - Polar-safe 1:1 MMB drag pan, space-limb re-entry guard, dirty-gated transforms, zoom-to-cursor

const GlobeProj = preload("res://scripts/map/globe_projection.gd")

const GLOBE_RADIUS: float = GlobeProj.GLOBE_RADIUS
const MIN_ALTITUDE: float = GlobeProj.MIN_ALTITUDE
const MAX_ALTITUDE: float = 42.0
const DEFAULT_LON_DEG: float = -102.0
const DEFAULT_LAT_DEG: float = 23.5
const DEFAULT_ALTITUDE: float = 9.5
const MIN_LAT_DEG: float = -72.0
const MAX_LAT_DEG: float = 72.0

const GLOBE_TRANSITION_START_ALT: float = 11.5
const GLOBE_TRANSITION_END_ALT: float = 27.0
const SMOOTH_SPEED: float = 11.0
const DRAG_CLICK_THRESHOLD_PX: float = 6.0
const RMB_PAN_HOLD_MS: int = 160
const RMB_PAN_DRAG_PX: float = 8.0
const ZOOM_IN_FACTOR: float = 0.82
const ZOOM_OUT_FACTOR: float = 1.2195122
const VIEW_EPSILON: float = 1e-5

@export var map_renderer_path: NodePath
@export var corps_overlay_path: NodePath

var _map_renderer: Node3D = null
var _corps_overlay: Control = null
var _target_lon_deg: float = DEFAULT_LON_DEG
var _current_lon_deg: float = DEFAULT_LON_DEG
var _target_lat_deg: float = DEFAULT_LAT_DEG
var _current_lat_deg: float = DEFAULT_LAT_DEG
var _target_altitude: float = DEFAULT_ALTITUDE
var _current_altitude: float = DEFAULT_ALTITUDE

var _applied_lon_deg: float = NAN
var _applied_lat_deg: float = NAN
var _applied_altitude: float = NAN

var _is_panning: bool = false
var _pan_has_anchor: bool = false
var _pan_anchor_geo: Vector2 = Vector2.ZERO
var _left_press_pos: Vector2 = Vector2.ZERO
var _left_pressed: bool = false
var _marquee_dragging: bool = false
var _right_press_pos: Vector2 = Vector2.ZERO
var _right_pressed: bool = false
var _right_press_ms: int = 0
var _rmb_panning: bool = false
var _last_hover_loc: int = -2
var _pending_hover_pos: Vector2 = Vector2.ZERO
var _hover_dirty: bool = false
var _console_open: bool = false
var _input_locked: bool = false
var _menu_orbit: bool = false

func _ready() -> void:
	if not map_renderer_path.is_empty():
		_map_renderer = get_node_or_null(map_renderer_path)
	if not corps_overlay_path.is_empty():
		_corps_overlay = get_node_or_null(corps_overlay_path) as Control
	_apply_camera_transform(true)

func set_console_open(is_open: bool) -> void:
	_console_open = is_open
	if is_open:
		_reset_pointer_state()
		_clear_hover()

func set_input_locked(locked: bool) -> void:
	_input_locked = locked
	if locked:
		_reset_pointer_state()
		_clear_hover()

func set_menu_orbit(enabled: bool) -> void:
	_menu_orbit = enabled
	if enabled:
		set_view_geo_immediate(-112.0, 21.0, 31.5)

func frame_mexico_selection() -> void:
	_menu_orbit = false
	set_view_geo_immediate(-105.0, 22.8, 10.2)

func set_view_geo_immediate(lon_deg: float, lat_deg: float, altitude: float) -> void:
	var wrapped_lon := _wrap_lon_deg(lon_deg)
	var clamped_lat := clampf(lat_deg, MIN_LAT_DEG, MAX_LAT_DEG)
	var clamped_alt := clampf(altitude, MIN_ALTITUDE, MAX_ALTITUDE)
	_target_lon_deg = wrapped_lon
	_current_lon_deg = wrapped_lon
	_target_lat_deg = clamped_lat
	_current_lat_deg = clamped_lat
	_target_altitude = clamped_alt
	_current_altitude = clamped_alt
	_apply_camera_transform(false)
	_clear_hover()

func get_focus_lon_deg() -> float:
	return _current_lon_deg

func get_focus_lat_deg() -> float:
	return _current_lat_deg

func get_altitude() -> float:
	return _current_altitude

func get_globe_factor() -> float:
	return globe_factor_for_altitude(_current_altitude)

static func _wrap_lon_deg(lon_deg: float) -> float:
	return GlobeProj.wrap_lon_deg(lon_deg)

static func globe_factor_for_altitude(alt: float) -> float:
	return smoothstep(GLOBE_TRANSITION_START_ALT, GLOBE_TRANSITION_END_ALT, alt)

static func pitch_deg_for_altitude(alt: float) -> float:
	return GlobeProj.pitch_deg_for_altitude(alt)

static func _camera_pose_for_altitude(alt: float) -> Transform3D:
	return GlobeProj.camera_pose_for_altitude(alt)

func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT or what == NOTIFICATION_WM_WINDOW_FOCUS_OUT:
		_reset_pointer_state()
		_clear_hover()

func _clear_hover() -> void:
	_hover_dirty = false
	if _last_hover_loc != -1:
		_last_hover_loc = -1
		UiStore.set_hover_location(-1)

func _reset_pointer_state() -> void:
	if _is_panning or _rmb_panning:
		Input.set_default_cursor_shape(Input.CURSOR_ARROW)
	_is_panning = false
	_rmb_panning = false
	_pan_has_anchor = false
	_left_pressed = false
	_right_pressed = false
	if _marquee_dragging:
		_marquee_dragging = false
		if _corps_overlay != null and _corps_overlay.has_method("set_marquee"):
			_corps_overlay.call("set_marquee", false)
	_hover_dirty = false

func _begin_pan(screen_pos: Vector2) -> void:
	_is_panning = true
	_target_lon_deg = _current_lon_deg
	_target_lat_deg = _current_lat_deg
	_target_altitude = _current_altitude
	_pan_anchor_geo = _pick_screen_to_lon_lat(screen_pos)
	_pan_has_anchor = (not is_nan(_pan_anchor_geo.x)) and absf(_pan_anchor_geo.y) <= 75.0
	Input.set_default_cursor_shape(Input.CURSOR_MOVE)

func _end_pan() -> void:
	_is_panning = false
	_rmb_panning = false
	_pan_has_anchor = false
	Input.set_default_cursor_shape(Input.CURSOR_ARROW)

func _process(delta: float) -> void:
	if _right_pressed and not _is_panning and not _rmb_panning and not _console_open and not _input_locked:
		if (Time.get_ticks_msec() - _right_press_ms) >= RMB_PAN_HOLD_MS:
			var vp_rmb := get_viewport()
			var rmb_pos := vp_rmb.get_mouse_position() if vp_rmb != null else _right_press_pos
			_rmb_panning = true
			_begin_pan(rmb_pos)
	if _menu_orbit and not UiStore.reduced_motion:
		_target_lon_deg = _wrap_lon_deg(_target_lon_deg + 0.6 * maxf(delta, 0.0))
	if not _console_open and not _input_locked:
		_handle_keyboard_pan(delta)

	# Frame-rate independent exponential smoothing with shortest-arc longitude wrapping (G-04).
	var t := 1.0 - exp(-SMOOTH_SPEED * maxf(delta, 0.0))
	var d_alt := _target_altitude - _current_altitude
	var d_lon := _wrap_lon_deg(_target_lon_deg - _current_lon_deg)
	var d_lat := _target_lat_deg - _current_lat_deg
	if absf(d_alt) > VIEW_EPSILON or absf(d_lon) > VIEW_EPSILON or absf(d_lat) > VIEW_EPSILON:
		_current_altitude = lerpf(_current_altitude, _target_altitude, t)
		_current_lon_deg = _wrap_lon_deg(_current_lon_deg + d_lon * t)
		_current_lat_deg = clampf(lerpf(_current_lat_deg, _target_lat_deg, t), MIN_LAT_DEG, MAX_LAT_DEG)
	else:
		_current_altitude = _target_altitude
		_current_lon_deg = _target_lon_deg
		_current_lat_deg = _target_lat_deg

	# Dirty-gated camera & shader uniform push + hover refresh on camera motion (G-B10).
	var view_moved := _apply_camera_transform(false)
	if view_moved and not _console_open and not _input_locked and not _is_panning:
		var vp_move := get_viewport()
		if vp_move != null:
			_pending_hover_pos = vp_move.get_mouse_position()
			_hover_dirty = true

	# Coalesced once-per-frame hover pick + clear hover when cursor rests over UI (G-10, G-13).
	if not _console_open and not _input_locked and not _is_panning:
		var vp := get_viewport()
		if vp != null and vp.gui_get_hovered_control() != null:
			_hover_dirty = false
			if _last_hover_loc != -1:
				_last_hover_loc = -1
				UiStore.set_hover_location(-1)
		elif _hover_dirty:
			_hover_dirty = false
			var loc_id := _pick_screen_pos(_pending_hover_pos)
			if loc_id != _last_hover_loc:
				_last_hover_loc = loc_id
				UiStore.set_hover_location(loc_id)

func _handle_keyboard_pan(delta: float) -> void:
	var move := Vector2.ZERO
	if Input.is_key_pressed(KEY_W) or Input.is_key_pressed(KEY_UP):
		move.y += 1.0
	if Input.is_key_pressed(KEY_S) or Input.is_key_pressed(KEY_DOWN):
		move.y -= 1.0
	if Input.is_key_pressed(KEY_A) or Input.is_key_pressed(KEY_LEFT):
		move.x -= 1.0
	if Input.is_key_pressed(KEY_D) or Input.is_key_pressed(KEY_RIGHT):
		move.x += 1.0
	if move.length_squared() > 0.0:
		move = move.normalized()
		var deg_per_sec := clampf((_current_altitude / GLOBE_RADIUS) * 44.0, 2.2, 95.0)
		var cos_lat := maxf(cos(deg_to_rad(_current_lat_deg)), 0.25)
		_target_lon_deg = _wrap_lon_deg(_target_lon_deg + (move.x * deg_per_sec / cos_lat) * delta)
		_target_lat_deg = clampf(_target_lat_deg + move.y * deg_per_sec * delta, MIN_LAT_DEG, MAX_LAT_DEG)

func _apply_camera_transform(force: bool = false) -> bool:
	if not force and not is_nan(_applied_lon_deg):
		var d_lon := absf(_wrap_lon_deg(_current_lon_deg - _applied_lon_deg))
		var d_lat := absf(_current_lat_deg - _applied_lat_deg)
		var d_alt := absf(_current_altitude - _applied_altitude)
		if d_lon <= VIEW_EPSILON and d_lat <= VIEW_EPSILON and d_alt <= VIEW_EPSILON:
			return false

	_applied_lon_deg = _current_lon_deg
	_applied_lat_deg = _current_lat_deg
	_applied_altitude = _current_altitude

	var pose := _camera_pose_for_altitude(_current_altitude)
	position = pose.origin
	basis = pose.basis

	if _map_renderer != null and _map_renderer.has_method("set_camera_view"):
		_map_renderer.call(
			"set_camera_view",
			_current_lon_deg,
			_current_lat_deg,
			_current_altitude,
			globe_factor_for_altitude(_current_altitude),
			pose.origin
		)
	return true

func _unhandled_input(event: InputEvent) -> void:
	if _console_open or _input_locked:
		return

	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_WHEEL_UP and mb.pressed:
			_zoom_to_cursor(mb.position, ZOOM_IN_FACTOR)
			get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_WHEEL_DOWN and mb.pressed:
			_zoom_to_cursor(mb.position, ZOOM_OUT_FACTOR)
			get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_MIDDLE:
			if mb.pressed:
				_begin_pan(mb.position)
			else:
				_end_pan()
			get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_LEFT:
			if mb.pressed:
				_left_pressed = true
				_left_press_pos = mb.position
				_marquee_dragging = false
			elif _left_pressed:
				_left_pressed = false
				if _marquee_dragging:
					_marquee_dragging = false
					if _corps_overlay != null:
						_corps_overlay.call("set_marquee", false)
						var box_ids: PackedInt32Array = _corps_overlay.call("pick_corps_in_rect", Rect2(_left_press_pos, mb.position - _left_press_pos), 0)
						UiStore.select_corps(box_ids)
					get_viewport().set_input_as_handled()
				elif mb.position.distance_to(_left_press_pos) <= DRAG_CLICK_THRESHOLD_PX:
					var hit_cid: int = int(_corps_overlay.call("pick_corps_at_screen_pos", mb.position)) if (_corps_overlay != null and _corps_overlay.has_method("pick_corps_at_screen_pos")) else -1
					if hit_cid >= 0:
						var next_sel := PackedInt32Array()
						if Input.is_key_pressed(KEY_SHIFT):
							var existed := false
							for existing in UiStore.selected_corps_cache:
								if existing == hit_cid:
									existed = true
								else:
									next_sel.append(existing)
							if not existed:
								next_sel.append(hit_cid)
						else:
							next_sel.append(hit_cid)
						UiStore.select_corps(next_sel)
						get_viewport().set_input_as_handled()
					else:
						if not UiStore.selected_corps_cache.is_empty():
							UiStore.select_corps(PackedInt32Array())
						var loc_id := _pick_screen_pos(mb.position)
						UiStore.select_location(loc_id)
						get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_RIGHT:
			if mb.pressed:
				_right_pressed = true
				_right_press_pos = mb.position
				_right_press_ms = Time.get_ticks_msec()
				_rmb_panning = false
			elif _right_pressed:
				var was_panning := _rmb_panning
				_right_pressed = false
				if was_panning:
					_end_pan()
					get_viewport().set_input_as_handled()
				elif mb.position.distance_to(_right_press_pos) <= DRAG_CLICK_THRESHOLD_PX and not UiStore.selected_corps_cache.is_empty():
					var target_loc := _pick_screen_pos(mb.position)
					if target_loc >= 0:
						var append_q := Input.is_key_pressed(KEY_SHIFT)
						for cid in UiStore.selected_corps_cache:
							UiStore.order_move_corps(cid, target_loc, append_q)
						get_viewport().set_input_as_handled()

	elif event is InputEventKey:
		var ke := event as InputEventKey
		if ke.pressed and not ke.echo and ke.keycode == KEY_H and not UiStore.selected_corps_cache.is_empty():
			for cid in UiStore.selected_corps_cache:
				UiStore.halt_corps(cid)
			get_viewport().set_input_as_handled()

	elif event is InputEventMouseMotion:
		var mm := event as InputEventMouseMotion
		if _right_pressed and not _is_panning and not _rmb_panning and mm.position.distance_to(_right_press_pos) > RMB_PAN_DRAG_PX:
			_rmb_panning = true
			_begin_pan(_right_press_pos)
		if _is_panning:
			_handle_mmb_drag(mm)
			get_viewport().set_input_as_handled()
		elif _left_pressed and (_marquee_dragging or mm.position.distance_to(_left_press_pos) > 10.0):
			_marquee_dragging = true
			if _corps_overlay != null and _corps_overlay.has_method("set_marquee"):
				_corps_overlay.call("set_marquee", true, _left_press_pos, mm.position)
			get_viewport().set_input_as_handled()
		else:
			_pending_hover_pos = mm.position
			_hover_dirty = true

func _handle_mmb_drag(mm: InputEventMouseMotion) -> void:
	if _pan_has_anchor:
		var cur_geo := _pick_screen_to_lon_lat(mm.position)
		if not is_nan(cur_geo.x):
			var dlon := _wrap_lon_deg(_pan_anchor_geo.x - cur_geo.x)
			var dlat := _pan_anchor_geo.y - cur_geo.y
			var max_abs_lat := maxf(absf(_pan_anchor_geo.y), absf(cur_geo.y))
			var near_pole := max_abs_lat > 75.0
			# Reject polar-crossing 180 deg flips & extreme high-lat longitude blowups (G-B2).
			if absf(dlon) <= 90.0 and not (near_pole and absf(dlon) > 25.0):
				if near_pole:
					dlon *= clampf((90.0 - max_abs_lat) / 15.0, 0.15, 1.0)
				_current_lon_deg = _wrap_lon_deg(_current_lon_deg + dlon)
				_current_lat_deg = clampf(_current_lat_deg + dlat, MIN_LAT_DEG, MAX_LAT_DEG)
				_target_lon_deg = _current_lon_deg
				_target_lat_deg = _current_lat_deg
				_apply_camera_transform(false)
				return

	# Space-limb or polar-crossing fallback: clear stale geo anchor so limb re-entry never snaps (G-B2).
	_pan_has_anchor = false
	var deg_per_px := clampf((_current_altitude / GLOBE_RADIUS) * 0.085, 0.008, 0.22)
	var cos_lat := maxf(cos(deg_to_rad(_current_lat_deg)), 0.25)
	_current_lon_deg = _wrap_lon_deg(_current_lon_deg - (mm.relative.x * deg_per_px / cos_lat))
	_current_lat_deg = clampf(_current_lat_deg + mm.relative.y * deg_per_px, MIN_LAT_DEG, MAX_LAT_DEG)
	_target_lon_deg = _current_lon_deg
	_target_lat_deg = _current_lat_deg
	_apply_camera_transform(false)

	# Seamlessly re-anchor if pointer re-enters non-polar globe surface (post-move, zero snap).
	var re_geo := _pick_screen_to_lon_lat(mm.position)
	if not is_nan(re_geo.x) and absf(re_geo.y) <= 75.0:
		_pan_anchor_geo = re_geo
		_pan_has_anchor = true

## Multiplicative zoom-to-cursor keeping hovered geographic (lon, lat) locked under the pointer.
func _zoom_to_cursor(screen_pos: Vector2, zoom_factor: float) -> void:
	var next_alt := clampf(_target_altitude * zoom_factor, MIN_ALTITUDE, MAX_ALTITUDE)
	if is_equal_approx(next_alt, _target_altitude):
		return
	var before_geo := _pick_screen_to_lon_lat_at(screen_pos, _target_lon_deg, _target_lat_deg, _target_altitude)
	if not is_nan(before_geo.x) and absf(before_geo.y) <= 82.0:
		var cand_lon := _target_lon_deg
		var cand_lat := _target_lat_deg
		var valid := true
		for _pass in range(2):
			var after_geo := _pick_screen_to_lon_lat_at(screen_pos, cand_lon, cand_lat, next_alt)
			if is_nan(after_geo.x):
				break
			var step_dlon := _wrap_lon_deg(before_geo.x - after_geo.x)
			if absf(step_dlon) > 90.0 or absf(after_geo.y) > 85.0:
				valid = false
				break
			var max_lat := maxf(absf(before_geo.y), absf(after_geo.y))
			if max_lat > 72.0:
				step_dlon *= clampf((85.0 - max_lat) / 13.0, 0.2, 1.0)
			cand_lon = _wrap_lon_deg(cand_lon + step_dlon)
			cand_lat = clampf(cand_lat + (before_geo.y - after_geo.y), MIN_LAT_DEG, MAX_LAT_DEG)
		if valid and absf(_wrap_lon_deg(cand_lon - _target_lon_deg)) <= 90.0:
			_target_lon_deg = cand_lon
			_target_lat_deg = cand_lat
	_target_altitude = next_alt
	_pending_hover_pos = screen_pos
	_hover_dirty = true

func _screen_ray_at_altitude(screen_pos: Vector2, alt: float) -> Array:
	var vp := get_viewport()
	if vp == null:
		return []
	var vp_size := vp.get_visible_rect().size
	if vp_size.x <= 1.0 or vp_size.y <= 1.0:
		return []
	var ndc_x := (screen_pos.x / vp_size.x) * 2.0 - 1.0
	var ndc_y := 1.0 - (screen_pos.y / vp_size.y) * 2.0
	var half_h := tan(deg_to_rad(fov) * 0.5)
	var half_w := half_h * (vp_size.x / vp_size.y)
	var local_dir := Vector3(ndc_x * half_w, ndc_y * half_h, -1.0).normalized()
	var xform := _camera_pose_for_altitude(alt)
	var world_dir := (xform.basis * local_dir).normalized()
	return [xform.origin, world_dir]

func _pick_screen_to_lon_lat_at(screen_pos: Vector2, focus_lon_deg: float, focus_lat_deg: float, alt: float) -> Vector2:
	if _map_renderer == null or not _map_renderer.has_method("pick_ray_at_view"):
		return Vector2(NAN, NAN)
	var ray := _screen_ray_at_altitude(screen_pos, alt)
	if ray.size() != 2:
		return Vector2(NAN, NAN)
	return _map_renderer.call("pick_ray_at_view", ray[0], ray[1], focus_lon_deg, focus_lat_deg, globe_factor_for_altitude(alt))

func _pick_screen_to_lon_lat(screen_pos: Vector2) -> Vector2:
	if _map_renderer == null or not _map_renderer.has_method("pick_world_ray_to_lon_lat"):
		return Vector2(NAN, NAN)
	var origin := project_ray_origin(screen_pos)
	var dir := project_ray_normal(screen_pos)
	return _map_renderer.call("pick_world_ray_to_lon_lat", origin, dir)

func _pick_screen_pos(screen_pos: Vector2) -> int:
	var geo := _pick_screen_to_lon_lat(screen_pos)
	if is_nan(geo.x) or is_nan(geo.y):
		return -1
	return UiStore.pick_location_at_lon_lat(geo.x, geo.y)
