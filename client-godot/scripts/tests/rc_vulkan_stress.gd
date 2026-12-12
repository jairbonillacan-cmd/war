extends SceneTree

## Release-Candidate Live Vulkan Stress, Picking Accuracy & Orphan-Leak Suite.
## Run WITHOUT --headless under real Vulkan + --gpu-validation:
##   Godot_v4.7.2-stable_win64_console.exe --path client-godot --rendering-driver vulkan --gpu-validation --script res://scripts/tests/rc_vulkan_stress.gd

const GlobeProj := preload("res://scripts/map/globe_projection.gd")

func _initialize() -> void:
	_run_suite.call_deferred()

func _run_suite() -> void:
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(Vector2i(1920, 1080))
	root.size = Vector2i(1920, 1080)

	var ui_store: Node = root.get_node_or_null("UiStore")
	var created_ui_store := false
	if ui_store == null:
		ui_store = (load("res://scripts/autoload/UiStore.gd") as Script).new()
		ui_store.name = "UiStore"
		root.add_child(ui_store)
		created_ui_store = true

	var main_scene: Node = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main_scene)
	await _pump_frames(12)

	var cam: Camera3D = main_scene.get_node("%StrategicCamera") as Camera3D
	var map_renderer: Node3D = main_scene.get_node("%MapRenderer") as Node3D
	var hud: Control = main_scene.get_node("%HudRoot") as Control
	var inspector: Control = main_scene.get_node("%LocationInspector") as Control
	var console: Control = main_scene.get_node("%DebugConsole") as Control

	var err := await _verify_picking_matrix(cam, map_renderer, ui_store)
	if not err.is_empty():
		_fail(err, ui_store)
		return

	err = await _verify_camera_torture(cam, map_renderer)
	if not err.is_empty():
		_fail(err, ui_store)
		return

	err = await _verify_ui_click_through_guard(cam, ui_store, hud, inspector, console, main_scene)
	if not err.is_empty():
		_fail(err, ui_store)
		return

	var speed5_res: Dictionary = await _verify_rapid_modes_speed5_and_l10n(ui_store, map_renderer, hud)
	if not str(speed5_res.get("err", "")).is_empty():
		_fail(str(speed5_res["err"]), ui_store)
		return

	err = await _verify_window_resize_stress(cam, ui_store, hud, inspector, console, main_scene)
	if not err.is_empty():
		_fail(err, ui_store)
		return

	# Clean shutdown orphan-node & leak verification.
	var bridge: Node = ui_store.get("bridge")
	if bridge != null:
		bridge.call("shutdown_sim")
	main_scene.queue_free()
	if created_ui_store:
		ui_store.queue_free()
	await _pump_frames(4)

	var orphans := int(Performance.get_monitor(Performance.OBJECT_ORPHAN_NODE_COUNT))
	if orphans != 0:
		push_error("RC_VULKAN_STRESS FAIL: %d orphan node(s) leaked on clean shutdown!" % orphans)
		Node.print_orphan_nodes()
		quit(20)
		return

	print("RC_VULKAN_STRESS PASS | picking=24/24 (100%%) | camera_torture=OK | click_through=BLOCKED | speed5_fps=%d (ticks=%d) | resize=1080p/1440p/720p OK | orphans=0" % [
		int(speed5_res.get("fps", 0)),
		int(speed5_res.get("ticks", 0)),
	])
	quit(0)

func _verify_picking_matrix(cam: Camera3D, map_renderer: Node3D, ui_store: Node) -> String:
	var passed := 0
	var total := 0

	# 1) Full 3D Globe (alt=40.0): 6 distinct countries + Pacific Ocean.
	var globe_cases := [
		["USA", -98.32, 39.08, -98.0, 35.0, 269],
		["BRA", -49.01, -12.35, -52.0, -14.0, 108],
		["FRA", 2.42, 46.73, 4.0, 44.0, 143],
		["JPN", 139.54, 36.79, 138.0, 35.0, 172],
		["AUS", 132.16, -23.08, 134.0, -25.0, 93],
		["ESP", -3.38, 40.04, -3.0, 40.0, 138],
		["PacificOcean", -145.0, 10.0, -145.0, 10.0, -1],
	]
	for c in globe_cases:
		total += 1
		var got := await _raycast_pick_geo(cam, map_renderer, ui_store, float(c[1]), float(c[2]), float(c[3]), float(c[4]), 40.0)
		if got != int(c[5]):
			return "Globe pick mismatch for %s: expected %d, got %d" % [c[0], int(c[5]), got]
		passed += 1

	# 2) Mid-zoom Globe->Flat transition (alt=19.5, gf ~ 0.5): Mexico + immediate neighbors.
	var mid_cases := [
		["CDMX", -99.1528, 19.2991, -98.0, 24.0, 6],
		["Monterrey", -99.8728, 25.7135, -98.0, 24.0, 0],
		["USA", -98.32, 39.08, -98.0, 30.0, 269],
		["GTM", -90.67, 15.16, -96.0, 20.0, 156],
		["BLZ", -88.74, 17.36, -96.0, 20.0, 106],
	]
	for c in mid_cases:
		total += 1
		var got := await _raycast_pick_geo(cam, map_renderer, ui_store, float(c[1]), float(c[2]), float(c[3]), float(c[4]), 19.5)
		if got != int(c[5]):
			return "Mid-transition pick mismatch for %s: expected %d, got %d" % [c[0], int(c[5]), got]
		passed += 1

	# 3) Deep close-up Flat view inside Mexico (alt=2.0 + MIN_ALTITUDE=0.75): 12 locations across all regions.
	var mex_cases := [
		["loc_monterrey", -99.8728, 25.7135, 0, 2.0],
		["loc_chihuahua", -105.7352, 28.7630, 32, 2.0],
		["loc_tijuana", -116.5128, 32.0538, 61, 2.0],
		["loc_hermosillo", -110.9832, 29.2304, 65, 2.0],
		["loc_cdmx", -99.1528, 19.2991, 6, 0.75],
		["loc_guadalajara", -103.4440, 20.5018, 44, 2.0],
		["loc_puebla", -98.3016, 18.7234, 9, 0.75],
		["loc_queretaro", -99.8600, 20.8761, 55, 2.0],
		["loc_veracruz", -96.1160, 18.6455, 17, 2.0],
		["loc_oaxaca", -97.0056, 17.1977, 22, 2.0],
		["loc_merida", -89.5592, 20.6861, 75, 2.0],
		["loc_campeche", -90.1288, 19.7019, 72, 2.0],
	]
	for c in mex_cases:
		total += 1
		var got := await _raycast_pick_geo(cam, map_renderer, ui_store, float(c[1]), float(c[2]), float(c[1]) + 0.12, float(c[2]) - 0.08, float(c[4]))
		if got != int(c[3]):
			return "Deep Mexico pick mismatch for %s (alt=%.2f): expected %d, got %d" % [c[0], float(c[4]), int(c[3]), got]
		passed += 1

	print("  [1/5] Picking Accuracy Matrix PASS: %d/%d (100%%) across 3D Globe, Transition, and Deep Mexico (incl. alt=0.75)" % [passed, total])
	return ""

func _raycast_pick_geo(cam: Camera3D, map_renderer: Node3D, ui_store: Node, target_lon: float, target_lat: float, focus_lon: float, focus_lat: float, alt: float) -> int:
	cam.call("set_view_geo_immediate", focus_lon, focus_lat, alt)
	await _pump_frames(2)
	var gf: float = float(cam.call("get_globe_factor"))
	var pn := GlobeProj.geo_to_base_point_and_normal(target_lon, target_lat, focus_lon, focus_lat, gf)
	var world_pt: Vector3 = pn[0]
	var screen_pt: Vector2 = cam.unproject_position(world_pt)
	var origin: Vector3 = cam.project_ray_origin(screen_pt)
	var dir: Vector3 = cam.project_ray_normal(screen_pt)
	var geo: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", origin, dir)
	if not is_finite(geo.x) or not is_finite(geo.y):
		return -999
	return int(ui_store.call("pick_location_at_lon_lat", geo.x, geo.y))

func _verify_camera_torture(cam: Camera3D, _map_renderer: Node3D) -> String:
	# Extreme zoom-in & zoom-out transform validity.
	for view in [[-99.15, 19.30, 0.75], [-102.0, 23.5, 42.0], [178.0, 0.0, 38.0], [0.0, 72.0, 38.0], [0.0, -72.0, 38.0]]:
		cam.call("set_view_geo_immediate", float(view[0]), float(view[1]), float(view[2]))
		await _pump_frames(1)
		var xf := cam.global_transform
		if not xf.origin.is_finite() or not xf.basis.x.is_finite() or not xf.basis.y.is_finite() or not xf.basis.z.is_finite():
			return "Camera NaN/Inf transform at view=%s" % str(view)
		if absf(xf.basis.determinant() - 1.0) > 0.01 or xf.origin.y <= 0.05:
			return "Camera flipped or clipped at view=%s (y=%.3f det=%.3f)" % [str(view), xf.origin.y, xf.basis.determinant()]

	# Antimeridian crossing drag (177 deg -> across 180 deg into negative west lon).
	cam.call("set_view_geo_immediate", 177.0, 5.0, 32.0)
	await _pump_frames(2)
	var vp_c := root.get_visible_rect().size * 0.5
	_send_mmb(cam, vp_c, true)
	var prev_lon: float = float(cam.call("get_focus_lon_deg"))
	for step in range(1, 16):
		var pos := vp_c - Vector2(float(step) * 28.0, 0.0)
		var mm := InputEventMouseMotion.new()
		mm.position = pos
		mm.relative = Vector2(-28.0, 0.0)
		cam.call("_unhandled_input", mm)
		var cur_lon: float = float(cam.call("get_focus_lon_deg"))
		var step_delta := absf(GlobeProj.wrap_lon_deg(cur_lon - prev_lon))
		if step_delta > 25.0 or not is_finite(cur_lon):
			_send_mmb(cam, pos, false)
			return "Antimeridian drag jump detected: step_delta=%.2f (%.2f -> %.2f)" % [step_delta, prev_lon, cur_lon]
		prev_lon = cur_lon
	_send_mmb(cam, vp_c - Vector2(420.0, 0.0), false)
	if float(cam.call("get_focus_lon_deg")) > 0.0:
		return "Antimeridian drag failed to cross +180 into negative longitude (final=%.2f)" % float(cam.call("get_focus_lon_deg"))

	# Near-pole drag (North +72 deg & South -72 deg) — zero 180-deg gimbal snap.
	for pole_lat in [72.0, -72.0]:
		cam.call("set_view_geo_immediate", -95.0, pole_lat, 40.0)
		await _pump_frames(1)
		_send_mmb(cam, vp_c, true)
		var p_lon: float = float(cam.call("get_focus_lon_deg"))
		for step in range(1, 10):
			var pos := vp_c + Vector2(0.0, float(step) * 26.0 * (1.0 if pole_lat > 0.0 else -1.0))
			var mm := InputEventMouseMotion.new()
			mm.position = pos
			mm.relative = Vector2(0.0, 26.0 * (1.0 if pole_lat > 0.0 else -1.0))
			cam.call("_unhandled_input", mm)
			var c_lon: float = float(cam.call("get_focus_lon_deg"))
			if absf(GlobeProj.wrap_lon_deg(c_lon - p_lon)) > 60.0:
				_send_mmb(cam, pos, false)
				return "Polar drag gimbal snap at lat=%.1f (%.2f -> %.2f)" % [pole_lat, p_lon, c_lon]
			p_lon = c_lon
		_send_mmb(cam, vp_c, false)

	print("  [2/5] Camera Edge-Case Torture PASS: zoom 0.75..42.0, antimeridian crossing, N/S polar drags smooth")
	return ""

func _verify_ui_click_through_guard(cam: Camera3D, ui_store: Node, hud: Control, inspector: Control, console: Control, main_scene: Node) -> String:
	cam.call("set_view_geo_immediate", -102.0, 23.2, 9.2)
	ui_store.call("select_location", 6) # CDMX
	await _pump_frames(4)
	ui_store.call("_poll_now", true)
	if int(ui_store.get("last_selected_location")) != 6:
		return "Precondition failed: CDMX (6) not selected before click-through guard"

	# Positive control (RC-02): click open map land away from Corps counters to prove push_input reaches StrategicCamera.
	var open_lon := -104.2
	var open_lat := 24.8
	var expected_open_id: int = ui_store.call("pick_location_at_lon_lat", open_lon, open_lat)
	var open_pn := GlobeProj.geo_to_base_point_and_normal(open_lon, open_lat, -102.0, 23.2, float(cam.call("get_globe_factor")))
	await _push_left_click(cam.unproject_position(open_pn[0] as Vector3))
	ui_store.call("_poll_now", true)
	if int(ui_store.get("last_selected_location")) != expected_open_id:
		return "Positive control failed: open-map click did not select id=%d (got %d)" % [expected_open_id, int(ui_store.get("last_selected_location"))]
	ui_store.call("select_location", 6)
	ui_store.call("set_map_mode", 0)
	await _pump_frames(4)
	ui_store.call("_poll_now", true)

	var top_bar: Control = hud.get_node("%TopBarPanel")
	var map_mode_panel: Control = hud.get_node("%MapModePanel")
	var bottom_hint: Control = hud.get_node("BottomHintBar")
	var mode_terrain_btn: Control = hud.get_node("%ModeTerrainBtn")
	if top_bar == null or map_mode_panel == null or bottom_hint == null or mode_terrain_btn == null:
		return "Missing HUD panels in click-through guard"

	var ui_targets := [
		["TopBarPanel_bg", top_bar.get_global_rect().get_center()],
		["LocationInspector_bg", inspector.get_global_rect().position + Vector2(180.0, 140.0)],
		["MapModePanel_bg", map_mode_panel.get_global_rect().position + Vector2(6.0, 6.0)],
		["ModeTerrainBtn", mode_terrain_btn.get_global_rect().get_center()],
		["BottomHintBar_bg", bottom_hint.get_global_rect().get_center()],
	]
	for t in ui_targets:
		var pt: Vector2 = t[1]
		await _push_left_click(pt)
		ui_store.call("_poll_now", true)
		var sel := int(ui_store.get("last_selected_location"))
		if sel != 6:
			return "UI CLICK-THROUGH LEAK on %s at %s: map selection changed from 6 to %d!" % [t[0], str(pt), sel]
		if str(t[0]) == "ModeTerrainBtn":
			var mode_now := int((ui_store.get("top_bar_cache") as Dictionary).get("map_mode", -1))
			if mode_now != 1:
				return "ModeTerrainBtn click did not switch map_mode to 1 (got %d)" % mode_now

	# Scroll-through (RC-01) & MMB drag-through guard over all 4 HUD panels + DebugConsole.
	var scroll_targets := [
		["TopBarPanel", top_bar.get_global_rect().get_center()],
		["LocationInspector", inspector.get_global_rect().position + Vector2(180.0, 140.0)],
		["MapModePanel", map_mode_panel.get_global_rect().get_center()],
		["BottomHintBar", bottom_hint.get_global_rect().get_center()],
	]
	for st in scroll_targets:
		var alt0: float = float(cam.call("get_altitude"))
		await _push_wheel(st[1] as Vector2, MOUSE_BUTTON_WHEEL_UP)
		await _pump_frames(3)
		var alt1: float = float(cam.call("get_altitude"))
		if absf(alt1 - alt0) > 0.01:
			return "RC-01 SCROLL-THROUGH LEAK on %s: altitude changed %.3f -> %.3f!" % [st[0], alt0, alt1]
		var lon0: float = float(cam.call("get_focus_lon_deg"))
		await _push_mmb_drag(st[1] as Vector2, Vector2(40.0, 0.0))
		if absf(GlobeProj.wrap_lon_deg(float(cam.call("get_focus_lon_deg")) - lon0)) > 0.01:
			return "MMB DRAG-THROUGH LEAK on %s!" % st[0]

	# RC-03 stale hover clearing + DebugConsole scroll guard on F1 Console open.
	ui_store.call("set_hover_location", 6)
	cam.set("_last_hover_loc", 6)
	await _pump_frames(3)
	main_scene.call("_toggle_console")
	await _pump_frames(3)
	ui_store.call("_poll_now", true)
	var hov_con := int((ui_store.get("top_bar_cache") as Dictionary).get("hovered_location", -2))
	var con_node: Control = main_scene.get_node("%DebugConsole")
	var con_alt0: float = float(cam.call("get_altitude"))
	await _push_wheel(con_node.get_global_rect().get_center(), MOUSE_BUTTON_WHEEL_UP)
	await _pump_frames(3)
	var con_alt1: float = float(cam.call("get_altitude"))
	main_scene.call("_toggle_console")
	await _pump_frames(2)
	if hov_con != -1:
		return "RC-03 STALE HOVER LEAK on console open: expected hovered_location=-1, got %d" % hov_con
	if absf(con_alt1 - con_alt0) > 0.01:
		return "RC-01 SCROLL-THROUGH LEAK on DebugConsole: altitude changed %.3f -> %.3f!" % [con_alt0, con_alt1]

	ui_store.call("set_hover_location", 61)
	cam.set("_last_hover_loc", 61)
	await _pump_frames(3)
	cam.call("set_view_geo_immediate", -99.15, 19.30, 2.2)
	await _pump_frames(3)
	ui_store.call("_poll_now", true)
	var hov_jump := int((ui_store.get("top_bar_cache") as Dictionary).get("hovered_location", -2))
	if hov_jump != -1:
		return "RC-03 STALE HOVER LEAK on set_view_geo_immediate: expected hovered_location=-1, got %d" % hov_jump

	print("  [3/5] UI Input & Hover Guard PASS: positive control, LMB/Wheel/MMB blocked on all panels, hover cleared")
	return ""

func _verify_rapid_modes_speed5_and_l10n(ui_store: Node, map_renderer: Node3D, hud: Control) -> Dictionary:
	# 15 rapid mode switches + ES/EN switches.
	for i in range(15):
		ui_store.call("set_map_mode", i % 3)
		if i % 5 == 0:
			ui_store.call("set_language", "es" if (i / 5) % 2 == 0 else "en")
		await process_frame
	ui_store.call("set_map_mode", 0)
	ui_store.call("set_language", "en")
	await _pump_frames(3)
	var rebuilds: int = int(map_renderer.call("get_label_rebuild_count"))
	if rebuilds != 1:
		return {"err": "Label rebuild churn after rapid mode/l10n switches: expected 1, got %d" % rebuilds}

	# Live Speed 5 Vulkan FPS & tick throughput check.
	ui_store.call("set_speed", 5)
	ui_store.call("set_paused", false)
	var t0 := Time.get_ticks_usec()
	await _pump_frames(30)
	var elapsed_s := float(Time.get_ticks_usec() - t0) / 1_000_000.0
	ui_store.call("set_paused", true)
	await _pump_frames(3)
	ui_store.call("_poll_now", true)
	var ticks := int((ui_store.get("top_bar_cache") as Dictionary).get("tick_count", 0))
	var live_fps := int(round(30.0 / maxf(elapsed_s, 0.001)))
	var hud_perf: String = (hud.get_node("%PerfLabel") as Label).text
	if ticks < 200:
		return {"err": "Speed 5 advanced too few ticks under Vulkan: %d" % ticks}
	if live_fps < 60:
		return {"err": "Speed 5 Vulkan FPS dropped below 60: measured %d FPS (%s)" % [live_fps, hud_perf]}

	print("  [4/5] Rapid Modes + L10N + Speed 5 PASS: rebuilds=%d | speed5_ticks=%d | live_fps=%d (%s)" % [rebuilds, ticks, live_fps, hud_perf])
	return {"err": "", "fps": live_fps, "ticks": ticks}

func _verify_window_resize_stress(cam: Camera3D, ui_store: Node, hud: Control, inspector: Control, console: Control, main_scene: Node) -> String:
	cam.call("set_view_geo_immediate", -102.0, 23.2, 9.2)
	ui_store.call("select_location", 6)
	main_scene.call("_toggle_console")
	await _pump_frames(3)

	var top_bar: Control = hud.get_node("%TopBarPanel")
	var map_mode_panel: Control = hud.get_node("%MapModePanel")
	var bottom_hint: Control = hud.get_node("BottomHintBar")
	if top_bar == null or map_mode_panel == null or bottom_hint == null:
		return "Missing HUD panels"

	for sz in [Vector2i(1920, 1080), Vector2i(2560, 1440), Vector2i(1280, 720), Vector2i(1920, 1080)]:
		DisplayServer.window_set_size(sz)
		root.size = sz
		await _pump_frames(4)
		var vp_rect := root.get_visible_rect()
		var vp_area := vp_rect.size.x * vp_rect.size.y
		var covered := 0.0
		for panel in [top_bar, map_mode_panel, bottom_hint, inspector, console]:
			var r: Rect2 = panel.get_global_rect()
			if r.position.x < -1.0 or r.position.y < -1.0 or r.end.x > vp_rect.size.x + 1.5 or r.end.y > vp_rect.size.y + 1.5:
				return "Resize %s clipped panel %s: rect=%s vs vp=%s" % [str(sz), panel.name, str(r), str(vp_rect)]
			covered += r.size.x * r.size.y
		var open_pct := 100.0 * (1.0 - covered / maxf(vp_area, 1.0))
		if sz.x >= 1920 and open_pct < 65.0:
			return "Open map viewport at %s dropped below 65%% (got %.1f%% with Console+Inspector open)" % [str(sz), open_pct]

	main_scene.call("_toggle_console")
	await _pump_frames(2)
	print("  [5/5] Window Resize Stress PASS: 1920x1080 <-> 2560x1440 <-> 1280x720 zero clipping, >= 65% open viewport")
	return ""

func _send_mmb(cam: Camera3D, pos: Vector2, pressed: bool) -> void:
	var mb := InputEventMouseButton.new()
	mb.button_index = MOUSE_BUTTON_MIDDLE
	mb.pressed = pressed
	mb.position = pos
	cam.call("_unhandled_input", mb)

func _push_left_click(pos: Vector2) -> void:
	for pressed in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT
		ev.pressed = pressed
		ev.position = pos
		ev.global_position = pos
		root.push_input(ev, true)
		await process_frame
	await _pump_frames(2)

func _push_wheel(pos: Vector2, btn: int) -> void:
	var ev := InputEventMouseButton.new()
	ev.button_index = btn
	ev.pressed = true
	ev.position = pos
	ev.global_position = pos
	root.push_input(ev, true)
	await _pump_frames(2)

func _push_mmb_drag(pos: Vector2, delta: Vector2) -> void:
	var p := InputEventMouseButton.new()
	p.button_index = MOUSE_BUTTON_MIDDLE
	p.pressed = true
	p.position = pos
	p.global_position = pos
	root.push_input(p, true)
	await process_frame
	var m := InputEventMouseMotion.new()
	m.position = pos + delta
	m.global_position = pos + delta
	m.relative = delta
	root.push_input(m, true)
	await process_frame
	var r := InputEventMouseButton.new()
	r.button_index = MOUSE_BUTTON_MIDDLE
	r.pressed = false
	r.position = pos + delta
	r.global_position = pos + delta
	root.push_input(r, true)
	await _pump_frames(2)

func _pump_frames(n: int) -> void:
	for _i in range(n):
		await process_frame

func _fail(msg: String, ui_store: Node) -> void:
	push_error("RC_VULKAN_STRESS FAIL: %s" % msg)
	var bridge: Node = ui_store.get("bridge")
	if bridge != null:
		bridge.call("shutdown_sim")
	quit(1)
