extends Node3D

@onready var ui_layer: CanvasLayer = $UiLayer
@onready var hud_root: Control = %HudRoot
@onready var debug_console: PanelContainer = %DebugConsole
@onready var strategic_camera: Camera3D = %StrategicCamera
@onready var map_renderer: Node3D = %MapRenderer
@onready var boot_splash: ColorRect = %BootSplash
@onready var main_menu: Control = %MainMenu
@onready var scenario_select: Control = %ScenarioSelect
@onready var pause_save_modal: ColorRect = %PauseSaveModal
@onready var loading_screen: Control = %LoadingScreen
@onready var campaign_briefing: ColorRect = %CampaignBriefingModal

var _screen_mode: String = "gameplay" # "splash" | "main_menu" | "scenario_select" | "loading" | "gameplay"
var _pending_briefing_bloc: String = ""
var _is_script_harness: bool = false

func _ready() -> void:
	# Strip Godot window chrome (`(DEBUG)` suffix and default Godot icon) on live desktop runs.
	if DisplayServer.get_name() != "headless":
		DisplayServer.window_set_title("Total Horizon")
		var app_icon_tex: Resource = load("res://assets/brand/logos/total_horizon_app_icon.png")
		if app_icon_tex is Texture2D:
			var icon_img: Image = (app_icon_tex as Texture2D).get_image()
			if icon_img != null and not icon_img.is_empty():
				DisplayServer.set_icon(icon_img)

	hud_root.toggle_console_requested.connect(_toggle_console)
	if hud_root.has_signal("pause_menu_requested"):
		hud_root.connect("pause_menu_requested", func() -> void: open_pause_modal("pause"))
	debug_console.visibility_changed.connect(_on_console_visibility_changed)
	_on_console_visibility_changed()
	if map_renderer != null:
		if map_renderer.has_signal("globe_factor_changed"):
			map_renderer.connect("globe_factor_changed", _on_globe_factor_changed)
		if map_renderer.has_method("get_globe_factor"):
			_on_globe_factor_changed(float(map_renderer.call("get_globe_factor")))

	boot_splash.connect("splash_finished", func() -> void: show_frontend_screen("main_menu"))
	main_menu.connect("continue_requested", _on_continue_requested)
	main_menu.connect("new_campaign_requested", func() -> void: show_frontend_screen("scenario_select"))
	main_menu.connect("load_game_requested", func() -> void: pause_save_modal.call("open_modal", "load", true))
	main_menu.connect("settings_requested", func() -> void: pause_save_modal.call("open_modal", "settings", true))
	main_menu.connect("quit_requested", func() -> void: get_tree().quit())

	scenario_select.connect("back_requested", func() -> void: show_frontend_screen("main_menu"))
	scenario_select.connect("start_campaign_requested", _on_start_campaign_requested)

	pause_save_modal.connect("modal_closed", _sync_camera_lock)
	pause_save_modal.connect("return_main_menu_requested", func() -> void: show_frontend_screen("main_menu"))
	pause_save_modal.connect("quit_requested", func() -> void: get_tree().quit())
	pause_save_modal.connect("game_loaded_enter_gameplay", func() -> void: show_frontend_screen("gameplay"))
	loading_screen.connect("loading_finished", _on_loading_finished)
	campaign_briefing.connect("briefing_closed", _sync_camera_lock)

	# Keep headless boot tests and standalone `--script` visual suites directly in gameplay unless
	# they explicitly invoke `show_frontend_screen(...)`; interactive players start at Boot Splash!
	_is_script_harness = DisplayServer.get_name() == "headless" or OS.get_cmdline_args().has("--script")
	if _is_script_harness:
		show_frontend_screen("gameplay")
	else:
		show_frontend_screen("splash")

func show_frontend_screen(screen: String) -> void:
	_screen_mode = screen
	boot_splash.visible = false
	main_menu.visible = false
	scenario_select.visible = false
	pause_save_modal.visible = false
	loading_screen.visible = false
	campaign_briefing.visible = false

	match screen:
		"splash":
			ui_layer.visible = false
			if strategic_camera != null:
				strategic_camera.call("set_menu_orbit", true)
			boot_splash.call("start_sequence")
		"main_menu":
			ui_layer.visible = false
			UiStore.set_paused(true)
			if strategic_camera != null:
				strategic_camera.call("set_menu_orbit", true)
			main_menu.call("open_menu")
		"scenario_select":
			ui_layer.visible = false
			UiStore.set_paused(true)
			if strategic_camera != null:
				strategic_camera.call("frame_mexico_selection")
			scenario_select.call("open_selection")
		"loading":
			ui_layer.visible = false
			loading_screen.call("start_loading")
		_:
			_screen_mode = "gameplay"
			ui_layer.visible = true
			if strategic_camera != null:
				strategic_camera.call("set_menu_orbit", false)
	_sync_camera_lock()

func open_pause_modal(mode: String = "pause") -> void:
	if _screen_mode != "gameplay":
		return
	pause_save_modal.call("open_modal", mode, false)
	_sync_camera_lock()

func _on_continue_requested(slot_name: String) -> void:
	UiStore.load_game(slot_name)
	_pending_briefing_bloc = ""
	if strategic_camera != null:
		strategic_camera.call("set_view_geo_immediate", -101.5, 22.8, 9.2)
	if _is_script_harness:
		show_frontend_screen("gameplay")
	else:
		show_frontend_screen("loading")

func _on_start_campaign_requested(nation_id: int, observe_mode: bool) -> void:
	UiStore.start_new_campaign(nation_id, observe_mode)
	var blocs: Array = UiStore.get_scenario_blocs()
	var bkey := ""
	if not observe_mode and nation_id >= 0 and nation_id < blocs.size():
		bkey = str(blocs[nation_id].get("key", "bloc_northeast"))
	_pending_briefing_bloc = bkey
	if strategic_camera != null:
		strategic_camera.call("set_view_geo_immediate", -101.5, 22.8, 9.2)
	if _is_script_harness:
		show_frontend_screen("gameplay")
	else:
		show_frontend_screen("loading")

func _on_loading_finished() -> void:
	show_frontend_screen("gameplay")
	if not _pending_briefing_bloc.is_empty() and not bool(campaign_briefing.get("suppress_future")):
		campaign_briefing.call("open_briefing", _pending_briefing_bloc)
		_sync_camera_lock()
	_pending_briefing_bloc = ""

func _sync_camera_lock() -> void:
	if strategic_camera == null or not strategic_camera.has_method("set_input_locked"):
		return
	var locked := (_screen_mode in ["splash", "main_menu", "loading"]) or pause_save_modal.visible or campaign_briefing.visible
	strategic_camera.call("set_input_locked", locked)

func _on_globe_factor_changed(gf: float) -> void:
	if hud_root != null and hud_root.has_method("set_globe_factor"):
		hud_root.call("set_globe_factor", gf)

func _toggle_console() -> void:
	debug_console.toggle_console()

func _on_console_visibility_changed() -> void:
	if strategic_camera != null and strategic_camera.has_method("set_console_open"):
		strategic_camera.call("set_console_open", debug_console.visible)
	if hud_root != null and hud_root.has_method("set_console_open"):
		hud_root.call("set_console_open", debug_console.visible)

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
	if pause_save_modal.visible:
		if event.keycode == KEY_ESCAPE:
			pause_save_modal.call("close_modal")
			get_viewport().set_input_as_handled()
		return
	if campaign_briefing.visible:
		return
	if _screen_mode != "gameplay":
		return

	match event.keycode:
		KEY_F5:
			UiStore.save_game("quicksave")
			get_viewport().set_input_as_handled()
		KEY_F9:
			UiStore.load_game("quicksave")
			get_viewport().set_input_as_handled()
		KEY_SPACE:
			UiStore.toggle_pause()
			get_viewport().set_input_as_handled()
		KEY_ESCAPE:
			if int(UiStore.top_bar_cache.get("selected_location", -1)) >= 0:
				UiStore.select_location(-1)
			else:
				open_pause_modal("pause")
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
