extends SceneTree

## Smoke test headless de Fase 0 en Godot 4.7:
## Verifica carga real de kuro_godot.dll (GDExtension), SimWorkerThread, ArcSwap,
## picking O(1) en Rust, Color LUT y comandos Debug F1.

func _init() -> void:
	if not ClassDB.class_exists("KuroBridge"):
		push_error("FAIL: KuroBridge no fue registrada por kuro.gdextension")
		quit(1)
		return

	var bridge: Node = ClassDB.instantiate("KuroBridge")
	get_root().add_child(bridge)

	var v0: int = bridge.call("poll_snapshot_version")
	var top0: Dictionary = bridge.call("get_top_bar_dict")
	if v0 < 1 or str(top0.get("date", "")) != "1900-01-01":
		push_error("FAIL: Snapshot inicial invalido: %s" % str(top0))
		quit(2)
		return

	# Verificar picking O(1) en Rust sin bloquear SimWorkerThread
	var p0: int = bridge.call("pick_location_at_uv", 0.0, 0.0)
	var p79: int = bridge.call("pick_location_at_uv", 0.99, 0.99)
	var pout: int = bridge.call("pick_location_at_uv", -0.2, 0.5)
	if p0 != 0 or p79 != 79 or pout != -1:
		push_error("FAIL: Picking O(1) incorrecto: p0=%d p79=%d pout=%d" % [p0, p79, pout])
		quit(3)
		return

	# Verificar Color LUT (80 locs * 3 filas * 4 bytes = 960 bytes)
	var lut: PackedByteArray = bridge.call("get_map_lut_bytes")
	if lut.size() != 80 * 3 * 4:
		push_error("FAIL: Tamano de Color LUT inesperado: %d" % lut.size())
		quit(4)
		return

	# Verificar comandos F1 y reloj en Velocidad 5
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
		push_error("FAIL: Estado post-simulacion invalido: %s" % str(top1))
		quit(5)
		return

	print("PASS: Godot 4.7 <-> KuroBridge OK | date=%s | ticks=%d | tick_us=%d | chk=%s | lut=%dB | pick=(%d,%d,%d)" % [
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
