extends SceneTree

## Headless Phase 0 smoke test in Godot 4.7:
## Verifies kuro_godot.dll GDExtension loading, decoupled kuro-runtime worker,
## ArcSwap snapshots, O(1) UV picking, 3-row Color LUT, and F1 debug commands.

func _init() -> void:
	if not ClassDB.class_exists("KuroBridge"):
		push_error("FAIL: KuroBridge was not registered by kuro.gdextension")
		quit(1)
		return

	var bridge: Node = ClassDB.instantiate("KuroBridge")
	get_root().add_child(bridge)

	var v0: int = bridge.call("poll_snapshot_version")
	var top0: Dictionary = bridge.call("get_top_bar_dict")
	if v0 < 1 or str(top0.get("date", "")) != "1900-01-01":
		push_error("FAIL: Invalid initial snapshot: %s" % str(top0))
		quit(2)
		return

	var p0: int = bridge.call("pick_location_at_uv", 0.0, 0.0)
	var p79: int = bridge.call("pick_location_at_uv", 0.99, 0.99)
	var pout: int = bridge.call("pick_location_at_uv", -0.2, 0.5)
	if p0 != 0 or p79 != 79 or pout != -1:
		push_error("FAIL: O(1) picking mismatch: p0=%d p79=%d pout=%d" % [p0, p79, pout])
		quit(3)
		return

	var lut: PackedByteArray = bridge.call("get_map_lut_bytes")
	if lut.size() != 80 * 3 * 4:
		push_error("FAIL: Unexpected Color LUT byte size: %d" % lut.size())
		quit(4)
		return

	bridge.call("exec_debug_command", "observe")
	bridge.call("exec_debug_command", "reload_data")
	bridge.call("exec_debug_command", "ping 77")
	bridge.call("set_speed", 5)

	OS.delay_msec(100)
	bridge.call("set_paused", true)
	bridge.call("exec_debug_command", "dump_checksum")
	OS.delay_msec(30)

	var top1: Dictionary = bridge.call("get_top_bar_dict")
	var ticks: int = int(top1.get("tick_count", 0))
	var obs: bool = bool(top1.get("observe_mode", false))
	var nonce: int = int(top1.get("ping_nonce", 0))
	if ticks <= 0 or not obs or nonce != 77:
		push_error("FAIL: Invalid post-simulation state: %s" % str(top1))
		quit(5)
		return

	print("PASS: Godot 4.7 <-> KuroBridge (kuro-runtime) OK | date=%s | ticks=%d | tick_us=%d | chk=%s | lut=%dB | pick=(%d,%d,%d)" % [
		str(top1.get("date")),
		ticks,
		int(top1.get("last_tick_us", 0)),
		str(top1.get("checksum")),
		lut.size(),
		p0,
		p79,
		pout,
	])

	bridge.call("shutdown_sim")
	bridge.queue_free()
	quit(0)
