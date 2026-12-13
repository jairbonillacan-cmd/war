extends SceneTree

## v0.1.0 EU5-Grade Polish Live Vulkan Visual & Functional Verification Harness (`--gpu-validation`):
## Verifies Unified Boot Splash, Painted Main Menu, Historical Loading Mural, EU5 Mexico Scenario
## Selection, EU5 Deep-Zoom Physical-Political Transition, Unclipped Inspector + Pause Banner,
## Campaign Briefing Modal, and 1080p/1440p EN/ES scaling.

const OUT_DIR := "C:/Users/jairb/Desktop/Proyectos/Estrategia Guerra/tmp/visual-audit/eu5-polish"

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
	var loading: Control = _main.get_node("%LoadingScreen")
	var select: Control = _main.get_node("%ScenarioSelect")
	var briefing: ColorRect = _main.get_node("%CampaignBriefingModal")
	var inspector: PanelContainer = _main.get_node("%LocationInspector")
	var rail: Control = _main.get_node("%LeftTacticalRail")
	var cam: Camera3D = _main.get_node("%StrategicCamera")
	var ui_store: Node = get_root().get_node("/root/UiStore")

	# 1. Unified EU5-Style Boot Splash (1080p EN).
	await _set_res(1920, 1080)
	ui_store.call("set_language", "en")
	_main.call("show_frontend_screen", "splash")
	splash.call("show_stage_static", 2)
	await _capture("01_boot_splash_1080p_en.png")

	# 2. Painted Main Menu (1080p EN).
	_main.call("show_frontend_screen", "main_menu")
	await _wait_frames(10)
	_assert_ok(menu.visible, "MainMenu must be visible")
	await _capture("02_main_menu_painted_1080p_en.png")

	# 3. Painted Historical Loading Mural + Quote Scroll (1080p ES).
	ui_store.call("set_language", "es")
	_main.call("show_frontend_screen", "loading")
	loading.call("show_static", 0, 72.0)
	await _wait_frames(6)
	_assert_ok(loading.visible, "LoadingScreen must be visible")
	await _capture("03_loading_mural_1080p_es.png")

	# 4. EU5-Style 8-Bloc Mexico Scenario Selection (1080p ES — West / Guadalajara selected).
	_main.call("show_frontend_screen", "scenario_select")
	await _wait_frames(8)
	var blocs: Array = ui_store.call("get_scenario_blocs")
	_assert_ok(blocs.size() == 8, "Expected 8 Mexican Regional Blocs, got %d" % blocs.size())
	select.call("select_bloc", 4) # West (Guadalajara)
	await _wait_frames(10)
	_assert_ok(select.visible, "ScenarioSelect must be visible")
	await _capture("04_scenario_select_1080p_es.png")

	# 5. Start Campaign as West, zoom DEEP into Central Mexico / Veracruz (EU5 Physical-Political Transition!)
	#    with Location Inspector open (verify zero left clipping!) and GAME PAUSED ribbon visible.
	ui_store.call("set_language", "en")
	_main.call("_on_start_campaign_requested", 4, false)
	await _wait_frames(12)
	ui_store.call("set_paused", true)
	ui_store.call("set_map_mode", 0)
	cam.call("set_view_geo_immediate", -98.4, 19.3, 2.1)
	ui_store.call("select_location", 6) # CDMX
	await _wait_frames(12)
	inspector.call("snap_reveal_immediate")
	_assert_ok(inspector.offset_left >= 68.0, "Inspector clipped behind left rail: %.1f" % inspector.offset_left)
	await _capture("05_eu5_zoom_closeup_mexico_1080p_en.png")

	# 6. Campaign Start Historical Briefing Modal (1080p ES).
	ui_store.call("set_language", "es")
	cam.call("set_view_geo_immediate", -101.5, 22.8, 8.8)
	briefing.call("open_briefing", "bloc_west")
	await _wait_frames(8)
	_assert_ok(briefing.visible, "CampaignBriefingModal must be visible")
	await _capture("06_campaign_briefing_1080p_es.png")
	briefing.call("close_briefing")

	# 7. Save manual slot + verify Main Menu Continue at 2560x1440 ES!
	ui_store.call("save_game", "manual")
	await _wait_frames(14)
	await _set_res(2560, 1440)
	_main.call("show_frontend_screen", "main_menu")
	await _wait_frames(10)
	await _capture("07_main_menu_continue_1440p_es.png")

	# 8. Active Gameplay at 2560x1440 ES (mid-zoom regional Mexico + Country Tab + Pause Banner).
	_main.call("_on_continue_requested", "manual")
	await _wait_frames(12)
	cam.call("set_view_geo_immediate", -101.2, 22.2, 6.2)
	if rail != null and rail.has_method("open_tab"):
		rail.call("open_tab", 0)
	ui_store.call("select_location", 24) # Zacatecas — verify shifts right of open drawer!
	await _wait_frames(12)
	inspector.call("snap_reveal_immediate")
	_assert_ok(inspector.offset_left >= 488.0, "Inspector overlapped open drawer: %.1f" % inspector.offset_left)
	await _capture("08_gameplay_1440p_es.png")

	# Clean up test save file.
	var save_file := "C:/Users/jairb/Desktop/Proyectos/Estrategia Guerra/saves/manual.kurosave"
	if FileAccess.file_exists(save_file):
		DirAccess.remove_absolute(save_file)

	if _failed:
		print("V01_RELEASE_VULKAN FAIL")
		quit(1)
	else:
		print("V01_RELEASE_VULKAN PASS")
		quit(0)
