extends SceneTree

## Visual Phase 1 Live Vulkan Forward+ Audit (`--rendering-driver vulkan --gpu-validation`):
## Captures 6 high-detail shots across Terrain PBR, Political EU5 zoom blend, Volcanoes,
## Sierra Madre Occidental / Sonora desert, Gulf/Yucatan bathymetry, and Bajio/Lago de Chapala.

const OUT_DIR := "C:/Users/jairb/Desktop/Proyectos/Estrategia Guerra/tmp/visual-audit/phase1-pbr"

var _failed: bool = false

func _initialize() -> void:
	_run.call_deferred()

func _wait_frames(n: int) -> void:
	for _i in range(n):
		await process_frame

func _capture(filename: String) -> void:
	await _wait_frames(8)
	var img := get_root().get_texture().get_image()
	if img == null or img.get_width() <= 0:
		push_error("Empty viewport image for " + filename)
		_failed = true
		return
	var err := img.save_png(OUT_DIR + "/" + filename)
	if err != OK:
		push_error("Failed to save PNG: " + filename)
		_failed = true
		return
	print("CAPTURED: %s (%dx%d)" % [filename, img.get_width(), img.get_height()])

func _run() -> void:
	DirAccess.make_dir_recursive_absolute(OUT_DIR)
	var win := get_root()
	win.content_scale_size = Vector2i(1920, 1080)
	win.size = Vector2i(1920, 1080)
	await _wait_frames(6)

	var packed: PackedScene = load("res://scenes/main.tscn")
	var main := packed.instantiate() as Node3D
	get_root().add_child(main)
	await _wait_frames(12)

	var cam: Camera3D = main.get_node("%StrategicCamera")
	var map_renderer: Node3D = main.get_node("%MapRenderer")
	var ui_store: Node = get_root().get_node("/root/UiStore")
	ui_store.call("set_language", "es")
	ui_store.call("set_paused", true)

	if not bool(map_renderer.call("is_pbr_biomes_loaded")):
		push_error("PBR Biome Texture2DArrays failed to load!")
		_failed = true

	# 1. Exact before/after view: Mode 2 Terrain over Central Mexico, Volcanoes, Bajio & Veracruz coast.
	ui_store.call("set_map_mode", 1)
	cam.call("set_view_geo_immediate", -99.0, 19.6, 2.35)
	await _capture("01_terrain_central_mexico_volcanoes.png")

	# 2. Mode 1 Political close-up EU5 Political <-> Physical PBR transition.
	ui_store.call("set_map_mode", 0)
	cam.call("set_view_geo_immediate", -98.6, 19.5, 2.15)
	await _capture("02_political_closeup_eu5_blend.png")

	# 3. Mode 2 Terrain: Copper Canyon, Sierra Madre Occidental & Sonora/Chihuahua desert.
	ui_store.call("set_map_mode", 1)
	cam.call("set_view_geo_immediate", -107.6, 27.4, 2.8)
	await _capture("03_terrain_sierra_occidental_desert.png")

	# 4. Mode 2 Terrain: Gulf of Mexico, Veracruz, Tabasco rivers (Grijalva/Usumacinta) & Yucatan Bank.
	cam.call("set_view_geo_immediate", -92.8, 19.2, 3.6)
	await _capture("04_terrain_gulf_yucatan_rivers.png")

	# 5. Mode 2 Terrain: Guadalajara, Lago de Chapala, Rio Lerma-Santiago & Bajio farmland patchwork.
	cam.call("set_view_geo_immediate", -102.6, 20.6, 1.85)
	await _capture("05_terrain_jalisco_chapala_bajio.png")

	# 6. Mode 1 Political: Full regional Mexico overview with real satellite relief & bathymetry.
	ui_store.call("set_map_mode", 0)
	cam.call("set_view_geo_immediate", -101.8, 22.8, 9.2)
	await _capture("06_regional_mexico_political.png")

	print("VISUAL_PHASE1_VULKAN %s" % ("FAIL" if _failed else "PASS"))
	quit(1 if _failed else 0)
