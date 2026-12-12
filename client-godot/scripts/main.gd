extends Node3D

@onready var hud_root: Control = %HudRoot
@onready var debug_console: PanelContainer = %DebugConsole
@onready var status_label: Label = %Phase0StatusLabel

func _ready() -> void:
	hud_root.toggle_console_requested.connect(debug_console.toggle_console)
	UiStore.top_bar_updated.connect(_on_top_bar_updated)
	if not UiStore.is_bridge_ready():
		status_label.text = "TOTAL HORIZON — KuroBridge no cargada (ejecuta tools/dev-build.ps1)"
	else:
		status_label.text = "TOTAL HORIZON — Kuro Engine Fase 0 Activa\n[Espacio] Pausa  |  [1-5] Velocidad  |  [F1] Consola Debug"

func _unhandled_key_input(event: InputEvent) -> void:
	if not (event is InputEventKey) or not event.pressed or event.echo:
		return
	if event.keycode == KEY_F1:
		debug_console.toggle_console()
		get_viewport().set_input_as_handled()
		return
	if debug_console.visible:
		return

	match event.keycode:
		KEY_SPACE:
			UiStore.toggle_pause()
			get_viewport().set_input_as_handled()
		KEY_0:
			UiStore.set_paused(true)
			get_viewport().set_input_as_handled()
		KEY_1:
			UiStore.set_speed(1)
			get_viewport().set_input_as_handled()
		KEY_2:
			UiStore.set_speed(2)
			get_viewport().set_input_as_handled()
		KEY_3:
			UiStore.set_speed(3)
			get_viewport().set_input_as_handled()
		KEY_4:
			UiStore.set_speed(4)
			get_viewport().set_input_as_handled()
		KEY_5:
			UiStore.set_speed(5)
			get_viewport().set_input_as_handled()

func _on_top_bar_updated(data: Dictionary) -> void:
	if data.is_empty():
		return
	var state_str := "PAUSADO" if bool(data.get("paused", true)) else "VELOCIDAD %d" % int(data.get("speed", 0))
	status_label.text = "TOTAL HORIZON · DEVAND · KURO ENGINE\n%s  |  %s  |  Ticks: %d\n[Espacio] Pausa  |  [1-5] Velocidad  |  [F1] Consola Debug" % [
		str(data.get("date", "1900-01-01")),
		state_str,
		int(data.get("tick_count", 0)),
	]
