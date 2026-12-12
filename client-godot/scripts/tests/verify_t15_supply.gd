extends SceneTree

## Live Vulkan Visual & Gameplay Verification for T-15 (Rail/Hub Supply Mode 3, War Frontline Ribbons, Assisted Frontline).

var _out_dir: String = ""

func _initialize() -> void:
	var proj_root := ProjectSettings.globalize_path("res://")
	_out_dir = proj_root.path_join("../tmp/visual-audit/t15").simplify_path()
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
	var corps_bar: Control = main_scene.get_node("%SelectedCorpsBar")
	var bridge: Node = ui_store.get("bridge")

	# 1. Supply Map Mode (3) overview across Mexico showing golden rail corridors & hub diamonds!
	ui_store.call("set_language", "en")
	ui_store.call("set_map_mode", 2)
	cam.call("set_view_geo_immediate", -101.8, 23.6, 8.8)
	await _pump(10)
	ui_store.call("_poll_now", true)
	var rail_count: int = (ui_store.get("rail_segments_cache") as Array).size()
	var hub_count: int = (ui_store.get("supply_hubs_cache") as Array).size()
	if rail_count < 10 or hub_count < 8:
		push_error("T15_VULKAN FAIL: Expected rail corridors (>=10) and supply hubs (>=8), got rails=%d hubs=%d" % [rail_count, hub_count])
		quit(2)
		return
	await _pump(2)
	await _save("01_t15_supply_rail_network_en.png")

	# 2. Declare war Northeast (0) vs North (3), select Corps 0, activate Assisted Frontline [Attack], view ribbons in Political!
	ui_store.call("set_map_mode", 0)
	ui_store.call("declare_war", 0, 3)
	ui_store.call("select_corps", PackedInt32Array([0]))
	ui_store.call("set_frontline_order", 0, 2)
	cam.call("set_view_geo_immediate", -101.2, 25.5, 6.2)
	await _pump(8)
	ui_store.call("_poll_now", true)
	var fl_count: int = (ui_store.get("frontline_segments_cache") as Array).size()
	if fl_count < 1:
		push_error("T15_VULKAN FAIL: Expected contested war frontline ribbons, got %d" % fl_count)
		quit(3)
		return
	if not corps_bar.visible:
		push_error("T15_VULKAN FAIL: SelectedCorpsBar must be visible when Corps 0 is selected")
		quit(4)
		return
	await _save("02_t15_frontline_ribbons_en.png")

	# 3. Run simulation so Assisted Frontline advances & switch to Spanish + Supply Mode 3!
	ui_store.call("set_language", "es")
	ui_store.call("set_speed", 4)
	ui_store.call("set_paused", false)
	await _pump(14)
	ui_store.call("set_paused", true)
	ui_store.call("set_map_mode", 2)
	await _pump(6)
	ui_store.call("_poll_now", true)
	await _save("03_t15_assisted_frontline_supply_es.png")

	print("T15_VULKAN PASS | rails=%d | hubs=%d | frontlines=%d | corps_bar=OK | out=%s" % [rail_count, hub_count, fl_count, _out_dir])
	bridge.call("shutdown_sim")
	quit(0)

func _pump(n: int) -> void:
	for _i in range(n):
		await process_frame

func _save(name: String) -> void:
	await RenderingServer.frame_post_draw
	var img: Image = root.get_texture().get_image()
	img.save_png(_out_dir.path_join(name))
	print("T15_SHOT | %s | %dx%d" % [_out_dir.path_join(name), img.get_width(), img.get_height()])
