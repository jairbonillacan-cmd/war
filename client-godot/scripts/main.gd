extends Node3D

@onready var hud_root: Control = %HudRoot
@onready var debug_console: PanelContainer = %DebugConsole
@onready var strategic_camera: Camera3D = %StrategicCamera

func _ready() -> void:
	hud_root.toggle_console_requested.connect(_toggle_console)
	debug_console.visibility_changed.connect(_on_console_visibility_changed)
	_on_console_visibility_changed()

func _toggle_console() -> void:
	debug_console.toggle_console()

func _on_console_visibility_changed() -> void:
	if strategic_camera != null and strategic_camera.has_method("set_console_open"):
		strategic_camera.call("set_console_open", debug_console.visible)

func _unhandled_key_input(event: InputEvent) -> void:
	if not (event is InputEventKey) or not event.pressed or event.echo:
		return
	if event.keycode == KEY_F1:
		_toggle_console()
		get_viewport().set_input_as_handled()
		return
	if debug_console.visible:
		if event.keycode == KEY_ESCAPE:
			debug_console.visible = false
			get_viewport().set_input_as_handled()
		return

	match event.keycode:
		KEY_SPACE:
			UiStore.toggle_pause()
			get_viewport().set_input_as_handled()
		KEY_ESCAPE:
			UiStore.select_location(-1)
			get_viewport().set_input_as_handled()
		KEY_1:
			UiStore.set_map_mode(0)
			get_viewport().set_input_as_handled()
		KEY_2:
			UiStore.set_map_mode(1)
			get_viewport().set_input_as_handled()
		KEY_3:
			UiStore.set_map_mode(2)
			get_viewport().set_input_as_handled()
		KEY_EQUAL, KEY_KP_ADD:
			UiStore.adjust_speed(1)
			get_viewport().set_input_as_handled()
		KEY_MINUS, KEY_KP_SUBTRACT:
			UiStore.adjust_speed(-1)
			get_viewport().set_input_as_handled()
