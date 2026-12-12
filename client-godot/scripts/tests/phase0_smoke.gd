extends SceneTree

## Headless Stage A + Phase 2 smoke & regression suite in Godot 4.7 (G-01..G-13, R-08, R-11):
## Verifies KuroBridge 280-location ABI, lon/lat picking across Mexico + 6 world nations + ocean,
## all-zoom MapRenderer picking (flat / transition / 3D sphere), 3-tier cached labels (rebuilds == 1),
## Foreign Country vs Mexico Inspector UI, 1:1 MMB drag pan & zoom-to-cursor, console sync, and HUD hygiene.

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
	if loc_count != 280 or mex_count != 84 or int(info.get("world_country_count", 0)) != 196 or map_w != 1024 or map_h != 664 or int(info.get("world_width", 0)) != 4096 or int(info.get("world_height", 0)) != 2048:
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

	# 2. R-11 & G-09: Mexico map_ids parity + shader contracts.
	var err := _verify_map_ids_parity(str(info.get("map_dir", "")), map_w, map_h, mex_count)
	if not err.is_empty():
		_fail(5, err, ui_store)
		return
	err = _verify_shader_contracts()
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
	err = _verify_all_zoom_picking(map_renderer, bridge)
	if not err.is_empty():
		_fail(12, err, ui_store)
		return
	err = _verify_3tier_labels(map_renderer, cam, ui_store)
	if not err.is_empty():
		_fail(13, err, ui_store)
		return

	# 5c. Mexico vs Foreign Country Inspector UI + ProgressBar StyleBoxes (G-05).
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

	# 5d. G-04 & G-10: 1:1 MMB drag pan, RMB non-pan, zoom-to-cursor lock.
	err = _verify_camera_controls(cam)
	if not err.is_empty():
		_fail(16, err, ui_store)
		return

	# 5e. G-11: Console CloseBtn & Esc sync StrategicCamera._console_open.
	main_scene.call("_toggle_console")
	if not debug_console.visible or not bool(cam.get("_console_open")):
		_fail(17, "Console open failed to sync camera lock", ui_store)
		return
	debug_console.get_node("%CloseBtn").pressed.emit()
	if debug_console.visible or bool(cam.get("_console_open")):
		_fail(17, "Console CloseBtn left camera input frozen", ui_store)
		return
	main_scene.call("_toggle_console")
	var esc_ev := InputEventKey.new()
	esc_ev.keycode = KEY_ESCAPE
	esc_ev.pressed = true
	debug_console.call("_input", esc_ev)
	if debug_console.visible or bool(cam.get("_console_open")):
		_fail(17, "Escape failed to close console and unlock camera", ui_store)
		return

	# 5f. G-12: Buttons FOCUS_NONE + TopBar fits 1280px EN/ES + Space pauses after mode click.
	for btn in _collect_buttons(hud_root) + _collect_buttons(inspector):
		if btn.focus_mode != Control.FOCUS_NONE:
			_fail(18, "Button %s focus_mode=%d (expected FOCUS_NONE)" % [btn.name, btn.focus_mode], ui_store)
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

	print("PASS: Godot 4.7 Stage A Globe+Mexico Suite OK | locs=%d (84+196) | labels=%d/%d/%d (rebuilds=1) | l10n=%d | h16=true | flat+mid+sphere pick OK | G-03..G-13 OK | ticks=%d | chk=%s" % [
		loc_count, int(map_renderer.call("get_label_tier_count", 0)), int(map_renderer.call("get_label_tier_count", 1)),
		int(map_renderer.call("get_label_tier_count", 2)), en_dict.size(), ticks, str(top1.get("checksum")),
	])
	bridge.call("shutdown_sim")
	quit(0)

func _verify_all_zoom_picking(map_renderer: Node, bridge: Node) -> String:
	map_renderer.call("set_camera_view", -102.0, 23.5, 6.0, 0.0)
	for rc in [["loc_cdmx", -99.15, 19.30, 6], ["loc_veracruz", -96.13, 19.17, 17], ["loc_sierra_occidental_n", -107.70, 27.60, 80], ["loc_sierra_sur", -100.35, 17.55, 83]]:
		var target: Vector3 = map_renderer.call("geo_to_surface_point", float(rc[1]), float(rc[2]), true)
		var origin := target + Vector3(0.0, 4.0, 3.0)
		var geo: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", origin, (target - origin).normalized())
		if is_nan(geo.x) or int(bridge.call("pick_location_at_lon_lat", geo.x, geo.y)) != int(rc[3]):
			return "Flat ray pick mismatch for %s (geo=%s)" % [rc[0], str(geo)]

	map_renderer.call("set_camera_view", -99.0, 25.0, 19.5, 0.5)
	for mc in [[-99.15, 19.30], [-98.32, 39.08], [-90.67, 15.16]]:
		var target: Vector3 = map_renderer.call("geo_to_surface_point", float(mc[0]), float(mc[1]), false)
		var origin := Vector3(0.0, 19.5, 4.0)
		var geo: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", origin, (target - origin).normalized())
		if is_nan(geo.x) or absf(geo.x - float(mc[0])) > 0.05 or absf(geo.y - float(mc[1])) > 0.05:
			return "Mid-transition Newton pick error for (%.2f, %.2f): got %s" % [mc[0], mc[1], str(geo)]

	map_renderer.call("set_camera_view", -75.0, 15.0, 40.0, 1.0)
	for sc in [[-98.32, 39.08, 269], [-49.01, -12.35, 108]]:
		var target: Vector3 = map_renderer.call("geo_to_surface_point", float(sc[0]), float(sc[1]), false)
		var origin := Vector3(0.0, 40.0, 0.0)
		var geo: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", origin, (target - origin).normalized())
		if is_nan(geo.x) or int(bridge.call("pick_location_at_lon_lat", geo.x, geo.y)) != int(sc[2]):
			return "3D Sphere ray pick mismatch for id=%d (geo=%s)" % [sc[2], str(geo)]
	var miss: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", Vector3(0.0, 40.0, 0.0), Vector3(0.8, -0.2, 0.0).normalized())
	return "Expected NAN on space ray, got %s" % str(miss) if not is_nan(miss.x) else ""

func _verify_3tier_labels(map_renderer: Node, cam: Node, ui_store: Node) -> String:
	var t0: int = int(map_renderer.call("get_label_tier_count", 0))
	var t1: int = int(map_renderer.call("get_label_tier_count", 1))
	var t2: int = int(map_renderer.call("get_label_tier_count", 2))
	if t0 < 10 or t1 != 8 or t2 != 32:
		return "Unexpected 3-tier label counts: %d/%d/%d" % [t0, t1, t2]

	var labels_root: Node3D = map_renderer.get_node("CachedMapLabels")
	var tiers: PackedInt32Array = map_renderer.get("_label_tiers")
	cam.call("set_view_geo_immediate", -95.0, 22.0, 40.0)
	var v_g := _count_visible_by_tier(labels_root, tiers)
	if v_g[0] < 1 or v_g[1] != 0 or v_g[2] != 0:
		return "Globe tier visibility invalid at alt=40: %s" % str(v_g)
	cam.call("set_view_geo_immediate", -102.0, 23.5, 9.2)
	var v_r := _count_visible_by_tier(labels_root, tiers)
	if v_r[0] != 0 or v_r[1] != 8 or v_r[2] != 0:
		return "Regional tier visibility invalid at alt=9.2: %s" % str(v_r)
	cam.call("set_view_geo_immediate", -99.2, 19.5, 2.2)
	var v_d := _count_visible_by_tier(labels_root, tiers)
	if v_d[0] != 0 or v_d[1] != 0 or v_d[2] < 10:
		return "Deep close-up tier visibility invalid at alt=2.2: %s" % str(v_d)

	ui_store.call("set_language", "es")
	var has_es := false
	for child in labels_root.get_children():
		if (child as Label3D).text == "ALTIPLANO CENTRAL":
			has_es = true
	ui_store.call("set_language", "en")
	if not has_es or int(map_renderer.call("get_label_rebuild_count")) != 1:
		return "In-place EN/ES label update failed (has_es=%s, rebuilds=%d)" % [str(has_es), int(map_renderer.call("get_label_rebuild_count"))]
	return ""

func _count_visible_by_tier(labels_root: Node3D, tiers: PackedInt32Array) -> Array[int]:
	var counts: Array[int] = [0, 0, 0]
	var children := labels_root.get_children()
	for i in range(mini(children.size(), tiers.size())):
		if (children[i] as Label3D).visible:
			counts[clampi(tiers[i], 0, 2)] += 1
	return counts

func _verify_camera_controls(cam: Node) -> String:
	cam.call("set_view_geo_immediate", -102.0, 23.5, 10.0)
	var anchor: Vector2 = cam.call("_pick_screen_to_lon_lat", Vector2(640.0, 360.0))
	var second: Vector2 = cam.call("_pick_screen_to_lon_lat", Vector2(740.0, 360.0))
	var mmb := InputEventMouseButton.new()
	mmb.button_index = MOUSE_BUTTON_MIDDLE
	mmb.pressed = true
	mmb.position = Vector2(640.0, 360.0)
	cam.call("_unhandled_input", mmb)
	for _m in range(10):
		var mm := InputEventMouseMotion.new()
		mm.position = Vector2(740.0, 360.0)
		cam.call("_unhandled_input", mm)
	mmb.pressed = false
	mmb.position = Vector2(740.0, 360.0)
	cam.call("_unhandled_input", mmb)
	var actual_dlon: float = float(cam.call("get_focus_lon_deg")) - (-102.0)
	if absf(actual_dlon - (anchor.x - second.x)) > 0.08:
		return "MMB 1:1 pan accumulation bug: actual=%.4f expected=%.4f" % [actual_dlon, anchor.x - second.x]

	var lon_before: float = float(cam.call("get_focus_lon_deg"))
	var rmb := InputEventMouseButton.new()
	rmb.button_index = MOUSE_BUTTON_RIGHT
	rmb.pressed = true
	rmb.position = Vector2(640.0, 360.0)
	cam.call("_unhandled_input", rmb)
	if bool(cam.get("_is_panning")) or not is_equal_approx(float(cam.call("get_focus_lon_deg")), lon_before):
		return "Right-click must NOT start panning (reserved for Phase 3 orders)"

	for start_alt in [10.0, 20.0]:
		cam.call("set_view_geo_immediate", -102.0, 23.5, start_alt)
		var pt := Vector2(820.0, 260.0)
		var z_before: Vector2 = cam.call("_pick_screen_to_lon_lat_at", pt, cam.get("_target_lon_deg"), cam.get("_target_lat_deg"), cam.get("_target_altitude"))
		var wh := InputEventMouseButton.new()
		wh.button_index = MOUSE_BUTTON_WHEEL_UP
		wh.pressed = true
		wh.position = pt
		cam.call("_unhandled_input", wh)
		var z_after: Vector2 = cam.call("_pick_screen_to_lon_lat_at", pt, cam.get("_target_lon_deg"), cam.get("_target_lat_deg"), cam.get("_target_altitude"))
		if is_nan(z_before.x) or is_nan(z_after.x) or absf(z_before.x - z_after.x) > 0.15 or absf(z_before.y - z_after.y) > 0.15:
			return "Zoom-to-cursor drift at alt=%.1f: before=%s after=%s" % [start_alt, str(z_before), str(z_after)]
	return ""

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

func _verify_shader_contracts() -> String:
	var src := FileAccess.get_file_as_string("res://shaders/map_surface.gdshader")
	if src.is_empty():
		return "Could not read res://shaders/map_surface.gdshader"
	for needle in ["lut_tex : source_color", "secondary_sample.a > 0.5", "loc_id >= location_count", "world_ids_tex", "globe_factor"]:
		if not src.contains(needle):
			return "map_surface.gdshader missing required contract '%s'" % needle
	return ""
