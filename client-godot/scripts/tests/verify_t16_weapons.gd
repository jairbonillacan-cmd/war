extends SceneTree

## Live Vulkan Visual & Gameplay Verification for T-16 (3-Axis Weapon Designer, Production Lines, Flat Stockpile).

var _out_dir: String = ""

func _initialize() -> void:
	var proj_root := ProjectSettings.globalize_path("res://")
	_out_dir = proj_root.path_join("../tmp/visual-audit/t16").simplify_path()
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

	var bridge: Node = ui_store.get("bridge")
	var ui_layer: CanvasLayer = main_scene.get_node("UiLayer")

	# Mount the reusable 3-Axis Weapon Designer inside a 420px Obsidian Brass Drawer preview (exact §6.2 width).
	var drawer := PanelContainer.new()
	drawer.position = Vector2(56.0, 52.0)
	drawer.custom_minimum_size = Vector2(420.0, 0.0)
	drawer.size = Vector2(420.0, 620.0)
	var st := StyleBoxFlat.new()
	st.bg_color = Color(0.082, 0.102, 0.133, 0.95)
	st.set_border_width_all(1)
	st.border_color = Color(0.851, 0.608, 0.220, 0.90)
	st.set_corner_radius_all(4)
	st.content_margin_left = 12.0
	st.content_margin_right = 12.0
	st.content_margin_top = 12.0
	st.content_margin_bottom = 12.0
	drawer.add_theme_stylebox_override("panel", st)
	var designer: Control = (load("res://scripts/ui/weapons_designer_view.gd") as Script).new()
	drawer.add_child(designer)
	ui_layer.add_child(drawer)

	# 1. Design "Jaguar Mk.I Tank" (4/1/1 DP), assign 2 factories, advance clock -> verify stockpile & EN layout!
	ui_store.call("set_language", "en")
	ui_store.call("design_weapon_model", 2, "Jaguar Mk.I Tank", 4, 1, 1)
	ui_store.call("set_production_factories", 1, 0)
	ui_store.call("set_production_factories", 2, 2)
	ui_store.call("set_speed", 5)
	ui_store.call("set_paused", false)
	await _pump(12)
	ui_store.call("set_paused", true)
	await _pump(6)
	ui_store.call("_poll_now", true)

	var prod: Dictionary = ui_store.get("production_cache")
	var models: Array = prod.get("models", [])
	var lines: Array = prod.get("lines", [])
	if models.size() != 3 or str((models[2] as Dictionary).get("name", "")) != "Jaguar Mk.I Tank":
		push_error("T16_VULKAN FAIL: Expected Jaguar Mk.I Tank in production_cache: %s" % str(models))
		quit(2)
		return
	var tanks: int = int((lines[2] as Dictionary).get("stockpile_current", 0))
	if tanks <= 0:
		push_error("T16_VULKAN FAIL: Expected produced Jaguar Mk.I tanks > 0, got %d" % tanks)
		quit(3)
		return

	designer.call("_select_family", 2)
	drawer.reset_size()
	await _pump(3)
	await _save("01_t16_designer_en.png")

	# 2. Switch live to Spanish and verify zero overflow/truncation!
	ui_store.call("set_language", "es")
	drawer.reset_size()
	await _pump(4)
	await _save("02_t16_designer_es.png")

	print("T16_VULKAN PASS | model=Jaguar Mk.I Tank | tanks=%d | eff=%d%% | out=%s" % [tanks, int((lines[2] as Dictionary).get("efficiency_bp", 0)) / 100, _out_dir])
	bridge.call("shutdown_sim")
	quit(0)

func _pump(n: int) -> void:
	for _i in range(n):
		await process_frame

func _save(name: String) -> void:
	await RenderingServer.frame_post_draw
	var img: Image = root.get_texture().get_image()
	img.save_png(_out_dir.path_join(name))
	print("T16_SHOT | %s | %dx%d" % [_out_dir.path_join(name), img.get_width(), img.get_height()])
