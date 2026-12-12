extends SceneTree

## Live Vulkan Visual & Gameplay Verification for T-14 (Combat Forecast, Active Battle, Occupation Stripes, Alert Pills).

var _out_dir: String = ""

func _initialize() -> void:
	var proj_root := ProjectSettings.globalize_path("res://")
	_out_dir = proj_root.path_join("../tmp/visual-audit/t14").simplify_path()
	_run.call_deferred()

func _run() -> void:
	DirAccess.make_dir_recursive_absolute(_out_dir)
	var sz := Vector2i(1920, 1080)
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(sz)
	root.size = sz

	var ui_store: Node = root.get_node_or_null("UiStore")
	if ui_store == null:
		ui_store = (load("res://scripts/autoload/UiStore.gd") as Script).new()
		ui_store.name = "UiStore"
		root.add_child(ui_store)

	var main_scene: Node = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main_scene)
	await _pump(20)

	var cam: Camera3D = main_scene.get_node("%StrategicCamera")
	var fc_card: Control = main_scene.get_node("%CombatForecastCard")
	var alert_box: Control = main_scene.get_node("%AlertPills")
	var bridge: Node = ui_store.get("bridge")

	# 1. Declare war Northeast (0) vs North (3), select Corps 0 (Monterrey), hover Saltillo -> Hover Forecast Card!
	ui_store.call("set_language", "en")
	ui_store.call("declare_war", 0, 3)
	cam.call("set_view_geo_immediate", -101.2, 25.5, 6.2)
	var saltillo_id: int = ui_store.call("pick_location_at_lon_lat", -101.00, 25.43)
	ui_store.call("select_corps", PackedInt32Array([0]))
	ui_store.call("set_hover_location", saltillo_id)
	await _pump(10)
	ui_store.call("_poll_now", true)

	if not fc_card.visible:
		push_error("T14_VULKAN FAIL: CombatForecastCard not visible when hovering adjacent hostile Saltillo (%d)" % saltillo_id)
		quit(2)
		return
	if alert_box.get_child_count() < 1:
		push_error("T14_VULKAN FAIL: Expected War Declared Alert Pill in top-right stack")
		quit(3)
		return
	# Place card neatly near Saltillo for clean visual capture.
	fc_card.position = Vector2(780.0, 360.0)
	await _pump(2)
	await _save("01_t14_hover_forecast_en.png")

	# 2. Clear hover, order Corps 0 to attack Saltillo, advance days to capture Active Battle + Occupation Stripes!
	ui_store.call("set_hover_location", -1)
	ui_store.call("order_move_corps", 0, saltillo_id, false)
	ui_store.call("set_speed", 4)
	ui_store.call("set_paused", false)
	await _pump(8)
	ui_store.call("set_paused", true)
	await _pump(4)
	ui_store.call("_poll_now", true)
	ui_store.call("set_language", "es")
	await _pump(4)
	await _save("02_t14_active_battle_es.png")

	# 3. Run more days until Saltillo flips with occupation stripes & Capital Capture 10d pill!
	ui_store.call("set_speed", 5)
	ui_store.call("set_paused", false)
	await _pump(10)
	ui_store.call("set_paused", true)
	await _pump(4)
	ui_store.call("_poll_now", true)
	await _save("03_t14_occupation_stripes_es.png")

	print("T14_VULKAN PASS | saltillo=%d | forecast=OK | alerts=%d | out=%s" % [saltillo_id, alert_box.get_child_count(), _out_dir])
	bridge.call("shutdown_sim")
	quit(0)

func _pump(n: int) -> void:
	for _i in range(n):
		await process_frame

func _save(name: String) -> void:
	await RenderingServer.frame_post_draw
	var img: Image = root.get_texture().get_image()
	img.save_png(_out_dir.path_join(name))
	print("T14_SHOT | %s | %dx%d" % [_out_dir.path_join(name), img.get_width(), img.get_height()])
