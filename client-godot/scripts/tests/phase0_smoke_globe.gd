extends RefCounted

## Stage B Globe, Camera, Label & Visual-Contract Regression Suite (G-B1..G-B12).
## Invoked by `res://scripts/tests/phase0_smoke.gd` to keep both smoke scripts well under 450 LOC.

const GlobeProj = preload("res://scripts/map/globe_projection.gd")

static func verify_shader_contracts() -> String:
	var src := FileAccess.get_file_as_string("res://shaders/map_surface.gdshader")
	if src.is_empty():
		return "Could not read res://shaders/map_surface.gdshader"
	for needle in [
		"lut_tex : source_color",
		"secondary_sample.a > 0.5",
		"loc_id >= location_count",
		"world_ids_tex",
		"globe_factor",
		"length(n_raw) > 1e-4",
		"select_rim * 0.85",
		"COAST_ZERO",
		"max(w_shore, m_shore)",
	]:
		if not src.contains(needle):
			return "map_surface.gdshader missing required contract '%s'" % needle
	if src.contains("0.24 + select_rim"):
		return "A-01 regression: shader mixes 24%% yellow into selected interior"
	if src.contains("w_shore * 0.5"):
		return "G-B6 regression: shader halves w_shore inside mex_box_fade"
	return ""

static func verify_antipode_and_projection() -> String:
	# G-B1: exact antipode at globe_factor=0.5 must produce finite unit normal (never NaN).
	var anti := GlobeProj.geo_to_base_point_and_normal(85.0, -22.0, -95.0, 22.0, 0.5)
	var p_anti: Vector3 = anti[0]
	var n_anti: Vector3 = anti[1]
	if not p_anti.is_finite() or not n_anti.is_finite() or absf(n_anti.length() - 1.0) > 0.01:
		return "G-B1 antipode g=0.5 NaN/non-unit normal: p=%s n=%s" % [str(p_anti), str(n_anti)]

	# G-B1: high-latitude focus_lat (>87.1 deg) must keep exact unit n_sphere matching shader.
	var hi := GlobeProj.geo_to_base_point_and_normal(-95.0, 89.0, -95.0, 89.0, 1.0)
	var n_hi: Vector3 = hi[2]
	if not n_hi.is_finite() or absf(n_hi.length() - 1.0) > 1e-4:
		return "G-B1 high-lat n_sphere non-unit: %s (len=%.6f)" % [str(n_hi), n_hi.length()]
	return ""

static func verify_all_zoom_picking(map_renderer: Node, bridge: Node) -> String:
	# Flat regional (alt=6.0) + deep close-up (alt=0.75) exact analytical picking (G-B9).
	for alt in [6.0, 0.75]:
		map_renderer.call("set_camera_view", -99.15, 19.30, alt, 0.0)
		for rc in [
			["loc_cdmx", -99.15, 19.30, 6],
			["loc_veracruz", -96.13, 19.17, 17],
			["loc_sierra_occidental_n", -107.70, 27.60, 80],
			["loc_sierra_sur", -100.35, 17.55, 83],
		]:
			var target: Vector3 = map_renderer.call("geo_to_surface_point", float(rc[1]), float(rc[2]), true)
			var pose := GlobeProj.camera_pose_for_altitude(alt)
			var origin := target + Vector3(0.0, alt, pose.origin.z)
			var geo: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", origin, (target - origin).normalized())
			if is_nan(geo.x) or int(bridge.call("pick_location_at_lon_lat", geo.x, geo.y)) != int(rc[3]):
				return "Flat ray pick mismatch at alt=%.2f for %s (geo=%s)" % [alt, rc[0], str(geo)]

	# Mid-transition Newton picking + back-face rejection (G-B9).
	map_renderer.call("set_camera_view", -99.0, 25.0, 19.5, 0.5)
	for mc in [[-99.15, 19.30], [-98.32, 39.08], [-90.67, 15.16]]:
		var target: Vector3 = map_renderer.call("geo_to_surface_point", float(mc[0]), float(mc[1]), false)
		var origin := Vector3(0.0, 19.5, 4.0)
		var geo: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", origin, (target - origin).normalized())
		if is_nan(geo.x) or absf(geo.x - float(mc[0])) > 0.03 or absf(geo.y - float(mc[1])) > 0.03:
			return "Mid-transition Newton pick error for (%.2f, %.2f): got %s" % [mc[0], mc[1], str(geo)]

	# Back-facing ray striking from beneath/inside the curved shell MUST return NAN (G-B9).
	var bf_hit := GlobeProj.pick_transition_ray(Vector3(0.0, -5.0, 0.0), Vector3(0.0, 1.0, 0.0), -99.0, 25.0, 0.5)
	if not is_nan(bf_hit.x):
		return "G-B9 pick_transition_ray accepted back-facing hit: %s" % str(bf_hit)
	var graze_miss := GlobeProj.pick_transition_ray(Vector3(0.0, 19.5, 0.0), Vector3(0.95, 0.25, 0.0).normalized(), -99.0, 25.0, 0.5)
	if not is_nan(graze_miss.x):
		return "G-B9 pick_transition_ray accepted sky-grazing miss: %s" % str(graze_miss)

	# 3D Sphere picking + antimeridian +-180 deg pick + space miss.
	map_renderer.call("set_camera_view", -75.0, 15.0, 40.0, 1.0)
	for sc in [[-98.32, 39.08, 269], [-49.01, -12.35, 108]]:
		var target: Vector3 = map_renderer.call("geo_to_surface_point", float(sc[0]), float(sc[1]), false)
		var geo: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", Vector3(0.0, 40.0, 0.0), (target - Vector3(0.0, 40.0, 0.0)).normalized())
		if is_nan(geo.x) or int(bridge.call("pick_location_at_lon_lat", geo.x, geo.y)) != int(sc[2]):
			return "3D Sphere ray pick mismatch for id=%d (geo=%s)" % [sc[2], str(geo)]

	map_renderer.call("set_camera_view", 179.0, -18.0, 40.0, 1.0)
	for am_lon in [179.5, -179.5]:
		var am_pt: Vector3 = map_renderer.call("geo_to_surface_point", am_lon, -18.0, false)
		var am_geo: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", Vector3(0.0, 40.0, 0.0), (am_pt - Vector3(0.0, 40.0, 0.0)).normalized())
		if is_nan(am_geo.x) or absf(GlobeProj.wrap_lon_deg(am_geo.x - am_lon)) > 0.05 or absf(am_geo.y - (-18.0)) > 0.05:
			return "Antimeridian sphere pick failed at lon=%.1f: got %s" % [am_lon, str(am_geo)]

	var miss: Vector2 = map_renderer.call("pick_world_ray_to_lon_lat", Vector3(0.0, 40.0, 0.0), Vector3(0.8, -0.2, 0.0).normalized())
	return "Expected NAN on space ray, got %s" % str(miss) if not is_nan(miss.x) else ""

static func verify_3tier_labels(map_renderer: Node, cam: Node, ui_store: Node) -> String:
	var t0: int = int(map_renderer.call("get_label_tier_count", 0))
	var t1: int = int(map_renderer.call("get_label_tier_count", 1))
	var t2: int = int(map_renderer.call("get_label_tier_count", 2))
	if t0 < 10 or t1 != 8 or t2 != 32:
		return "Unexpected 3-tier label counts: %d/%d/%d" % [t0, t1, t2]

	var labels_root: Node3D = map_renderer.get_node("CachedMapLabels")
	var tiers: PackedInt32Array = map_renderer.get("_label_tiers")
	var keys: PackedStringArray = map_renderer.get("_label_keys")
	var lons: PackedFloat32Array = map_renderer.get("_label_lons")
	var lats: PackedFloat32Array = map_renderer.get("_label_lats")

	# G-B3: at alt=40 (-95, 22), ARGENTINA/JPN/AUS/GBR must be culled (visible == false).
	cam.call("set_view_geo_immediate", -95.0, 22.0, 40.0)
	var v_g := _count_visible_by_tier(labels_root, tiers)
	if v_g[0] < 1 or v_g[1] != 0 or v_g[2] != 0:
		return "Globe tier visibility invalid at alt=40: %s" % str(v_g)
	var children := labels_root.get_children()
	for hidden_key in ["country_argentina", "country_japan", "country_australia", "country_united_kingdom"]:
		var idx := keys.find(hidden_key)
		if idx < 0:
			return "G-B3 missing expected Tier-0 key: %s" % hidden_key
		if (children[idx] as Label3D).visible:
			return "G-B3 horizon culling failure: %s visible at alt=40 (-95,22)" % hidden_key

	# G-B3: across equator + North/South polar views, every visible label has x_axis.x > 0 and view_dot >= 0.30.
	for view in [[-95.0, 22.0, 40.0], [-95.0, -72.0, 40.0], [100.0, 72.0, 40.0]]:
		cam.call("set_view_geo_immediate", float(view[0]), float(view[1]), float(view[2]))
		var gf: float = float(cam.call("get_globe_factor"))
		var cam_pos: Vector3 = GlobeProj.camera_pose_for_altitude(float(view[2])).origin
		for i in range(mini(children.size(), keys.size())):
			var lbl := children[i] as Label3D
			if not lbl.visible:
				continue
			var x_dir := lbl.basis.x.normalized()
			if x_dir.x <= 0.0:
				return "G-B3 inverted polar label %s at view=%s (x_axis=%s)" % [keys[i], str(view), str(x_dir)]
			var pn := GlobeProj.geo_to_base_point_and_normal(lons[i], lats[i], float(view[0]), float(view[1]), gf)
			var vd: float = (pn[1] as Vector3).dot((cam_pos - (pn[0] as Vector3)).normalized())
			if vd < 0.299:
				return "G-B3 label %s violates view_dot >= 0.30 (got %.3f)" % [keys[i], vd]

	# G-B4: at alt=15.0 (-98.3, 36.0), UNITED STATES must be crisp (alpha >= 0.85).
	cam.call("set_view_geo_immediate", -98.3, 36.0, 15.0)
	var usa_idx := keys.find("country_united_states")
	if usa_idx < 0 or not (children[usa_idx] as Label3D).visible or (children[usa_idx] as Label3D).modulate.a < 0.85:
		return "G-B4 UNITED STATES label not crisp at alt=15.0 (idx=%d)" % usa_idx

	# Regional Mexico (alt=9.2) keeps Tier 0 hidden & all 8 Tier-1 blocs visible.
	cam.call("set_view_geo_immediate", -102.0, 23.5, 9.2)
	var v_r := _count_visible_by_tier(labels_root, tiers)
	if v_r[0] != 0 or v_r[1] != 8 or v_r[2] != 0:
		return "Regional tier visibility invalid at alt=9.2: %s" % str(v_r)

	# Deep close-up (alt=2.2): Tier-2 states visible + compact state font < large state font (G-B5).
	cam.call("set_view_geo_immediate", -99.2, 19.5, 2.2)
	var v_d := _count_visible_by_tier(labels_root, tiers)
	if v_d[0] != 0 or v_d[1] != 0 or v_d[2] < 10:
		return "Deep close-up tier visibility invalid at alt=2.2: %s" % str(v_d)
	var cdmx_i := keys.find("state_cdmx")
	var chih_i := keys.find("state_chihuahua")
	if cdmx_i < 0 or chih_i < 0:
		return "G-B5 missing expected Tier-2 keys (cdmx=%d, chih=%d)" % [cdmx_i, chih_i]
	var cdmx_lbl := children[cdmx_i] as Label3D
	var chih_lbl := children[chih_i] as Label3D
	if cdmx_lbl.font_size >= chih_lbl.font_size or cdmx_lbl.pixel_size > 0.0012:
		return "G-B5 Tier-2 compact state sizing invalid (cdmx=%d px=%.5f, chih=%d)" % [cdmx_lbl.font_size, cdmx_lbl.pixel_size, chih_lbl.font_size]

	# In-place EN <-> ES label refresh (rebuilds == 1).
	ui_store.call("set_language", "es")
	var has_es := false
	for child in children:
		if (child as Label3D).text == "ALTIPLANO CENTRAL":
			has_es = true
	ui_store.call("set_language", "en")
	if not has_es or int(map_renderer.call("get_label_rebuild_count")) != 1:
		return "In-place EN/ES label update failed (has_es=%s, rebuilds=%d)" % [str(has_es), int(map_renderer.call("get_label_rebuild_count"))]
	return ""

static func verify_camera_controls(cam: Node) -> String:
	# 1:1 MMB drag pan (non-accumulating).
	cam.call("set_view_geo_immediate", -102.0, 23.5, 10.0)
	var anchor: Vector2 = cam.call("_pick_screen_to_lon_lat", Vector2(640.0, 360.0))
	var second: Vector2 = cam.call("_pick_screen_to_lon_lat", Vector2(740.0, 360.0))
	_send_mmb(cam, true, Vector2(640.0, 360.0))
	for _m in range(10):
		_send_motion(cam, Vector2(740.0, 360.0), Vector2.ZERO)
	_send_mmb(cam, false, Vector2(740.0, 360.0))
	var actual_dlon: float = float(cam.call("get_focus_lon_deg")) - (-102.0)
	if absf(actual_dlon - (anchor.x - second.x)) > 0.08:
		return "MMB 1:1 pan accumulation bug: actual=%.4f expected=%.4f" % [actual_dlon, anchor.x - second.x]

	# Immediate RMB tap must not start panning (reserved for quick move orders; hold/drag pans).
	var lon_before: float = float(cam.call("get_focus_lon_deg"))
	var rmb := InputEventMouseButton.new()
	rmb.button_index = MOUSE_BUTTON_RIGHT
	rmb.pressed = true
	rmb.position = Vector2(640.0, 360.0)
	cam.call("_unhandled_input", rmb)
	var rmb_started_pan := bool(cam.get("_is_panning"))
	var rmb_up := InputEventMouseButton.new()
	rmb_up.button_index = MOUSE_BUTTON_RIGHT
	rmb_up.pressed = false
	rmb_up.position = Vector2(640.0, 360.0)
	cam.call("_unhandled_input", rmb_up)
	if rmb_started_pan or not is_equal_approx(float(cam.call("get_focus_lon_deg")), lon_before):
		return "Immediate right-click tap must NOT start panning (reserved for move orders)"

	# Zoom-to-cursor lock across deep close-up (0.75/1.5), flat (10.0), mid (20.0), and antimeridian (+179.5).
	for zc in [[-99.15, 19.30, 1.5], [-102.0, 23.5, 10.0], [-102.0, 23.5, 20.0], [179.5, 10.0, 20.0]]:
		cam.call("set_view_geo_immediate", float(zc[0]), float(zc[1]), float(zc[2]))
		var pt := Vector2(820.0, 260.0)
		var z_before: Vector2 = cam.call("_pick_screen_to_lon_lat_at", pt, cam.get("_target_lon_deg"), cam.get("_target_lat_deg"), cam.get("_target_altitude"))
		var wh := InputEventMouseButton.new()
		wh.button_index = MOUSE_BUTTON_WHEEL_UP
		wh.pressed = true
		wh.position = pt
		cam.call("_unhandled_input", wh)
		var z_after: Vector2 = cam.call("_pick_screen_to_lon_lat_at", pt, cam.get("_target_lon_deg"), cam.get("_target_lat_deg"), cam.get("_target_altitude"))
		if is_nan(z_before.x) or is_nan(z_after.x) or absf(GlobeProj.wrap_lon_deg(z_before.x - z_after.x)) > 0.15 or absf(z_before.y - z_after.y) > 0.15:
			return "Zoom-to-cursor drift at %s: before=%s after=%s" % [str(zc), str(z_before), str(z_after)]

	# Antimeridian +-180 deg continuous MMB pan wrap.
	cam.call("set_view_geo_immediate", 179.0, 10.0, 10.0)
	_send_mmb(cam, true, Vector2(640.0, 360.0))
	_send_motion(cam, Vector2(540.0, 360.0), Vector2(-100.0, 0.0))
	_send_mmb(cam, false, Vector2(540.0, 360.0))
	var am_dlon := absf(GlobeProj.wrap_lon_deg(float(cam.call("get_focus_lon_deg")) - 179.0))
	if am_dlon < 0.2 or am_dlon > 20.0:
		return "Antimeridian MMB pan wrap failed: dlon=%.3f" % am_dlon

	# G-B2: Polar-crossing MMB drag & polar zoom must NEVER cause a 180 deg teleport.
	cam.call("set_view_geo_immediate", -95.0, 72.0, 40.0)
	_send_mmb(cam, true, Vector2(640.0, 260.0))
	_send_motion(cam, Vector2(640.0, 110.0), Vector2(0.0, -150.0))
	_send_mmb(cam, false, Vector2(640.0, 110.0))
	var polar_jump := absf(GlobeProj.wrap_lon_deg(float(cam.call("get_focus_lon_deg")) - (-95.0)))
	if polar_jump > 25.0:
		return "G-B2 polar MMB drag teleported longitude by %.1f deg" % polar_jump

	cam.call("set_view_geo_immediate", -95.0, 72.0, 40.0)
	var wh_pole := InputEventMouseButton.new()
	wh_pole.button_index = MOUSE_BUTTON_WHEEL_UP
	wh_pole.pressed = true
	wh_pole.position = Vector2(640.0, 140.0)
	cam.call("_unhandled_input", wh_pole)
	var pole_zoom_jump := absf(GlobeProj.wrap_lon_deg(float(cam.get("_target_lon_deg")) - (-95.0)))
	if pole_zoom_jump > 25.0:
		return "G-B2 polar zoom teleported longitude by %.1f deg" % pole_zoom_jump

	# G-B2: MMB space-limb re-entry must clear stale anchor and NOT snap back.
	cam.call("set_view_geo_immediate", -95.0, 22.0, 40.0)
	_send_mmb(cam, true, Vector2(640.0, 360.0))
	_send_motion(cam, Vector2(12.0, 12.0), Vector2(-40.0, 0.0))
	if bool(cam.get("_pan_has_anchor")):
		return "G-B2 space-limb fallback failed to clear _pan_has_anchor"
	var lon_in_space: float = float(cam.call("get_focus_lon_deg"))
	_send_motion(cam, Vector2(640.0, 360.0), Vector2(4.0, 0.0))
	_send_mmb(cam, false, Vector2(640.0, 360.0))
	var reentry_jump := absf(GlobeProj.wrap_lon_deg(float(cam.call("get_focus_lon_deg")) - lon_in_space))
	if reentry_jump > 6.0:
		return "G-B2 space-limb re-entry snapped by %.2f deg" % reentry_jump
	return ""

static func verify_bridge_guards_and_inspector(ui_store: Node, bridge: Node, inspector: PanelContainer) -> String:
	# G-B11: NaN/Inf and out-of-range latitude must safely return -1 without crossing into Rust UB.
	if int(ui_store.call("pick_location_at_lon_lat", NAN, INF)) != -1 \
			or int(ui_store.call("pick_location_at_lon_lat", INF, 0.0)) != -1 \
			or int(ui_store.call("pick_location_at_lon_lat", 0.0, 95.0)) != -1 \
			or int(ui_store.call("pick_location_at_uv", NAN, 0.5)) != -1:
		return "G-B11 UiStore failed to reject NaN/Inf/OOB coordinates"

	# G-B11: Opening Mexico Inspector from hidden (visible=false -> true) in ES must stay compact (<= 340px tall, zero autowrap collapse).
	ui_store.call("select_location", -1)
	OS.delay_msec(15)
	ui_store.call("_poll_now", false)
	ui_store.call("set_language", "es")
	ui_store.call("select_location", 6)
	OS.delay_msec(15)
	ui_store.call("_poll_now", false)
	if not inspector.visible or inspector.size.y < 100.0 or inspector.size.y > 340.0 or inspector.size.x > 404.0:
		ui_store.call("set_language", "en")
		return "G-B11 Mexico ES Inspector size invalid on hidden->open: %s" % str(inspector.size)
	ui_store.call("set_language", "en")

	# G-B11: Long-name foreign country (Democratic Republic of the Congo, COD) fits <= 380px synchronously.
	var cod_id: int = int(ui_store.call("pick_location_at_lon_lat", 23.25, -1.71))
	if cod_id < 84:
		return "G-B11 failed to pick COD at (23.25, -1.71), got %d" % cod_id
	ui_store.call("select_location", cod_id)
	OS.delay_msec(15)
	ui_store.call("_poll_now", false)
	if not inspector.visible:
		return "G-B11 Inspector not visible immediately after COD select"
	var min_w := inspector.get_combined_minimum_size().x
	if min_w > 404.0 or inspector.size.x > 404.0 or inspector.size.y > 340.0:
		return "G-B11 COD Inspector overflowed bounds (min_w=%.1f size=%s)" % [min_w, str(inspector.size)]
	var loc_lbl := inspector.get_node("%LocationNameLabel") as Label
	if loc_lbl.text_overrun_behavior != TextServer.OVERRUN_TRIM_ELLIPSIS:
		return "G-B11 LocationNameLabel missing OVERRUN_TRIM_ELLIPSIS"
	return ""

static func _count_visible_by_tier(labels_root: Node3D, tiers: PackedInt32Array) -> Array[int]:
	var counts: Array[int] = [0, 0, 0]
	var children := labels_root.get_children()
	for i in range(mini(children.size(), tiers.size())):
		if (children[i] as Label3D).visible:
			counts[clampi(tiers[i], 0, 2)] += 1
	return counts

static func _send_mmb(cam: Node, pressed: bool, pos: Vector2) -> void:
	var ev := InputEventMouseButton.new()
	ev.button_index = MOUSE_BUTTON_MIDDLE
	ev.pressed = pressed
	ev.position = pos
	cam.call("_unhandled_input", ev)

static func _send_motion(cam: Node, pos: Vector2, rel: Vector2) -> void:
	var ev := InputEventMouseMotion.new()
	ev.position = pos
	ev.relative = rel
	cam.call("_unhandled_input", ev)
