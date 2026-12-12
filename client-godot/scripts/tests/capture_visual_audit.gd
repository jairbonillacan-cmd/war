extends SceneTree

## Real Vulkan Visual Audit Capture Harness for Total Horizon (Stage A/B + Stage C Commercial UI).
## Invoke WITHOUT --headless so the real Vulkan Forward+ renderer executes shaders:
##   Godot_v4.7.2-stable_win64_console.exe --path client-godot --rendering-driver vulkan --script res://scripts/tests/capture_visual_audit.gd -- --stagec --tag=stage-c-1080p --width=1920 --height=1080
##
## Default mode saves the 7 Stage A/B frames; --stagec saves the 7 Stage C Obsidian Brass UI frames.

var _out_dir: String = ""
var _tag: String = "stage-a"
var _width: int = 1920
var _height: int = 1080
var _include_console: bool = false
var _stagec_mode: bool = false
var _captured_shots: Array[Dictionary] = []

func _initialize() -> void:
	_parse_args()
	_run_capture.call_deferred()

func _parse_args() -> void:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--tag="):
			_tag = arg.substr("--tag=".length()).strip_edges()
		elif arg.begins_with("--width="):
			_width = maxi(640, int(arg.substr("--width=".length())))
		elif arg.begins_with("--height="):
			_height = maxi(360, int(arg.substr("--height=".length())))
		elif arg.begins_with("--out="):
			_out_dir = arg.substr("--out=".length()).strip_edges()
		elif arg == "--console":
			_include_console = true
		elif arg == "--stagec":
			_stagec_mode = true

	if _out_dir.is_empty():
		var proj_root := ProjectSettings.globalize_path("res://")
		_out_dir = proj_root.path_join("../tmp/visual-audit").path_join(_tag).simplify_path()

func _run_capture() -> void:
	var mk_err := DirAccess.make_dir_recursive_absolute(_out_dir)
	if mk_err != OK:
		push_error("VISUAL_AUDIT FAIL: Could not create output dir %s (err=%d)" % [_out_dir, mk_err])
		quit(1)
		return

	var target_size := Vector2i(_width, _height)
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(target_size)
	root.size = target_size

	var ui_store: Node = root.get_node_or_null("UiStore")
	if ui_store == null:
		var ui_store_script: Script = load("res://scripts/autoload/UiStore.gd")
		if ui_store_script == null:
			push_error("VISUAL_AUDIT FAIL: Could not load UiStore.gd")
			quit(2)
			return
		ui_store = ui_store_script.new()
		ui_store.name = "UiStore"
		root.add_child(ui_store)

	var main_packed: PackedScene = load("res://scenes/main.tscn")
	if main_packed == null:
		push_error("VISUAL_AUDIT FAIL: Could not load scenes/main.tscn")
		quit(3)
		return
	var main_scene: Node = main_packed.instantiate()
	root.add_child(main_scene)

	await _pump_frames(24)

	var cam: Node = main_scene.get_node_or_null("%StrategicCamera")
	var map_renderer: Node = main_scene.get_node_or_null("%MapRenderer")
	var hud_root: Node = main_scene.get_node_or_null("%HudRoot")
	var inspector: Node = main_scene.get_node_or_null("%LocationInspector")
	var debug_console: Node = main_scene.get_node_or_null("%DebugConsole")
	if cam == null or map_renderer == null:
		push_error("VISUAL_AUDIT FAIL: Missing StrategicCamera or MapRenderer in main.tscn")
		quit(4)
		return

	var cdmx_id: int = ui_store.call("pick_location_at_lon_lat", -99.15, 19.30)
	var oax_id: int = ui_store.call("pick_location_at_lon_lat", -96.72, 17.06)
	var usa_id: int = ui_store.call("pick_location_at_lon_lat", -98.32, 39.08)
	var ver_id: int = ui_store.call("pick_location_at_lon_lat", -96.13, 19.17)

	if _stagec_mode:
		await _capture_stagec_set(ui_store, main_scene, cam, hud_root, inspector, debug_console, cdmx_id, oax_id, usa_id, ver_id)
	else:
		await _capture_default_set(ui_store, main_scene, cam, inspector, debug_console, cdmx_id, usa_id, ver_id)

	# Flush all RAM-buffered framebuffer captures to PNG AFTER capture completes so live FPS never stalls (G-B10).
	for entry in _captured_shots:
		var filename: String = str(entry["filename"])
		var img: Image = entry["image"]
		var full_path := _out_dir.path_join(filename)
		var err := img.save_png(full_path)
		if err != OK:
			push_error("VISUAL_AUDIT FAIL: save_png failed for %s (err=%d)" % [full_path, err])
		else:
			print("VISUAL_AUDIT SHOT | %s | %dx%d | fps=%s" % [full_path, img.get_width(), img.get_height(), str(entry["fps_text"])])

	var lut_us: int = int(map_renderer.call("get_last_lut_upload_us")) if map_renderer.has_method("get_last_lut_upload_us") else -1
	var lbl_rebuilds: int = int(map_renderer.call("get_label_rebuild_count")) if map_renderer.has_method("get_label_rebuild_count") else -1
	var is_16bit: bool = bool(map_renderer.call("is_heightmap_16bit")) if map_renderer.has_method("is_heightmap_16bit") else false

	if lbl_rebuilds != 1:
		push_error("VISUAL_AUDIT FAIL: Expected label_rebuilds == 1 after EN/ES toggles, got %d" % lbl_rebuilds)
		quit(5)
		return

	print("VISUAL_AUDIT PASS | mode=%s | tag=%s | size=%dx%d | out=%s | lut_us=%d | label_rebuilds=%d | h16=%s | shots=%d" % [
		"stagec" if _stagec_mode else "default",
		_tag, _width, _height, _out_dir, lut_us, lbl_rebuilds, str(is_16bit), _captured_shots.size()
	])

	var bridge: Node = ui_store.get("bridge")
	if bridge != null:
		bridge.call("shutdown_sim")
	quit(0)

func _capture_stagec_set(
	ui_store: Node,
	main_scene: Node,
	cam: Node,
	hud_root: Node,
	inspector: Node,
	debug_console: Node,
	cdmx_id: int,
	mty_id: int,
	usa_id: int,
	ver_id: int
) -> void:
	# 1) Full 3D Globe + Obsidian Brass HUD (EN)
	ui_store.call("set_language", "en")
	ui_store.call("set_map_mode", 0)
	ui_store.call("select_location", -1)
	ui_store.call("set_hover_location", -1)
	if hud_root != null and hud_root.has_method("show_audit_tooltip"):
		hud_root.call("show_audit_tooltip", "")
	_set_camera_geo(cam, -95.0, 22.0, 40.0)
	await _wait_snapshot_state(ui_store, -1, 0, 24)
	await _save_shot("01_globe_3d_hud_en.png")

	# 2) Mid-transition uncurling into North America (EN)
	_set_camera_geo(cam, -100.0, 26.0, 19.5)
	await _pump_frames(12)
	await _save_shot("02_mid_transition_north_america.png")

	# 3) Regional Mexico + compass rose + paper grain + CDMX Location Inspector (ES)
	ui_store.call("set_language", "es")
	ui_store.call("select_location", cdmx_id)
	_set_camera_geo(cam, -102.0, 23.2, 9.2)
	await _wait_snapshot_state(ui_store, cdmx_id, 0, 24)
	_snap_inspector(inspector)
	await _pump_frames(4)
	await _save_shot("03_mexico_regional_inspector_es.png")

	# 4) Deep close-up over CDMX / Central Valley + custom Obsidian Brass rich tooltip over Money pill (EN)
	ui_store.call("set_language", "en")
	_set_camera_geo(cam, -99.2, 19.5, 2.2)
	await _pump_frames(8)
	_snap_inspector(inspector)
	if hud_root != null and hud_root.has_method("show_audit_tooltip"):
		hud_root.call("show_audit_tooltip", "money")
	await _pump_frames(6)
	await _save_shot("04_mexico_deep_closeup_tooltip.png")

	# 5) Foreign USA with world_diplomatic.png emblem in Inspector (EN)
	if hud_root != null and hud_root.has_method("show_audit_tooltip"):
		hud_root.call("show_audit_tooltip", "")
	ui_store.call("select_location", usa_id)
	_set_camera_geo(cam, -98.3, 36.0, 15.0)
	await _wait_snapshot_state(ui_store, usa_id, 0, 24)
	_snap_inspector(inspector)
	await _pump_frames(4)
	await _save_shot("05_foreign_usa_modes_console.png")

	# 6) Mode 2 Terrain over Mexico with active terrain button + terrain medallion (EN)
	ui_store.call("set_map_mode", 1)
	ui_store.call("select_location", mty_id if mty_id >= 0 else cdmx_id)
	_set_camera_geo(cam, -102.5, 23.5, 9.5)
	await _wait_snapshot_state(ui_store, mty_id if mty_id >= 0 else cdmx_id, 1, 24)
	_snap_inspector(inspector)
	await _pump_frames(4)
	await _save_shot("06_mode2_terrain_mexico.png")

	# 7) Mode 3 Supply + open F1 Obsidian Brass Console overlay (EN)
	ui_store.call("set_map_mode", 2)
	ui_store.call("select_location", ver_id)
	_set_camera_geo(cam, -101.5, 22.5, 9.5)
	await _wait_snapshot_state(ui_store, ver_id, 2, 24)
	_snap_inspector(inspector)
	if debug_console != null and not debug_console.visible:
		if main_scene.has_method("_toggle_console"):
			main_scene.call("_toggle_console")
		elif debug_console.has_method("toggle_console"):
			debug_console.call("toggle_console")
	await _pump_frames(8)
	await _save_shot("07_mode3_supply_console.png")

func _capture_default_set(
	ui_store: Node,
	main_scene: Node,
	cam: Node,
	inspector: Node,
	debug_console: Node,
	cdmx_id: int,
	usa_id: int,
	ver_id: int
) -> void:
	# 1) Full 3D Earth Globe overview (EN, Political, unobstructed planet)
	ui_store.call("set_language", "en")
	ui_store.call("set_map_mode", 0)
	ui_store.call("select_location", -1)
	ui_store.call("set_hover_location", -1)
	_set_camera_geo(cam, -95.0, 22.0, 40.0)
	await _wait_snapshot_state(ui_store, -1, 0, 24)
	await _save_shot("01_globe_3d_overview_en.png")

	# 2) Mid-transition Globe <-> Flat North America uncurling (EN, Political)
	_set_camera_geo(cam, -100.0, 26.0, 19.5)
	await _pump_frames(12)
	await _save_shot("02_mid_transition_north_america.png")

	# 3) Mexico regional flat tactical view (ES, Political, CDMX selected)
	ui_store.call("set_language", "es")
	ui_store.call("select_location", cdmx_id)
	_set_camera_geo(cam, -102.0, 23.2, 9.2)
	await _wait_snapshot_state(ui_store, cdmx_id, 0, 24)
	_snap_inspector(inspector)
	await _pump_frames(4)
	await _save_shot("03_mexico_regional_es.png")

	# 4) Deep close-up over CDMX / Central Mexico with Tier-2 State labels (ES, Political)
	_set_camera_geo(cam, -99.2, 19.5, 2.2)
	await _pump_frames(12)
	await _save_shot("04_mexico_deep_closeup_cdmx.png")

	# 5) Foreign Country selection — USA in Inspector (EN, Political)
	ui_store.call("set_language", "en")
	ui_store.call("select_location", usa_id)
	_set_camera_geo(cam, -98.3, 36.0, 15.0)
	await _wait_snapshot_state(ui_store, usa_id, 0, 24)
	_snap_inspector(inspector)
	await _pump_frames(4)
	await _save_shot("05_foreign_country_usa_en.png")

	# 6) Map Mode 2: Terrain over Mexico showing subtle relief + fragment hillshade (EN)
	ui_store.call("set_map_mode", 1)
	ui_store.call("select_location", cdmx_id)
	_set_camera_geo(cam, -102.5, 23.5, 9.5)
	await _wait_snapshot_state(ui_store, cdmx_id, 1, 24)
	_snap_inspector(inspector)
	await _pump_frames(4)
	await _save_shot("06_mode2_terrain_mexico.png")

	# 7) Map Mode 3: Supply over Mexico (EN)
	ui_store.call("set_map_mode", 2)
	ui_store.call("select_location", ver_id)
	_set_camera_geo(cam, -101.5, 22.5, 9.5)
	await _wait_snapshot_state(ui_store, ver_id, 2, 24)
	_snap_inspector(inspector)
	await _pump_frames(4)
	await _save_shot("07_mode3_supply_mexico.png")

	# 8) Optional F1 console overlay shot
	if _include_console and debug_console != null:
		ui_store.call("set_map_mode", 0)
		_set_camera_geo(cam, -102.0, 23.5, 9.5)
		if main_scene.has_method("_toggle_console"):
			main_scene.call("_toggle_console")
		elif debug_console.has_method("toggle_console"):
			debug_console.call("toggle_console")
		await _pump_frames(12)
		await _save_shot("08_console_overlay.png")

func _snap_inspector(inspector: Node) -> void:
	if inspector != null and inspector.has_method("snap_reveal_immediate"):
		inspector.call("snap_reveal_immediate")

func _set_camera_geo(cam: Node, lon_deg: float, lat_deg: float, altitude: float) -> void:
	if cam.has_method("set_view_geo_immediate"):
		cam.call("set_view_geo_immediate", lon_deg, lat_deg, altitude)
		return
	cam.set("_target_lon_deg", lon_deg)
	cam.set("_current_lon_deg", lon_deg)
	cam.set("_target_lat_deg", lat_deg)
	cam.set("_current_lat_deg", lat_deg)
	cam.set("_target_altitude", altitude)
	cam.set("_current_altitude", altitude)
	if cam.has_method("_apply_camera_transform"):
		cam.call("_apply_camera_transform")

func _pump_frames(frames: int) -> void:
	for _i in range(frames):
		await process_frame

func _wait_snapshot_state(ui_store: Node, expected_sel: int, expected_mode: int, max_frames: int) -> void:
	for i in range(max_frames):
		await process_frame
		if i >= 6:
			var top: Dictionary = ui_store.get("top_bar_cache")
			if int(top.get("selected_location", -2)) == expected_sel and int(top.get("map_mode", -1)) == expected_mode:
				break
	await _pump_frames(4)

func _save_shot(filename: String) -> void:
	await RenderingServer.frame_post_draw
	var img: Image = root.get_texture().get_image()
	if img == null or img.is_empty():
		push_error("VISUAL_AUDIT FAIL: Empty framebuffer capture for %s" % filename)
		return
	var perf_lbl: Label = root.find_child("PerfLabel", true, false) as Label
	var fps_text := perf_lbl.text if perf_lbl != null else "?"
	_captured_shots.append({"filename": filename, "image": img, "fps_text": fps_text})
