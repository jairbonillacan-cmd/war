extends SceneTree

## T-22 / v0.1.0 Release Live Vulkan Visual & Functional Verification Harness (`--gpu-validation`):
## Verifies Boot Splash, Main Menu over Live 3D Globe, 8-Bloc Scenario Selection, atomic `.kurosave`
## Save/Load OrnateModal, live Gameplay + Tabs + News Ticker at BOTH 1920x1080 and 2560x1440 in EN & ES.

const OUT_DIR := "C:/Users/jairb/Desktop/Proyectos/Estrategia Guerra/tmp/visual-audit/v01-release"

var _main: Node3D = null
var _failed: bool = false

func _initialize() -> void:
	_run.call_deferred()

func _assert_ok(cond: bool, msg: String) -> void:
	if not cond:
		push_error("V01_RELEASE ASSERT FAILED: " + msg)
		_failed = true

func _wait_frames(n: int) -> void:
	for _i in range(n):
		await process_frame

func _set_res(w: int, h: int) -> void:
	var win := get_root()
	win.content_scale_size = Vector2i(w, h)
	win.size = Vector2i(w, h)
	await _wait_frames(8)

func _capture(filename: String) -> void:
	await _wait_frames(6)
	var img := get_root().get_texture().get_image()
	_assert_ok(img != null and img.get_width() > 0, "Empty viewport image for " + filename)
	var err := img.save_png(OUT_DIR + "/" + filename)
	_assert_ok(err == OK, "Failed to save PNG: " + filename)
	print("CAPTURED: %s (%dx%d)" % [filename, img.get_width(), img.get_height()])

func _run() -> void:
	DirAccess.make_dir_recursive_absolute(OUT_DIR)
	await _wait_frames(4)

	var packed: PackedScene = load("res://scenes/main.tscn")
	_assert_ok(packed != null, "Failed to load main.tscn")
	_main = packed.instantiate() as Node3D
	get_root().add_child(_main)
	await _wait_frames(12)

	var splash: ColorRect = _main.get_node("%BootSplash")
	var menu: Control = _main.get_node("%MainMenu")
	var select: Control = _main.get_node("%ScenarioSelect")
	var modal: ColorRect = _main.get_node("%PauseSaveModal")
	var rail: Control = _main.get_node("%LeftTacticalRail")
	var cam: Camera3D = _main.get_node("%StrategicCamera")
	var ui_store: Node = get_root().get_node("/root/UiStore")

	# 1. Boot Splash (`total_horizon_logo_hero.png`) at 1920x1080 EN.
	await _set_res(1920, 1080)
	ui_store.call("set_language", "en")
	_main.call("show_frontend_screen", "splash")
	splash.call("show_stage_static", 2)
	await _capture("01_boot_splash_1080p_en.png")

	# 2. Main Menu over Live 3D Globe (1920x1080 EN).
	_main.call("show_frontend_screen", "main_menu")
	await _wait_frames(10)
	_assert_ok(menu.visible, "MainMenu must be visible")
	await _capture("02_main_menu_globe_1080p_en.png")

	# 3. 8-Bloc Scenario Selection with Bloc Dossier Card (1920x1080 ES — West / Guadalajara selected).
	ui_store.call("set_language", "es")
	_main.call("show_frontend_screen", "scenario_select")
	await _wait_frames(6)
	var blocs: Array = ui_store.call("get_scenario_blocs")
	_assert_ok(blocs.size() == 8, "Expected 8 Mexican Regional Blocs, got %d" % blocs.size())
	select.call("select_bloc", 4) # West (Guadalajara)
	await _wait_frames(10)
	_assert_ok(select.visible, "ScenarioSelect must be visible")
	await _capture("03_scenario_select_1080p_es.png")

	# 4. Start New Campaign as West (Nation 4), save to `.kurosave` manual slot, verify Save Modal at 1080p EN!
	ui_store.call("set_language", "en")
	_main.call("_on_start_campaign_requested", 4, false)
	await _wait_frames(12)
	var top_bar: Dictionary = ui_store.get("top_bar_cache")
	_assert_ok(int(top_bar.get("player_nation", -1)) == 4, "Player nation must be 4 (West)")
	_assert_ok(str(top_bar.get("player_bloc_key", "")) == "bloc_west", "Player bloc must be bloc_west")
	cam.call("set_view_geo_immediate", -101.8, 21.8, 9.0)
	ui_store.call("save_game", "manual")
	await _wait_frames(16)
	var saves: Array = ui_store.call("list_saves")
	_assert_ok(saves.size() >= 1, "Expected >= 1 .kurosave after SaveGame('manual')")
	var found_west := false
	for s in saves:
		if str(s.get("slot_name", "")) == "manual" and str(s.get("player_bloc_key", "")) == "bloc_west":
			found_west = true
	_assert_ok(found_west, "Saved manual slot did not record bloc_west preview")

	# Open Country Tab + Save/Load OrnateModal at 1080p EN.
	if rail != null and rail.has_method("open_tab"):
		rail.call("open_tab", 0)
	_main.call("open_pause_modal", "save")
	await _wait_frames(10)
	_assert_ok(modal.visible, "PauseSaveModal must be visible in save mode")
	await _capture("04_gameplay_save_modal_1080p_en.png")

	# 5. Main Menu at 2560x1440 ES — verify Continue button now appears with saved West bloc emblem & date!
	modal.call("close_modal")
	ui_store.call("set_language", "es")
	await _set_res(2560, 1440)
	_main.call("show_frontend_screen", "main_menu")
	await _wait_frames(10)
	await _capture("05_main_menu_continue_1440p_es.png")

	# 6. Active Gameplay + Country Tab + News Ticker at 2560x1440 ES (after loading manual save!).
	_main.call("_on_continue_requested", "manual")
	await _wait_frames(14)
	cam.call("set_view_geo_immediate", -101.8, 21.8, 8.8)
	if rail != null and rail.has_method("open_tab"):
		rail.call("open_tab", 0)
	ui_store.call("exec_debug_command", "fire_event mex_e1_tampico_oil_boom")
	await _wait_frames(12)
	await _capture("06_gameplay_1440p_es.png")

	# Clean up test save file so repo workspace stays spotless.
	var save_file := "C:/Users/jairb/Desktop/Proyectos/Estrategia Guerra/saves/manual.kurosave"
	if FileAccess.file_exists(save_file):
		DirAccess.remove_absolute(save_file)

	if _failed:
		print("V01_RELEASE_VULKAN FAIL")
		quit(1)
	else:
		print("V01_RELEASE_VULKAN PASS")
		quit(0)
