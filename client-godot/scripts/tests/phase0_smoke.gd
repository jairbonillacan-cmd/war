extends SceneTree

## Headless Stage A + Stage B smoke & regression suite in Godot 4.7 (G-01..G-13, G-B1..G-B12):
## Verifies KuroBridge 280-location ABI, lon/lat picking, MapRenderer all-zoom picking,
## 3-tier cached labels & horizon culling, Foreign vs Mexico Inspector, camera controls, and HUD hygiene.

const GlobeSmoke = preload("res://scripts/tests/phase0_smoke_globe.gd")
const UiSmoke = preload("res://scripts/tests/phase0_smoke_ui.gd")

func _initialize() -> void:
	_run_suite.call_deferred()

func _fail(code: int, msg: String, ui_store: Node = null) -> void:
	push_error("FAIL: %s" % msg)
	if ui_store != null and ui_store.get("bridge") != null:
		ui_store.get("bridge").call("shutdown_sim")
	quit(code)

func _poll_bridge(bridge: Node, wait_ms: int = 15) -> void:
	if wait_ms > 0:
		OS.delay_msec(wait_ms)
	bridge.call("poll_snapshot_version")

func _run_suite() -> void:
	if not ClassDB.class_exists("KuroBridge"):
		_fail(1, "KuroBridge was not registered by kuro.gdextension")
		return

	var ui_store: Node = root.get_node_or_null("UiStore")
	if ui_store == null:
		ui_store = (load("res://scripts/autoload/UiStore.gd") as Script).new()
		ui_store.name = "UiStore"
		root.add_child(ui_store)
	var bridge: Node = ui_store.get("bridge")
	if bridge == null:
		_fail(1, "UiStore failed to instantiate KuroBridge", ui_store)
		return

	var info: Dictionary = bridge.call("get_map_info_dict")
	var loc_count: int = int(info.get("location_count", 0))
	var mex_count: int = int(info.get("mexico_location_count", 0))
	var map_w: int = int(info.get("width", 0))
	var map_h: int = int(info.get("height", 0))
	if loc_count != 280 or mex_count != 84 or int(info.get("world_country_count", 0)) != 196 or map_w != 2048 or map_h != 1328 or int(info.get("world_width", 0)) != 8192 or int(info.get("world_height", 0)) != 4096:
		_fail(2, "Stage A unified map info mismatch: %s" % str(info), ui_store)
		return

	# 1. Geographic lon/lat picking: 6 Mexican cities + 6 foreign nations + 2 oceans + legacy UV fallback.
	for ct in [
		["loc_cdmx", -99.15, 19.30, "state_cdmx", "bloc_central_highlands"],
		["loc_monterrey", -99.87, 25.71, "state_nuevo_leon", "bloc_northeast"],
		["loc_guadalajara", -103.44, 20.50, "state_jalisco", "bloc_west"],
		["loc_veracruz", -96.13, 19.17, "state_veracruz", "bloc_gulf_south"],
		["loc_merida", -89.56, 20.69, "state_yucatan", "bloc_yucatan"],
		["loc_tijuana", -116.51, 32.05, "state_bc", "bloc_northwest"],
	]:
		var picked: int = bridge.call("pick_location_at_lon_lat", float(ct[1]), float(ct[2]))
		if picked < 0 or picked >= 84:
			_fail(3, "Expected Mexico pick [0..83] for %s, got %d" % [ct[0], picked], ui_store)
			return
		bridge.call("select_location", picked)
		_poll_bridge(bridge, 15)
		var insp: Dictionary = bridge.call("get_selected_location_dict")
		if bool(insp.get("is_foreign", true)) or str(insp.get("location_key", "")) != str(ct[0]) or str(insp.get("state_key", "")) != str(ct[3]) or str(insp.get("owner_key", "")) != str(ct[4]):
			_fail(4, "Mexico inspector mismatch for %s: %s" % [ct[0], str(insp)], ui_store)
			return

	var usa_id := -1
	for ft in [
		["USA", -98.32, 39.08, "country_united_states", "continent_north_america"],
		["GTM", -90.67, 15.16, "country_guatemala", "continent_north_america"],
		["BRA", -49.01, -12.35, "country_brazil", "continent_south_america"],
		["ESP", -3.38, 40.04, "country_spain", "continent_europe"],
		["JPN", 139.54, 36.79, "country_japan", "continent_asia"],
		["AUS", 132.16, -23.08, "country_australia", "continent_oceania"],
	]:
		var picked: int = bridge.call("pick_location_at_lon_lat", float(ft[1]), float(ft[2]))
		if picked < 84 or picked >= 280:
			_fail(3, "Expected foreign pick [84..279] for %s, got %d" % [ft[0], picked], ui_store)
			return
		if str(ft[0]) == "USA":
			usa_id = picked
		bridge.call("select_location", picked)
		_poll_bridge(bridge, 15)
		var insp: Dictionary = bridge.call("get_selected_location_dict")
		if not bool(insp.get("is_foreign", false)) or str(insp.get("iso_a3", "")) != str(ft[0]) or str(insp.get("location_key", "")) != str(ft[3]) or str(insp.get("continent_key", "")) != str(ft[4]):
			_fail(4, "Foreign inspector mismatch for %s: %s" % [ft[0], str(insp)], ui_store)
			return

	if int(bridge.call("pick_location_at_lon_lat", -140.0, 10.0)) != -1 or int(bridge.call("pick_location_at_lon_lat", -35.0, 25.0)) != -1:
		_fail(5, "Expected ocean lon/lat picks == -1", ui_store)
		return
	if int(bridge.call("pick_location_at_uv", 0.6053, 0.7142)) != 6 or int(bridge.call("pick_location_at_uv", 0.20, 0.80)) != -1:
		_fail(5, "Legacy pick_location_at_uv fallback check failed", ui_store)
		return

	# 2. R-11, G-09 & Stage B shader / projection contracts.
	var err := _verify_map_ids_parity(str(info.get("map_dir", "")), map_w, map_h, mex_count)
	if not err.is_empty():
		_fail(5, err, ui_store)
		return
	err = GlobeSmoke.verify_shader_contracts()
	if not err.is_empty():
		_fail(5, err, ui_store)
		return
	err = GlobeSmoke.verify_antipode_and_projection()
	if not err.is_empty():
		_fail(5, err, ui_store)
		return

	# 3. Localization parity (EN/ES) including world country + foreign UI keys.
	var en_dict: Dictionary = bridge.call("get_localization_dict", "en")
	var es_dict: Dictionary = bridge.call("get_localization_dict", "es")
	if en_dict.size() < 370 or en_dict.size() != es_dict.size():
		_fail(7, "Localization parity/size failed (en=%d, es=%d)" % [en_dict.size(), es_dict.size()], ui_store)
		return
	for k in ["loc_cdmx", "country_united_states", "continent_north_america", "ui_foreign_nation", "ui_continent", "ui_diplomatic_tier_simple", "ui_fps", "ui_close"]:
		if not en_dict.has(k) or not es_dict.has(k):
			_fail(8, "Missing localization key: %s" % k, ui_store)
			return
	err = UiSmoke.verify_theme_and_assets(en_dict, es_dict)
	if not err.is_empty():
		_fail(8, err, ui_store)
		return

	# 4. Unified 280x3 RGBA8 LUT updates across all 3 map modes.
	_poll_bridge(bridge, 5)
	var lut0: PackedByteArray = bridge.call("get_map_lut_bytes")
	if lut0.size() != 280 * 3 * 4:
		_fail(9, "Unexpected unified Color LUT size: %d" % lut0.size(), ui_store)
		return
	bridge.call("set_map_mode", 1)
	_poll_bridge(bridge, 15)
	var lut1: PackedByteArray = bridge.call("get_map_lut_bytes")
	bridge.call("set_map_mode", 2)
	_poll_bridge(bridge, 15)
	var lut2: PackedByteArray = bridge.call("get_map_lut_bytes")
	if lut0 == lut1 or lut0 == lut2:
		_fail(10, "Map modes 1/2 did not update unified Color LUT", ui_store)
		return
	bridge.call("set_map_mode", 0)
	_poll_bridge(bridge, 15)

	# 5. Live main.tscn at 1280x720: MapRenderer, Camera, 3-Tier Labels, Inspector, Console, HUD.
	root.size = Vector2i(1280, 720)
	var main_scene: Node = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main_scene)
	await _pump_frames(4)

	var map_renderer: Node = main_scene.get_node("%MapRenderer")
	var cam: Node = main_scene.get_node("%StrategicCamera")
	var hud_root: Control = main_scene.get_node("%HudRoot")
	var inspector: PanelContainer = main_scene.get_node("%LocationInspector")
	var debug_console: PanelContainer = main_scene.get_node("%DebugConsole")

	if not bool(map_renderer.call("is_heightmap_16bit")) or not bool(map_renderer.call("is_world_layer_loaded")):
		_fail(12, "MapRenderer missing 16-bit Mexico heightmap or World layer", ui_store)
		return
	err = GlobeSmoke.verify_all_zoom_picking(map_renderer, bridge)
	if not err.is_empty():
		_fail(12, err, ui_store)
		return
	err = GlobeSmoke.verify_3tier_labels(map_renderer, cam, ui_store)
	if not err.is_empty():
		_fail(13, err, ui_store)
		return

	# G-B10: stationary frames must trigger 0 redundant label transform updates.
	cam.call("set_view_geo_immediate", -102.0, 23.5, 9.5)
	var upd_before: int = int(map_renderer.call("get_label_transform_update_count"))
	await _pump_frames(5)
	var upd_after: int = int(map_renderer.call("get_label_transform_update_count"))
	if upd_after != upd_before:
		_fail(14, "G-B10 label_transform dirty gate failed: %d -> %d across 5 idle frames" % [upd_before, upd_after], ui_store)
		return

	# 5c. Mexico vs Foreign Country Inspector UI + ProgressBar StyleBoxes + COD long-name width (G-05, G-B11).
	ui_store.call("select_location", 6)
	_poll_bridge(bridge, 15)
	await _pump_frames(2)
	var ctrl_row: Control = inspector.get_node("%ControlRow")
	var sup_row: Control = inspector.get_node("%SupplyRow")
	if not ctrl_row.visible or not sup_row.visible:
		_fail(15, "Mexico Inspector hid ControlRow/SupplyRow", ui_store)
		return
	for pb in [inspector.get_node("%ControlBar") as ProgressBar, inspector.get_node("%SupplyBar") as ProgressBar]:
		var bg_sb := pb.get_theme_stylebox("background") as StyleBoxFlat
		var fill_sb := pb.get_theme_stylebox("fill") as StyleBoxFlat
		if pb.custom_minimum_size.y < 10.0 or bg_sb == null or fill_sb == null or bg_sb.bg_color == fill_sb.bg_color:
			_fail(15, "ProgressBar StyleBox/height invalid: %s" % pb.name, ui_store)
			return
	ui_store.call("select_location", usa_id)
	_poll_bridge(bridge, 15)
	await _pump_frames(2)
	if ctrl_row.visible or sup_row.visible or (inspector.get_node("%StatusBadge") as Label).text != "USA":
		_fail(15, "Foreign Inspector failed to hide Mexico bars or display USA badge", ui_store)
		return
	err = GlobeSmoke.verify_bridge_guards_and_inspector(ui_store, bridge, inspector)
	if not err.is_empty():
		_fail(15, err, ui_store)
		return

	# 5d. G-04, G-10 & G-B2: 1:1 MMB drag, antimeridian wrap, polar-crossing non-teleport, space-limb re-entry.
	err = GlobeSmoke.verify_camera_controls(cam)
	if not err.is_empty():
		_fail(16, err, ui_store)
		return

	# 5e. G-11 + VC-07: Console CloseBtn & Esc sync StrategicCamera._console_open and DebugBtn highlight.
	var dbg_btn: Button = hud_root.get_node("%DebugBtn") as Button
	main_scene.call("_toggle_console")
	if not debug_console.visible or not bool(cam.get("_console_open")) or not dbg_btn.button_pressed:
		_fail(17, "Console open failed to sync camera lock or DebugBtn toggle", ui_store)
		return
	debug_console.get_node("%CloseBtn").pressed.emit()
	if debug_console.visible or bool(cam.get("_console_open")) or dbg_btn.button_pressed:
		_fail(17, "Console CloseBtn left camera input frozen or DebugBtn pressed", ui_store)
		return
	main_scene.call("_toggle_console")
	var esc_ev := InputEventKey.new()
	esc_ev.keycode = KEY_ESCAPE
	esc_ev.pressed = true
	debug_console.call("_input", esc_ev)
	if debug_console.visible or bool(cam.get("_console_open")) or dbg_btn.button_pressed:
		_fail(17, "Escape failed to close console and unlock camera/DebugBtn", ui_store)
		return

	# 5f. G-12: Buttons FOCUS_NONE + TopBar fits 1280px EN/ES + Space pauses after mode click + Stage C UI checks.
	for btn in _collect_buttons(hud_root) + _collect_buttons(inspector) + _collect_buttons(debug_console):
		if btn.focus_mode != Control.FOCUS_NONE:
			_fail(18, "Button %s focus_mode=%d (expected FOCUS_NONE)" % [btn.name, btn.focus_mode], ui_store)
			return
	err = UiSmoke.verify_live_ui(hud_root, inspector, map_renderer, cam, ui_store, bridge, usa_id)
	if not err.is_empty():
		_fail(18, err, ui_store)
		return
	hud_root.get_node("%ObserveBadge").visible = true
	hud_root.get_node("%ChecksumLabel").visible = true
	for lang in ["en", "es"]:
		ui_store.call("set_language", lang)
		await _pump_frames(2)
		if (hud_root.get_node("%TopBarPanel") as PanelContainer).get_combined_minimum_size().x > 1280.0:
			_fail(18, "TopBarPanel overflows 1280px in %s" % lang, ui_store)
			return
	ui_store.call("set_language", "en")

	var was_paused: bool = bool(ui_store.top_bar_cache.get("paused", true))
	hud_root.get_node("%ModeTerrainBtn").pressed.emit()
	_poll_bridge(bridge, 15)
	await _pump_frames(2)
	if hud_root.get_node("%ModePoliticalBtn").button_pressed or not hud_root.get_node("%ModeTerrainBtn").button_pressed:
		_fail(18, "MapMode buttons failed mutual exclusion", ui_store)
		return
	var space_ev := InputEventKey.new()
	space_ev.keycode = KEY_SPACE
	space_ev.pressed = true
	main_scene.call("_unhandled_key_input", space_ev)
	_poll_bridge(bridge, 20)
	await _pump_frames(2)
	if bool(ui_store.top_bar_cache.get("paused", was_paused)) == was_paused:
		_fail(18, "Space key failed to toggle pause after ModeTerrainBtn click", ui_store)
		return
	ui_store.call("set_paused", true)
	ui_store.call("set_map_mode", 0)
	_poll_bridge(bridge, 15)
	await _pump_frames(2)

	# 5g. G-13: Hovering 10 locations while CDMX selected triggers 0 inspector emits & 0 hidden console redraws.
	ui_store.call("select_location", 6)
	_poll_bridge(bridge, 15)
	await _pump_frames(2)
	var sel_emits := [0]
	var sel_cb := func(_info: Dictionary): sel_emits[0] += 1
	ui_store.selected_location_updated.connect(sel_cb)
	var redraws_before: int = int(debug_console.call("get_redraw_count"))
	for h_id in range(1, 11):
		ui_store.call("set_hover_location", h_id)
		_poll_bridge(bridge, 5)
		await _pump_frames(1)
	ui_store.selected_location_updated.disconnect(sel_cb)
	if sel_emits[0] != 0 or int(debug_console.call("get_redraw_count")) != redraws_before:
		_fail(19, "Hover hygiene violation (sel_emits=%d)" % sel_emits[0], ui_store)
		return

	# 6. Speed 5 clock & debug commands.
	bridge.call("exec_debug_command", "observe")
	bridge.call("exec_debug_command", "ping 77")
	bridge.call("set_speed", 5)
	OS.delay_msec(80)
	bridge.call("set_paused", true)
	bridge.call("exec_debug_command", "dump_checksum")
	_poll_bridge(bridge, 25)

	var top1: Dictionary = bridge.call("get_top_bar_dict")
	var ticks: int = int(top1.get("tick_count", 0))
	if ticks <= 0 or not bool(top1.get("observe_mode", false)) or int(top1.get("ping_nonce", 0)) != 77:
		_fail(11, "Invalid post-simulation state: %s" % str(top1), ui_store)
		return

	print("PASS: Godot 4.7 Stage B Globe+Mexico Suite OK | locs=%d (84+196) | labels=%d/%d/%d (rebuilds=1) | l10n=%d | h16=true | G-B1..G-B12 OK | ticks=%d | chk=%s" % [
		loc_count, int(map_renderer.call("get_label_tier_count", 0)), int(map_renderer.call("get_label_tier_count", 1)),
		int(map_renderer.call("get_label_tier_count", 2)), en_dict.size(), ticks, str(top1.get("checksum")),
	])
	bridge.call("shutdown_sim")
	quit(0)

func _pump_frames(count: int) -> void:
	for _i in range(count):
		await process_frame

func _collect_buttons(node: Node) -> Array[Button]:
	var out: Array[Button] = []
	if node is Button:
		out.append(node as Button)
	for child in node.get_children():
		out.append_array(_collect_buttons(child))
	return out

func _verify_map_ids_parity(map_dir: String, w: int, h: int, mex_count: int) -> String:
	var ids_img := Image.load_from_file(map_dir.path_join("map_ids.png"))
	var r16_bytes := FileAccess.get_file_as_bytes(map_dir.path_join("map_ids.r16ui"))
	if ids_img == null or r16_bytes.size() != w * h * 2 or ids_img.get_width() != w or ids_img.get_height() != h:
		return "Missing or invalid map_ids.png / map_ids.r16ui in %s" % map_dir
	if ids_img.get_format() != Image.FORMAT_RGBA8:
		ids_img.convert(Image.FORMAT_RGBA8)
	var rgba := ids_img.get_data()
	for i in range(w * h):
		var bin_id := r16_bytes[i * 2] | (r16_bytes[i * 2 + 1] << 8)
		var p := i * 4
		if rgba[p + 3] >= 128:
			var png_id := rgba[p] | (rgba[p + 1] << 8)
			if png_id >= mex_count or png_id != bin_id:
				return "Mexico map_ids parity mismatch at pixel %d (png=%d bin=%d)" % [i, png_id, bin_id]
		elif bin_id != 65535:
			return "Ocean alpha in map_ids.png disagrees with map_ids.r16ui (%d)" % bin_id
	return ""
