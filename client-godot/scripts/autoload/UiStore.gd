extends Node

## Almacén reactivo unidireccional (ADR-011) conectado al puente nativo Rust `KuroBridge`.
## Cero lógica de juego aquí: solo despacha comandos y emite señales al cambiar snapshot_version.

signal top_bar_updated(data: Dictionary)
signal console_updated(lines: PackedStringArray)
signal debug_ids_toggled(enabled: bool)

var bridge: Node = null
var last_snapshot_version: int = -1
var top_bar_cache: Dictionary = {}
var console_lines_cache: PackedStringArray = PackedStringArray()
var debug_ids_enabled: bool = false

func _ready() -> void:
	if ClassDB.class_exists("KuroBridge"):
		bridge = ClassDB.instantiate("KuroBridge")
		bridge.name = "KuroBridge"
		add_child(bridge)
		_poll_now(true)
	else:
		push_error("KuroBridge GDExtension no encontrada. Ejecuta tools/dev-build.ps1 primero.")

func _process(_delta: float) -> void:
	_poll_now(false)

func _poll_now(force: bool) -> void:
	if bridge == null:
		return
	var ver: int = bridge.call("poll_snapshot_version")
	if force or ver != last_snapshot_version:
		last_snapshot_version = ver
		top_bar_cache = bridge.call("get_top_bar_dict")
		console_lines_cache = bridge.call("get_console_lines")
		top_bar_updated.emit(top_bar_cache)
		console_updated.emit(console_lines_cache)

func toggle_pause() -> void:
	if bridge != null:
		bridge.call("toggle_pause")

func set_paused(paused: bool) -> void:
	if bridge != null:
		bridge.call("set_paused", paused)

func set_speed(speed: int) -> void:
	if bridge != null:
		bridge.call("set_speed", speed)

func set_map_mode(mode: int) -> void:
	if bridge != null:
		bridge.call("set_map_mode", mode)

func pick_location_at_uv(u: float, v: float) -> int:
	if bridge == null:
		return -1
	return bridge.call("pick_location_at_uv", u, v)

func exec_debug_command(line: String) -> String:
	var trimmed := line.strip_edges()
	if trimmed.to_lower() == "toggle_debug_ids":
		debug_ids_enabled = not debug_ids_enabled
		debug_ids_toggled.emit(debug_ids_enabled)
		return "-> debug_ids = %s" % ("ON" if debug_ids_enabled else "OFF")
	if bridge == null:
		return "[error] KuroBridge no inicializado."
	return str(bridge.call("exec_debug_command", trimmed))

func is_bridge_ready() -> bool:
	return bridge != null
