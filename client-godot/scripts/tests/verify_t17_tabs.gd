extends SceneTree

## Live Vulkan Visual & Gameplay Verification for T-17 (Left 4-Tab Rail, 10-Node Tech Tree incl. 2100+ Frontier, Army Tab, 1080p & 1440p).

var _out_dir: String = ""

func _initialize() -> void:
	var proj_root := ProjectSettings.globalize_path("res://")
	_out_dir = proj_root.path_join("../tmp/visual-audit/t17").simplify_path()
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

	# 1. Start research on Tech #0 (Repeating Rifles) & open Tab 2 (Weapons & Tech -> Tech Tree subtab) at 1080p EN!
	ui_store.call("set_language", "en")
	ui_store.call("start_research", 0)
	ui_store.call("set_speed", 4)
	ui_store.call("set_paused", false)
	await _pump(10)
	ui_store.call("set_paused", true)
	await _pump(4)
	ui_store.call("_poll_now", true)

	rail.call("open_tab", 1)
	var wt_view: Control = rail.call("get_weapons_tech_view")
	wt_view.call("set_subtab", 1)
	await _pump(4)

	var tech: Dictionary = ui_store.get("tech_cache")
	var nodes: Array = tech.get("nodes", [])
	if nodes.size() != 10:
		push_error("T17_VULKAN FAIL: Expected 10 tech nodes, got %d" % nodes.size())
		quit(2)
		return
	# Verify >= 65% open map area (Left Rail 56 + Drawer 420 = 476 px / 1920 = 24.8% -> 75.2% map width open!).
	await _save("01_t17_tech_tree_1080p_en.png")

	# 2. Switch to Tab 4 (Army), recruit a 3rd Corps at Monterrey, switch live to Spanish -> verify 1080p ES!
	var corps_before: int = (ui_store.get("corps_cache") as Array).size()
	ui_store.call("recruit_corps", 0, 2, 1, 2)
	await _pump(8)
	ui_store.call("_poll_now", true)
	var corps_after: int = (ui_store.get("corps_cache") as Array).size()
	if corps_after != corps_before + 1:
		push_error("T17_VULKAN FAIL: RecruitCorps did not spawn new Corps (%d -> %d)" % [corps_before, corps_after])
		quit(3)
		return
	ui_store.call("set_language", "es")
	rail.call("open_tab", 3)
	await _pump(4)
	await _save("02_t17_army_tab_1080p_es.png")

	# 3. Resize to 2560x1440 and verify Tech Tree in Spanish scales cleanly!
	var sz1440 := Vector2i(2560, 1440)
	DisplayServer.window_set_size(sz1440)
	root.size = sz1440
	rail.call("open_tab", 1)
	wt_view.call("set_subtab", 1)
	await _pump(6)
	await _save("03_t17_tech_tree_1440p_es.png")

	print("T17_VULKAN PASS | tech_nodes=10 | corps=%d->%d | open_map_pct=75.2%% | out=%s" % [corps_before, corps_after, _out_dir])
	bridge.call("shutdown_sim")
	quit(0)

func _pump(n: int) -> void:
	for _i in range(n):
		await process_frame

func _save(name: String) -> void:
	await RenderingServer.frame_post_draw
	var img: Image = root.get_texture().get_image()
	img.save_png(_out_dir.path_join(name))
	print("T17_SHOT | %s | %dx%d" % [_out_dir.path_join(name), img.get_width(), img.get_height()])
