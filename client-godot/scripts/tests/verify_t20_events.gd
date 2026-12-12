extends SceneTree

## Real Vulkan visual verification for T-20 Bytecode Event Engine & 3-Tier News UI (EN & ES).
## Captures Tier 2 Decision Event (with Chain badge + Effect Chips), Tier 1 Breaking News (Era I ES
## archival paper & Era IV EN orbital relay), and Tier 3 Live News Ticker into tmp/visual-audit/t20/.

var _out_dir: String = ""

func _initialize() -> void:
	var proj_root := ProjectSettings.globalize_path("res://")
	_out_dir = proj_root.path_join("../tmp/visual-audit/t20").simplify_path()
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
		printerr("T20_FAIL: save_png failed for %s (%d)" % [path, err])
		quit(1)
		return
	print("T20_SHOT | %s | %dx%d" % [path, img.get_width(), img.get_height()])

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

	# 1. Fire evt_mx_plan_san_luis (Chain 1/4 event with ScheduleEvent + chips) via F1 fire_event!
	ui_store.call("set_language", "en")
	ui_store.call("exec_debug_command", "fire_event evt_mx_plan_san_luis")
	await _pump(8)
	ui_store.call("_poll_now", true)
	await _pump(4)
	await _snap("01_t20_event_chain_en.png")

	var ev_cache: Dictionary = ui_store.get("events_cache")
	var pe: Dictionary = ev_cache.get("pending_event", {})
	if pe.is_empty():
		printerr("T20_FAIL: pending_event empty after fire_event")
		quit(1)
		return

	# 2. Choose Option 0 -> triggers linked Era I Flash Breaking News (news_mx_revolution_1910) + Ticker!
	ui_store.call("choose_event_option", int(pe.get("event_idx", 0)), 0)
	ui_store.call("set_language", "es")
	await _pump(8)
	ui_store.call("_poll_now", true)
	await _pump(4)
	await _snap("02_t20_news_era1_es.png")

	# 3. Dismiss Era I news, fire Era IV Near-Future / Frontier Breaking News in EN!
	ui_store.call("dismiss_news")
	ui_store.call("set_language", "en")
	ui_store.call("exec_debug_command", "fire_event news_mx_isthmus_maglev_2108")
	await _pump(8)
	ui_store.call("_poll_now", true)
	await _pump(4)
	await _snap("03_t20_news_era4_en.png")

	var final_ev: Dictionary = ui_store.get("events_cache")
	var ticker: Array = final_ev.get("ticker", [])
	if ticker.size() < 2:
		printerr("T20_FAIL: expected >= 2 ticker entries, got %d" % ticker.size())
		quit(1)
		return

	print("T20_VULKAN PASS | event=%s | ticker=%d | out=%s" % [str(pe.get("event_id", "")), ticker.size(), _out_dir])
	quit(0)
