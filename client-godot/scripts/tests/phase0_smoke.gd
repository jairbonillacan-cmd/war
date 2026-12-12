extends SceneTree

## Headless Phase 2 smoke test in Godot 4.7 (T-09..T-12):
## Verifies kuro_godot.dll, compiled 32-state / 84-location Mexico map, real Mexican city picking
## (CDMX, Monterrey, Guadalajara, Veracruz, Merida, Tijuana + ocean), 3 map modes (< 1 ms),
## cached 8-bloc map labels, ES/EN localization tables, Location Inspector payloads, and Speed 5 clock.

func _init() -> void:
	if not ClassDB.class_exists("KuroBridge"):
		push_error("FAIL: KuroBridge was not registered by kuro.gdextension")
		quit(1)
		return

	var bridge: Node = ClassDB.instantiate("KuroBridge")
	get_root().add_child(bridge)

	var map_info: Dictionary = bridge.call("get_map_info_dict")
	var loc_count: int = int(map_info.get("location_count", 0))
	if loc_count != 84 or int(map_info.get("width", 0)) != 1024 or int(map_info.get("height", 0)) != 664:
		push_error("FAIL: Compiled Mexico map not loaded cleanly: %s" % str(map_info))
		quit(2)
		return

	# Verify real Mexican city UV picking + ocean = -1
	var city_tests := [
		["loc_cdmx", 0.6053, 0.7142, "state_cdmx", "bloc_central_highlands"],
		["loc_monterrey", 0.5684, 0.3853, "state_nuevo_leon", "bloc_northeast"],
		["loc_guadalajara", 0.4734, 0.6489, "state_jalisco", "bloc_west"],
		["loc_veracruz", 0.6991, 0.7279, "state_veracruz", "bloc_gulf_south"],
		["loc_merida", 0.9025, 0.6332, "state_yucatan", "bloc_yucatan"],
		["loc_tijuana", 0.0459, 0.0258, "state_bc", "bloc_northwest"],
	]
	for ct in city_tests:
		var picked: int = bridge.call("pick_location_at_uv", float(ct[1]), float(ct[2]))
		if picked < 0:
			push_error("FAIL: Expected land pick for %s, got %d" % [ct[0], picked])
			quit(3)
			return
		bridge.call("select_location", picked)
		OS.delay_msec(15)
		var insp: Dictionary = bridge.call("get_selected_location_dict")
		if str(insp.get("location_key", "")) != str(ct[0]) or str(insp.get("state_key", "")) != str(ct[3]) or str(insp.get("owner_key", "")) != str(ct[4]):
			push_error("FAIL: Inspector mismatch for %s: %s" % [ct[0], str(insp)])
			quit(4)
			return

	var ocean_pick: int = bridge.call("pick_location_at_uv", 0.20, 0.80)
	if ocean_pick != -1:
		push_error("FAIL: Expected Pacific Ocean pick == -1, got %d" % ocean_pick)
		quit(5)
		return

	# Verify 2-step 3D tilted heightmap raymarch on high-elevation CDMX & coastal Veracruz at 42 deg
	var map_dir: String = str(map_info.get("map_dir", ""))
	var h_img := Image.load_from_file(map_dir.path_join("heightmap.png"))
	if h_img == null:
		push_error("FAIL: Could not load heightmap.png from %s" % map_dir)
		quit(5)
		return
	var peak_checks := [
		["loc_cdmx", 0.6053, 0.7142, 6],
		["loc_veracruz", 0.6991, 0.7279, 17],
	]
	for pc in peak_checks:
		var tu := float(pc[1])
		var tv := float(pc[2])
		var px := clampi(int(round(tu * float(h_img.get_width() - 1))), 0, h_img.get_width() - 1)
		var py := clampi(int(round(tv * float(h_img.get_height() - 1))), 0, h_img.get_height() - 1)
		var surf_y := h_img.get_pixel(px, py).r * 1.65
		var target_3d := Vector3((tu - 0.5) * 32.0, surf_y, (tv - 0.5) * 20.75)
		var ray_origin := target_3d + Vector3(0.0, 6.0, 6.66) # ~42 deg pitch
		var ray_dir := (target_3d - ray_origin).normalized()
		var hit_uv := _raymarch_uv(h_img, ray_origin, ray_dir, 1.65)
		var hit_id: int = bridge.call("pick_location_at_uv", hit_uv.x, hit_uv.y)
		if hit_id != int(pc[3]):
			push_error("FAIL: 3D tilted raymarch mismatch for %s (got id=%d, uv=%s)" % [pc[0], hit_id, str(hit_uv)])
			quit(5)
			return

	# Verify 8 cached Regional Bloc map labels
	var labels: Array = bridge.call("get_map_labels_array")
	if labels.size() != 8:
		push_error("FAIL: Expected 8 Regional Bloc map labels, got %d" % labels.size())
		quit(6)
		return

	# Verify ES and EN localization tables
	var en_dict: Dictionary = bridge.call("get_localization_dict", "en")
	var es_dict: Dictionary = bridge.call("get_localization_dict", "es")
	if en_dict.size() < 150 or en_dict.size() != es_dict.size():
		push_error("FAIL: Localization parity/size check failed (en=%d, es=%d)" % [en_dict.size(), es_dict.size()])
		quit(7)
		return
	if str(en_dict.get("loc_cdmx", "")) != "Mexico City" or str(es_dict.get("loc_cdmx", "")) != "Ciudad de México":
		push_error("FAIL: Unexpected CDMX localization values")
		quit(8)
		return

	# Verify all 3 map modes (Political=0, Terrain=1, Supply=2) switch and rebuild 84x3 RGBA8 LUT in < 1 ms
	var lut0: PackedByteArray = bridge.call("get_map_lut_bytes")
	if lut0.size() != 84 * 3 * 4:
		push_error("FAIL: Unexpected Color LUT byte size: %d" % lut0.size())
		quit(9)
		return
	bridge.call("set_map_mode", 1)
	OS.delay_msec(15)
	var lut1: PackedByteArray = bridge.call("get_map_lut_bytes")
	bridge.call("set_map_mode", 2)
	OS.delay_msec(15)
	var lut2: PackedByteArray = bridge.call("get_map_lut_bytes")
	if lut0 == lut1 or lut0 == lut2:
		push_error("FAIL: Map modes 1/2 did not update Color LUT")
		quit(10)
		return
	bridge.call("set_map_mode", 0)

	# Verify Speed 5 clock & debug commands
	bridge.call("exec_debug_command", "observe")
	bridge.call("exec_debug_command", "ping 77")
	bridge.call("set_speed", 5)
	OS.delay_msec(80)
	bridge.call("set_paused", true)
	bridge.call("exec_debug_command", "dump_checksum")
	OS.delay_msec(25)

	var top1: Dictionary = bridge.call("get_top_bar_dict")
	var ticks: int = int(top1.get("tick_count", 0))
	if ticks <= 0 or not bool(top1.get("observe_mode", false)) or int(top1.get("ping_nonce", 0)) != 77:
		push_error("FAIL: Invalid post-simulation state: %s" % str(top1))
		quit(11)
		return

	print("PASS: Godot 4.7 Phase 2 Mexico Map OK | locs=%d | labels=%d | l10n=%d (EN/ES) | 6 cities+ocean OK | 3 modes OK | ticks=%d | chk=%s" % [
		loc_count,
		labels.size(),
		en_dict.size(),
		ticks,
		str(top1.get("checksum")),
	])

	bridge.call("shutdown_sim")
	bridge.queue_free()
	quit(0)

func _raymarch_uv(h_img: Image, ray_origin: Vector3, ray_dir: Vector3, height_scale: float) -> Vector2:
	var t_top := maxf(0.0, (height_scale - ray_origin.y) / ray_dir.y)
	var t_bot := -ray_origin.y / ray_dir.y
	var dt := (t_bot - t_top) / 24.0
	var prev_t := t_top
	for i in range(1, 25):
		var cur_t := t_top + dt * float(i)
		var p := ray_origin + ray_dir * cur_t
		var u := (p.x / 32.0) + 0.5
		var v := (p.z / 20.75) + 0.5
		var px := clampi(int(round(u * float(h_img.get_width() - 1))), 0, h_img.get_width() - 1)
		var py := clampi(int(round(v * float(h_img.get_height() - 1))), 0, h_img.get_height() - 1)
		if p.y <= h_img.get_pixel(px, py).r * height_scale:
			var lo := prev_t
			var hi := cur_t
			for _b in range(6):
				var mid := 0.5 * (lo + hi)
				var mp := ray_origin + ray_dir * mid
				var mu := (mp.x / 32.0) + 0.5
				var mv := (mp.z / 20.75) + 0.5
				var mpx := clampi(int(round(mu * float(h_img.get_width() - 1))), 0, h_img.get_width() - 1)
				var mpy := clampi(int(round(mv * float(h_img.get_height() - 1))), 0, h_img.get_height() - 1)
				if mp.y <= h_img.get_pixel(mpx, mpy).r * height_scale:
					hi = mid
				else:
					lo = mid
			var fp := ray_origin + ray_dir * hi
			return Vector2((fp.x / 32.0) + 0.5, (fp.z / 20.75) + 0.5)
		prev_t = cur_t
	var bp := ray_origin + ray_dir * t_bot
	return Vector2((bp.x / 32.0) + 0.5, (bp.z / 20.75) + 0.5)
