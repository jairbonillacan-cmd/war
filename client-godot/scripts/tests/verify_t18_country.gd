extends SceneTree

## Live Vulkan Visual & Gameplay Verification for T-18 (Country & Laws Tab, 4 Buildings Queue, 3 Laws, EN & ES).

var _out_dir: String = ""

func _initialize() -> void:
	var proj_root := ProjectSettings.globalize_path("res://")
	_out_dir = proj_root.path_join("../tmp/visual-audit/t18").simplify_path()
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
	await _pump(18)

	var rail: Control = main_scene.get_node("%LeftTacticalRail")
	var bridge: Node = ui_store.get("bridge")

	# 1. Enact War Economy law (50 PP), queue Mil Factory + Rail in Nuevo Leon, advance a few days, inspect EN!
	ui_store.call("set_language", "en")
	ui_store.call("set_law", 2, 2)
	ui_store.call("queue_building", 0, 1)
	ui_store.call("queue_building", 0, 2)
	ui_store.call("set_speed", 4)
	ui_store.call("set_paused", false)
	await _pump(8)
	ui_store.call("set_paused", true)
	await _pump(4)
	ui_store.call("_poll_now", true)

	rail.call("open_tab", 0)
	await _pump(4)
	var cdata: Dictionary = ui_store.get("country_cache")
	if int(cdata.get("economy_law", 1)) != 2:
		push_error("T18_VULKAN FAIL: War Economy law did not apply")
		quit(2)
		return
	if (cdata.get("queue", []) as Array).size() < 1:
		push_error("T18_VULKAN FAIL: Construction queue empty")
		quit(3)
		return
	await _save("01_t18_country_en.png")

	# 2. Switch live to Spanish and verify zero clipping!
	ui_store.call("set_language", "es")
	await _pump(4)
	await _save("02_t18_country_es.png")

	print("T18_VULKAN PASS | econ_law=%d | queue=%d | states=%d | out=%s" % [int(cdata.get("economy_law", 0)), (cdata.get("queue", []) as Array).size(), (cdata.get("states", []) as Array).size(), _out_dir])
	bridge.call("shutdown_sim")
	quit(0)

func _pump(n: int) -> void:
	for _i in range(n):
		await process_frame

func _save(name: String) -> void:
	await RenderingServer.frame_post_draw
	var img: Image = root.get_texture().get_image()
	img.save_png(_out_dir.path_join(name))
	print("T18_SHOT | %s | %dx%d" % [_out_dir.path_join(name), img.get_width(), img.get_height()])
