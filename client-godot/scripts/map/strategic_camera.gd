extends Camera3D

## Strategic Grand Strategy Camera (T-11 / ADR-004):
## - Smooth WASD / arrow panning and middle/right-mouse drag panning
## - Zoom-to-cursor scroll wheel driving hybrid 3D (-42 deg) <-> 2D (-85 deg) pitch & shader morph
## - Clamped Mexico theater bounds + 2-step 3D terrain hover/click picking via KuroBridge

const MIN_ALTITUDE: float = 4.5
const MAX_ALTITUDE: float = 28.5
const MIN_PITCH_DEG: float = -42.0
const MAX_PITCH_DEG: float = -85.0
const BOUND_X: float = 15.8
const BOUND_Z: float = 10.2
const SMOOTH_SPEED: float = 11.0
const DRAG_CLICK_THRESHOLD_PX: float = 6.0

@export var map_renderer_path: NodePath

var _map_renderer: Node3D = null
var _target_pos: Vector3 = Vector3(1.5, 0.0, 0.6)
var _current_pos: Vector3 = Vector3(1.5, 0.0, 0.6)
var _target_altitude: float = 19.0
var _current_altitude: float = 19.0

var _is_panning: bool = false
var _pan_anchor_world: Vector3 = Vector3.ZERO
var _left_press_pos: Vector2 = Vector2.ZERO
var _left_pressed: bool = false
var _last_hover_loc: int = -2
var _console_open: bool = false

func _ready() -> void:
	if not map_renderer_path.is_empty():
		_map_renderer = get_node_or_null(map_renderer_path)
	_apply_camera_transform()

func set_console_open(is_open: bool) -> void:
	_console_open = is_open

func _process(delta: float) -> void:
	if not _console_open:
		_handle_keyboard_pan(delta)

	var t := clampf(delta * SMOOTH_SPEED, 0.0, 1.0)
	_current_pos = _current_pos.lerp(_target_pos, t)
	_current_altitude = lerpf(_current_altitude, _target_altitude, t)
	_apply_camera_transform()

func _handle_keyboard_pan(delta: float) -> void:
	var move := Vector2.ZERO
	if Input.is_key_pressed(KEY_W) or Input.is_key_pressed(KEY_UP):
		move.y -= 1.0
	if Input.is_key_pressed(KEY_S) or Input.is_key_pressed(KEY_DOWN):
		move.y += 1.0
	if Input.is_key_pressed(KEY_A) or Input.is_key_pressed(KEY_LEFT):
		move.x -= 1.0
	if Input.is_key_pressed(KEY_D) or Input.is_key_pressed(KEY_RIGHT):
		move.x += 1.0
	if move.length_squared() > 0.0:
		move = move.normalized()
		var speed := _current_altitude * 0.95
		_target_pos.x = clampf(_target_pos.x + move.x * speed * delta, -BOUND_X, BOUND_X)
		_target_pos.z = clampf(_target_pos.z + move.y * speed * delta, -BOUND_Z, BOUND_Z)

func _apply_camera_transform() -> void:
	var zoom_progress := clampf(
		(_current_altitude - MIN_ALTITUDE) / (MAX_ALTITUDE - MIN_ALTITUDE),
		0.0,
		1.0
	)
	var pitch_deg := lerpf(MIN_PITCH_DEG, MAX_PITCH_DEG, zoom_progress)
	var pitch_rad := deg_to_rad(pitch_deg)
	var back_dist := _current_altitude / maxf(0.15, tan(-pitch_rad))

	position = Vector3(_current_pos.x, _current_altitude, _current_pos.z + back_dist)
	rotation = Vector3(pitch_rad, 0.0, 0.0)

	if _map_renderer != null and _map_renderer.has_method("set_zoom_progress"):
		_map_renderer.call("set_zoom_progress", zoom_progress)

func _unhandled_input(event: InputEvent) -> void:
	if _console_open:
		return

	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_WHEEL_UP and mb.pressed:
			_zoom_to_cursor(mb.position, -2.4)
			get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_WHEEL_DOWN and mb.pressed:
			_zoom_to_cursor(mb.position, 2.4)
			get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_MIDDLE or mb.button_index == MOUSE_BUTTON_RIGHT:
			_is_panning = mb.pressed
			if _is_panning:
				_pan_anchor_world = _ray_plane_hit(mb.position)
			get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_LEFT:
			if mb.pressed:
				_left_pressed = true
				_left_press_pos = mb.position
			elif _left_pressed:
				_left_pressed = false
				if mb.position.distance_to(_left_press_pos) <= DRAG_CLICK_THRESHOLD_PX:
					var loc_id := _pick_screen_pos(mb.position)
					UiStore.select_location(loc_id)
					get_viewport().set_input_as_handled()

	elif event is InputEventMouseMotion:
		var mm := event as InputEventMouseMotion
		if _is_panning:
			var cur_hit := _ray_plane_hit(mm.position)
			var delta_world := _pan_anchor_world - cur_hit
			_target_pos.x = clampf(_target_pos.x + delta_world.x, -BOUND_X, BOUND_X)
			_target_pos.z = clampf(_target_pos.z + delta_world.z, -BOUND_Z, BOUND_Z)
			get_viewport().set_input_as_handled()
		else:
			var loc_id := _pick_screen_pos(mm.position)
			if loc_id != _last_hover_loc:
				_last_hover_loc = loc_id
				UiStore.set_hover_location(loc_id)

func _zoom_to_cursor(screen_pos: Vector2, altitude_delta: float) -> void:
	var before_hit := _ray_plane_hit(screen_pos)
	var next_alt := clampf(_target_altitude + altitude_delta, MIN_ALTITUDE, MAX_ALTITUDE)
	if is_equal_approx(next_alt, _target_altitude):
		return
	var zoom_ratio := (next_alt - _target_altitude) / maxf(1.0, _target_altitude)
	_target_altitude = next_alt
	# Pull camera target toward cursor world point when zooming in.
	var offset := before_hit - _target_pos
	_target_pos.x = clampf(_target_pos.x - offset.x * zoom_ratio * 0.55, -BOUND_X, BOUND_X)
	_target_pos.z = clampf(_target_pos.z - offset.z * zoom_ratio * 0.55, -BOUND_Z, BOUND_Z)

func _ray_plane_hit(screen_pos: Vector2) -> Vector3:
	var origin := project_ray_origin(screen_pos)
	var dir := project_ray_normal(screen_pos)
	if dir.y >= -0.0001:
		return _target_pos
	var t := -origin.y / dir.y
	return origin + dir * maxf(0.0, t)

func _pick_screen_pos(screen_pos: Vector2) -> int:
	if _map_renderer == null or not _map_renderer.has_method("pick_world_ray_to_uv"):
		return -1
	var origin := project_ray_origin(screen_pos)
	var dir := project_ray_normal(screen_pos)
	var uv: Vector2 = _map_renderer.call("pick_world_ray_to_uv", origin, dir)
	if uv.x < 0.0 or uv.x > 1.0 or uv.y < 0.0 or uv.y > 1.0:
		return -1
	return UiStore.pick_location_at_uv(uv.x, uv.y)
