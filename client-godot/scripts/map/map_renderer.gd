extends Node3D

## Hybrid 3D <-> 2D Mexico Map Renderer (ADR-004, T-10 / T-11).
## Owns the subdivided terrain mesh, 2-texture GPU indirection (ID Map + 3-row Color LUT),
## 2-step heightmap raymarch picking, and cached faction Label3D map labels.

const MAP_WORLD_WIDTH: float = 32.0
const MAP_WORLD_HEIGHT: float = 20.75
const HEIGHT_SCALE: float = 1.65

var _mesh_instance: MeshInstance3D = null
var _shader_mat: ShaderMaterial = null
var _labels_root: Node3D = null

var _height_image: Image = null
var _lut_image: Image = null
var _lut_tex: ImageTexture = null
var _zoom_progress: float = 0.55
var _last_lut_upload_us: int = 0
var _label_rebuild_count: int = 0

func _ready() -> void:
	_build_map_mesh()
	_labels_root = Node3D.new()
	_labels_root.name = "CachedMapLabels"
	add_child(_labels_root)

	_load_static_map_textures()

	UiStore.lut_updated.connect(_on_lut_updated)
	UiStore.labels_updated.connect(_on_labels_updated)
	UiStore.language_changed.connect(_on_language_changed)

	if not UiStore.map_lut_cache.is_empty():
		var count: int = int(UiStore.top_bar_cache.get("location_count", 84))
		_on_lut_updated(UiStore.map_lut_cache, count, UiStore.last_lut_version)
	if not UiStore.map_labels_cache.is_empty():
		_on_labels_updated(UiStore.map_labels_cache, UiStore.last_labels_version)

func _build_map_mesh() -> void:
	var plane := PlaneMesh.new()
	plane.size = Vector2(MAP_WORLD_WIDTH, MAP_WORLD_HEIGHT)
	plane.subdivide_width = 256
	plane.subdivide_depth = 166

	_shader_mat = ShaderMaterial.new()
	_shader_mat.shader = load("res://shaders/map_surface.gdshader")
	_shader_mat.set_shader_parameter("height_scale", HEIGHT_SCALE)
	_shader_mat.set_shader_parameter("zoom_progress", _zoom_progress)

	_mesh_instance = MeshInstance3D.new()
	_mesh_instance.name = "MexicoTerrainMesh"
	_mesh_instance.mesh = plane
	_mesh_instance.material_override = _shader_mat
	add_child(_mesh_instance)

func _resolve_map_dir() -> String:
	var info := UiStore.get_map_info()
	var reported := str(info.get("map_dir", ""))
	if not reported.is_empty() and FileAccess.file_exists(reported.path_join("map_ids.png")):
		return reported
	var proj_root := ProjectSettings.globalize_path("res://")
	var candidates := [
		proj_root.path_join("../data/maps/mexico"),
		proj_root.path_join("data/maps/mexico"),
		"data/maps/mexico",
	]
	for cand in candidates:
		if FileAccess.file_exists(cand.path_join("map_ids.png")):
			return cand
	return ""

func _load_static_map_textures() -> void:
	var map_dir := _resolve_map_dir()
	if map_dir.is_empty():
		push_warning("Compiled Mexico map directory not found; map textures skipped.")
		return

	var ids_img := Image.load_from_file(map_dir.path_join("map_ids.png"))
	var height_img := Image.load_from_file(map_dir.path_join("heightmap.png"))
	var sdf_img := Image.load_from_file(map_dir.path_join("borders_sdf.png"))

	if ids_img == null or height_img == null or sdf_img == null:
		push_error("Failed to load compiled Mexico map textures from: %s" % map_dir)
		return

	_height_image = height_img
	var ids_tex := ImageTexture.create_from_image(ids_img)
	var height_tex := ImageTexture.create_from_image(height_img)
	var sdf_tex := ImageTexture.create_from_image(sdf_img)

	_shader_mat.set_shader_parameter("map_ids_tex", ids_tex)
	_shader_mat.set_shader_parameter("heightmap_tex", height_tex)
	_shader_mat.set_shader_parameter("borders_sdf_tex", sdf_tex)

func _on_lut_updated(lut_bytes: PackedByteArray, location_count: int, _lut_version: int) -> void:
	if _shader_mat == null or location_count <= 0 or lut_bytes.size() != location_count * 3 * 4:
		return
	var t0 := Time.get_ticks_usec()
	if _lut_image == null or _lut_image.get_width() != location_count:
		_lut_image = Image.create_from_data(location_count, 3, false, Image.FORMAT_RGBA8, lut_bytes)
		_lut_tex = ImageTexture.create_from_image(_lut_image)
		_shader_mat.set_shader_parameter("lut_tex", _lut_tex)
		_shader_mat.set_shader_parameter("location_count", location_count)
	else:
		_lut_image.set_data(location_count, 3, false, Image.FORMAT_RGBA8, lut_bytes)
		_lut_tex.update(_lut_image)
	_last_lut_upload_us = Time.get_ticks_usec() - t0

func set_zoom_progress(progress: float) -> void:
	_zoom_progress = clampf(progress, 0.0, 1.0)
	if _shader_mat != null:
		_shader_mat.set_shader_parameter("zoom_progress", _zoom_progress)
	if _labels_root != null:
		# Keep labels floating gently above the morphing 3D height surface.
		_labels_root.position.y = lerpf(HEIGHT_SCALE * 0.65, 0.14, _zoom_progress)

func get_last_lut_upload_us() -> int:
	return _last_lut_upload_us

func get_label_rebuild_count() -> int:
	return _label_rebuild_count

func uv_to_world_xz(u: float, v: float) -> Vector3:
	var wx := (u - 0.5) * MAP_WORLD_WIDTH
	var wz := (v - 0.5) * MAP_WORLD_HEIGHT
	return Vector3(wx, 0.0, wz)

func world_xz_to_uv(pos: Vector3) -> Vector2:
	var u := (pos.x / MAP_WORLD_WIDTH) + 0.5
	var v := (pos.z / MAP_WORLD_HEIGHT) + 0.5
	return Vector2(u, v)

func sample_height_world_at_uv(u: float, v: float) -> float:
	if _height_image == null or u < 0.0 or u > 1.0 or v < 0.0 or v > 1.0:
		return 0.0
	var px := clampi(int(round(u * float(_height_image.get_width() - 1))), 0, _height_image.get_width() - 1)
	var py := clampi(int(round(v * float(_height_image.get_height() - 1))), 0, _height_image.get_height() - 1)
	var h := _height_image.get_pixel(px, py).r
	return h * HEIGHT_SCALE * (1.0 - _zoom_progress)

## ADR-004 2-Step 3D Terrain Picking:
## Fast ray-plane hit in 2D (`zoom_progress > 0.85`); 24-step heightmap raymarch + 6-step
## bisection in tilted 3D so clicking mountain peaks hits the exact displaced surface.
func pick_world_ray_to_uv(ray_origin: Vector3, ray_dir: Vector3) -> Vector2:
	if ray_dir.y >= -0.0001:
		return Vector2(-1.0, -1.0)

	var max_h := HEIGHT_SCALE * (1.0 - _zoom_progress)
	if _zoom_progress > 0.85 or max_h < 0.03 or _height_image == null:
		var t_plane := -ray_origin.y / ray_dir.y
		if t_plane <= 0.0:
			return Vector2(-1.0, -1.0)
		return world_xz_to_uv(ray_origin + ray_dir * t_plane)

	var t_top := maxf(0.0, (max_h - ray_origin.y) / ray_dir.y)
	var t_bot := -ray_origin.y / ray_dir.y
	if t_bot <= 0.0:
		return Vector2(-1.0, -1.0)

	const STEPS := 24
	var dt := (t_bot - t_top) / float(STEPS)
	var prev_t := t_top
	for i in range(1, STEPS + 1):
		var cur_t := t_top + dt * float(i)
		var p := ray_origin + ray_dir * cur_t
		var uv := world_xz_to_uv(p)
		var surf_y := sample_height_world_at_uv(uv.x, uv.y)
		if p.y <= surf_y:
			# 6-step binary bisection for exact peak hit
			var lo := prev_t
			var hi := cur_t
			for _b in range(6):
				var mid := 0.5 * (lo + hi)
				var mp := ray_origin + ray_dir * mid
				var muv := world_xz_to_uv(mp)
				if mp.y <= sample_height_world_at_uv(muv.x, muv.y):
					hi = mid
				else:
					lo = mid
			return world_xz_to_uv(ray_origin + ray_dir * hi)
		prev_t = cur_t

	return world_xz_to_uv(ray_origin + ray_dir * t_bot)

func _on_language_changed(_lang: String) -> void:
	if not UiStore.map_labels_cache.is_empty():
		_on_labels_updated(UiStore.map_labels_cache, UiStore.last_labels_version)

## Victoria 3 DD #76 guardrail: rebuild Label3D nodes ONLY when labels_version or language changes.
func _on_labels_updated(labels: Array, _labels_version: int) -> void:
	if _labels_root == null:
		return
	for child in _labels_root.get_children():
		child.queue_free()

	_label_rebuild_count += 1
	for item in labels:
		if not (item is Dictionary):
			continue
		var u: float = float(item.get("u", 0.5))
		var v: float = float(item.get("v", 0.5))
		var text_key: String = str(item.get("text_key", ""))
		var loc_count: int = int(item.get("location_count", 1))

		var lbl := Label3D.new()
		lbl.text = UiStore.tr_key(text_key).to_upper()
		lbl.pixel_size = 0.011
		lbl.font_size = clampi(42 + loc_count * 2, 44, 72)
		lbl.modulate = Color(0.97, 0.95, 0.89, 0.92)
		lbl.outline_modulate = Color(0.06, 0.08, 0.11, 0.92)
		lbl.outline_size = 10
		lbl.no_depth_test = true
		lbl.shaded = false
		lbl.rotation_degrees = Vector3(-90.0, 0.0, 0.0)

		var pos := uv_to_world_xz(u, v)
		pos.y = sample_height_world_at_uv(u, v) + 0.18
		lbl.position = pos
		_labels_root.add_child(lbl)
