extends SceneTree

## Real Vulkan visual verification for T-19 Diplomacy, Simple Peace Treaty Modal & External Market.
## Captures 1080p PNGs in EN & ES into tmp/visual-audit/t19/.

var _out_dir: String = ""

func _initialize() -> void:
	var proj_root := ProjectSettings.globalize_path("res://")
	_out_dir = proj_root.path_join("../tmp/visual-audit/t19").simplify_path()
	_run.call_deferred()

func _pump(n: int) -> void:
	for _i in range(n):
		await process_frame

func _snap(filename: String) -> void:
	await RenderingServer.frame_post_draw
	var img := root.get_texture().get_image()
	var path := _out_dir.path_join(filename)
	var err := img.save_png(path)
	if err != OK:
		printerr("T19_FAIL: save_png failed for %s (%d)" % [path, err])
		quit(1)
		return
	print("T19_SHOT | %s | %dx%d" % [path, img.get_width(), img.get_height()])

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
	ui_store.call("set_language", "en")

	# 1. Improve relations & form Military Alliance with North (3), declare war on Central Highlands (1).
	ui_store.call("improve_relations", 3)
	await _pump(6)
	ui_store.call("propose_alliance", 3)
	await _pump(6)
	ui_store.call("declare_war", 0, 1)
	await _pump(8)
	ui_store.call("_poll_now", true)

	rail.call("open_tab", 2)
	await _pump(6)
	await _snap("01_t19_blocs_en.png")

	# 2. Switch to External Market sub-tab and buy 1 batch of Infantry Weapons.
	var money_before: int = int(ui_store.get("top_bar_cache").get("money", 0))
	var dview: Control = rail.call("get_diplomacy_view")
	dview.call("set_subtab", 1)
	ui_store.call("market_trade", "infantry_weapons", true, 1)
	await _pump(8)
	ui_store.call("_poll_now", true)
	var money_after: int = int(ui_store.get("top_bar_cache").get("money", 0))
	await _snap("02_t19_market_en.png")

	# 3. Switch to Spanish and open Ornate Simple Peace Treaty Modal for Central Highlands (1).
	ui_store.call("set_language", "es")
	dview.call("set_subtab", 0)
	ui_store.call("open_peace_modal", 1)
	await _pump(8)
	await _snap("03_t19_peace_modal_es.png")

	var diplo: Dictionary = ui_store.get("diplomacy_cache")
	var blocs: Array = diplo.get("blocs", [])
	var prices: Array = diplo.get("market_prices", [])
	if blocs.size() != 7 or prices.size() != 4 or money_after >= money_before:
		printerr("T19_FAIL: blocs=%d prices=%d money=%d->%d" % [blocs.size(), prices.size(), money_before, money_after])
		quit(1)
		return

	print("T19_VULKAN PASS | blocs=%d | prices=%d | money=%d->%d | out=%s" % [blocs.size(), prices.size(), money_before, money_after, _out_dir])
	quit(0)
