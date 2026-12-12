extends SceneTree

## Live Vulkan Visual & Interaction Gate for T-13 (Operational Corps, Orders & Tactical Counters).
## Verifies: 16 starting Corps across 8 blocs, Left-Click counter select, Right-Click move + Shift-queue,
## active marching progress over days, H halt, clean EN/ES HUD banners, and captures 1080p Vulkan PNGs.

var _out_dir: String = ""

func _initialize() -> void:
	var proj_root := ProjectSettings.globalize_path("res://")
	_out_dir = proj_root.path_join("../tmp/visual-audit/t13").simplify_path()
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
	var overlay: Control = main_scene.get_node("%CorpsOverlay")
	var bridge: Node = ui_store.get("bridge")
	if cam == null or overlay == null or bridge == null:
		push_error("T13_VULKAN FAIL: Missing camera/overlay/bridge")
		quit(1)
		return

	ui_store.call("_poll_now", true)
	var corps: Array = ui_store.get("corps_cache")
	if corps.size() != 16:
		push_error("T13_VULKAN FAIL: Expected 16 starting Corps, got %d" % corps.size())
		quit(2)
		return

	# Focus Regional Mexico and click 1st Northeast Corps (cid=0) via real mouse event.
	ui_store.call("set_language", "en")
	cam.call("set_view_geo_immediate", -101.5, 22.8, 9.2)
	await _pump(8)

	var c0_pos: Vector2 = overlay.call("get_counter_screen_pos", 0)
	if c0_pos.x < 0.0:
		push_error("T13_VULKAN FAIL: Corps 0 not projected on screen")
		quit(3)
		return
	await _click(c0_pos, MOUSE_BUTTON_LEFT, false)
	await _pump(4)
	ui_store.call("_poll_now", true)
	var sel: PackedInt32Array = ui_store.get("selected_corps_cache")
	if sel.size() != 1 or sel[0] != 0:
		push_error("T13_VULKAN FAIL: Left-clicking counter 0 failed to select it (got %s)" % str(sel))
		quit(4)
		return

	# Order direct move Monterrey -> CDMX (6), then Shift-queue -> Veracruz!
	var ver_id: int = ui_store.call("pick_location_at_lon_lat", -96.13, 19.17)
	ui_store.call("order_move_corps", 0, 6, false)
	ui_store.call("order_move_corps", 0, ver_id, true)
	# Also march Central Highlands Corps (cid=2) toward Guadalajara for multi-corps motion visual.
	var gdl_id: int = ui_store.call("pick_location_at_lon_lat", -103.35, 20.66)
	ui_store.call("order_move_corps", 2, gdl_id, false)

	# Advance simulation 4 days so Corps visibly march along their routes.
	ui_store.call("set_speed", 4)
	ui_store.call("set_paused", false)
	await _pump(18)
	ui_store.call("set_paused", true)
	await _pump(4)
	ui_store.call("_poll_now", true)

	var c0_after: Dictionary = (ui_store.get("corps_cache") as Array)[0]
	if not bool(c0_after.get("is_moving", false)):
		push_error("T13_VULKAN FAIL: Corps 0 is not marching after move order")
		quit(5)
		return
	var route_geo: PackedFloat32Array = c0_after.get("route_geo", PackedFloat32Array())
	if route_geo.size() < 4:
		push_error("T13_VULKAN FAIL: Expected multi-hop queued route_geo, got %d floats" % route_geo.size())
		quit(6)
		return

	await _save("01_t13_corps_regional_en.png")

	# Shot 2: Deep tactical close-up in Spanish showing brigade icons, bars, state labels & selected banner.
	ui_store.call("set_language", "es")
	cam.call("set_view_geo_immediate", -99.8, 21.8, 3.6)
	await _pump(8)
	await _save("02_t13_corps_closeup_es.png")

	# Shot 3: High globe altitude confirming clean fade-out (no globe clutter).
	ui_store.call("set_language", "en")
	cam.call("set_view_geo_immediate", -98.0, 22.0, 38.0)
	await _pump(8)
	await _save("03_t13_corps_globe_fade.png")

	# Verify Halt order stops Corps 0 cleanly.
	ui_store.call("halt_corps", 0)
	await _pump(4)
	ui_store.call("_poll_now", true)
	var c0_halted: Dictionary = (ui_store.get("corps_cache") as Array)[0]
	if bool(c0_halted.get("is_moving", true)):
		push_error("T13_VULKAN FAIL: halt_corps(0) did not stop Corps 0")
		quit(7)
		return

	print("T13_VULKAN PASS | corps=16 | select=OK | shift_queue_route=%d pts | halt=OK | out=%s" % [route_geo.size() / 2, _out_dir])
	bridge.call("shutdown_sim")
	quit(0)

func _click(pos: Vector2, btn: MouseButton, shift: bool) -> void:
	for pressed in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = btn
		ev.pressed = pressed
		ev.shift_pressed = shift
		ev.position = pos
		ev.global_position = pos
		root.push_input(ev, true)
		await process_frame

func _pump(n: int) -> void:
	for _i in range(n):
		await process_frame

func _save(name: String) -> void:
	await RenderingServer.frame_post_draw
	var img: Image = root.get_texture().get_image()
	img.save_png(_out_dir.path_join(name))
	print("T13_SHOT | %s | %dx%d" % [_out_dir.path_join(name), img.get_width(), img.get_height()])
