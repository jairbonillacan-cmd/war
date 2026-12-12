extends Node3D

## Stage A Focus-Centered Tangent-Plane 3D Globe <-> Flat Map Renderer (ADR-004).
## Owns the 256x128 displaced Earth mesh, dual-resolution World (4096x2048) + Mexico (1024x664)
## textures, unified 280-entry Color LUT, all-zoom picking bridge, and 3-tier Label3D cache.

const GlobeProj = preload("res://scripts/map/globe_projection.gd")

const GLOBE_RADIUS: float = GlobeProj.GLOBE_RADIUS
const HEIGHT_SCALE: float = 0.14
const LABEL_SURFACE_CLEARANCE: float = 0.08
const EARTH_CUSTOM_AABB: AABB = AABB(Vector3(-30.0, -45.0, -30.0), Vector3(60.0, 50.0, 60.0))

var _mesh_instance: MeshInstance3D = null
var _shader_mat: ShaderMaterial = null
var _labels_root: Node3D = null

var _height_floats: PackedFloat32Array = PackedFloat32Array()
var _height_w: int = 0
var _height_h: int = 0
var _heightmap_is_16bit: bool = false
var _world_layer_loaded: bool = false

var _mex_lon_min: float = -118.5
var _mex_lon_max: float = -86.5
var _mex_lat_min: float = 14.0
var _mex_lat_max: float = 33.0

var _focus_lon_deg: float = -102.0
var _focus_lat_deg: float = 23.5
var _altitude: float = 9.5
var _globe_factor: float = 0.0

var _lut_image: Image = null
var _lut_tex: ImageTexture = null
var _last_lut_upload_us: int = 0
var _label_rebuild_count: int = 0
var _last_labels_version: int = -1

var _label_nodes: Array[Label3D] = []
var _label_keys: PackedStringArray = PackedStringArray()
var _label_lons: PackedFloat32Array = PackedFloat32Array()
var _label_lats: PackedFloat32Array = PackedFloat32Array()
var _label_tiers: PackedInt32Array = PackedInt32Array()
var _label_base_heights: PackedFloat32Array = PackedFloat32Array()

func _ready() -> void:
	_read_map_bounds()
	_build_map_mesh()
	_labels_root = Node3D.new()
	_labels_root.name = "CachedMapLabels"
	_labels_root.position = Vector3.ZERO
	add_child(_labels_root)

	_load_static_map_textures()

	UiStore.lut_updated.connect(_on_lut_updated)
	UiStore.labels_updated.connect(_on_labels_updated)
	UiStore.language_changed.connect(_on_language_changed)

	if not UiStore.map_lut_cache.is_empty():
		var count: int = int(UiStore.top_bar_cache.get("location_count", UiStore.map_lut_cache.size() / 12))
		_on_lut_updated(UiStore.map_lut_cache, count, UiStore.last_lut_version)
	if not UiStore.map_labels_cache.is_empty():
		_on_labels_updated(UiStore.map_labels_cache, UiStore.last_labels_version)

func _read_map_bounds() -> void:
	var info := UiStore.get_map_info()
	_mex_lon_min = float(info.get("mexico_lon_min", -118.5))
	_mex_lon_max = float(info.get("mexico_lon_max", -86.5))
	_mex_lat_min = float(info.get("mexico_lat_min", 14.0))
	_mex_lat_max = float(info.get("mexico_lat_max", 33.0))

func _build_map_mesh() -> void:
	var plane := PlaneMesh.new()
	plane.size = Vector2(2.0, 2.0)
	plane.subdivide_width = 256
	plane.subdivide_depth = 128

	_shader_mat = ShaderMaterial.new()
	_shader_mat.shader = load("res://shaders/map_surface.gdshader")
	_shader_mat.set_shader_parameter("globe_radius", GLOBE_RADIUS)
	_shader_mat.set_shader_parameter("height_scale", HEIGHT_SCALE)
	_shader_mat.set_shader_parameter("focus_lon_deg", _focus_lon_deg)
	_shader_mat.set_shader_parameter("focus_lat_deg", _focus_lat_deg)
	_shader_mat.set_shader_parameter("globe_factor", _globe_factor)
	_shader_mat.set_shader_parameter("mexico_lon_min", _mex_lon_min)
	_shader_mat.set_shader_parameter("mexico_lon_max", _mex_lon_max)
	_shader_mat.set_shader_parameter("mexico_lat_min", _mex_lat_min)
	_shader_mat.set_shader_parameter("mexico_lat_max", _mex_lat_max)
	_shader_mat.set_shader_parameter("has_world_layer", false)

	_mesh_instance = MeshInstance3D.new()
	_mesh_instance.name = "EarthMapMesh"
	_mesh_instance.mesh = plane
	_mesh_instance.custom_aabb = EARTH_CUSTOM_AABB
	_mesh_instance.material_override = _shader_mat
	add_child(_mesh_instance)

func _resolve_dir(reported_key: String, sentinel_file: String, rel_subpath: String) -> String:
	var info := UiStore.get_map_info()
	var reported := str(info.get(reported_key, ""))
	if not reported.is_empty() and FileAccess.file_exists(reported.path_join(sentinel_file)):
		return reported
	var proj_root := ProjectSettings.globalize_path("res://")
	for cand in [proj_root.path_join("../").path_join(rel_subpath), proj_root.path_join(rel_subpath), rel_subpath]:
		if FileAccess.file_exists(cand.path_join(sentinel_file)):
			return cand
	return ""

## Loads 16-bit heightmap.r16 (preferred, ADR-004 / R-11) or falls back to heightmap.png.
func load_heightmap_from_dir(map_dir: String, expected_w: int = 1024, expected_h: int = 664) -> Image:
	var r16_path := map_dir.path_join("heightmap.r16")
	if FileAccess.file_exists(r16_path) and expected_w > 0 and expected_h > 0:
		var raw_bytes := FileAccess.get_file_as_bytes(r16_path)
		if raw_bytes.size() == expected_w * expected_h * 2:
			var r16_img := Image.create_from_data(expected_w, expected_h, false, Image.FORMAT_R16, raw_bytes)
			if r16_img != null and not r16_img.is_empty():
				var rf_img := r16_img.duplicate()
				rf_img.convert(Image.FORMAT_RF)
				_height_floats = rf_img.get_data().to_float32_array()
				_height_w = expected_w
				_height_h = expected_h
				_heightmap_is_16bit = true
				return r16_img

	var png_img := Image.load_from_file(map_dir.path_join("heightmap.png"))
	if png_img == null or png_img.is_empty():
		_height_floats = PackedFloat32Array()
		_height_w = 0
		_height_h = 0
		_heightmap_is_16bit = false
		return null

	var fallback_rf := png_img.duplicate()
	fallback_rf.convert(Image.FORMAT_RF)
	_height_floats = fallback_rf.get_data().to_float32_array()
	_height_w = png_img.get_width()
	_height_h = png_img.get_height()
	_heightmap_is_16bit = false
	return png_img

func _load_static_map_textures() -> void:
	var info := UiStore.get_map_info()
	var map_dir := _resolve_dir("map_dir", "map_ids.png", "data/maps/mexico")
	if not map_dir.is_empty():
		var ids_img := Image.load_from_file(map_dir.path_join("map_ids.png"))
		var height_img := load_heightmap_from_dir(map_dir, int(info.get("width", 1024)), int(info.get("height", 664)))
		var sdf_img := Image.load_from_file(map_dir.path_join("borders_sdf.png"))
		if ids_img != null and height_img != null and sdf_img != null:
			_shader_mat.set_shader_parameter("mexico_ids_tex", ImageTexture.create_from_image(ids_img))
			_shader_mat.set_shader_parameter("mexico_heightmap_tex", ImageTexture.create_from_image(height_img))
			_shader_mat.set_shader_parameter("mexico_borders_sdf_tex", ImageTexture.create_from_image(sdf_img))
		else:
			push_error("Failed to load compiled Mexico map textures from: %s" % map_dir)

	var world_dir := _resolve_dir("world_dir", "world_ids.png", "data/maps/world_mvp")
	if not world_dir.is_empty():
		var w_ids := Image.load_from_file(world_dir.path_join("world_ids.png"))
		var w_sdf := Image.load_from_file(world_dir.path_join("world_borders_sdf.png"))
		var w_h := Image.load_from_file(world_dir.path_join("world_heightmap.png"))
		if w_ids != null and w_sdf != null and w_h != null:
			_shader_mat.set_shader_parameter("world_ids_tex", ImageTexture.create_from_image(w_ids))
			_shader_mat.set_shader_parameter("world_borders_sdf_tex", ImageTexture.create_from_image(w_sdf))
			_shader_mat.set_shader_parameter("world_heightmap_tex", ImageTexture.create_from_image(w_h))
			_shader_mat.set_shader_parameter("has_world_layer", true)
			_world_layer_loaded = true
		else:
			push_error("Failed to load compiled World map textures from: %s" % world_dir)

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

func set_camera_view(focus_lon_deg: float, focus_lat_deg: float, altitude: float, globe_factor: float) -> void:
	_focus_lon_deg = GlobeProj.wrap_lon_deg(focus_lon_deg)
	_focus_lat_deg = clampf(focus_lat_deg, -85.0, 85.0)
	_altitude = altitude
	_globe_factor = clampf(globe_factor, 0.0, 1.0)
	if _shader_mat != null:
		_shader_mat.set_shader_parameter("focus_lon_deg", _focus_lon_deg)
		_shader_mat.set_shader_parameter("focus_lat_deg", _focus_lat_deg)
		_shader_mat.set_shader_parameter("globe_factor", _globe_factor)
	_update_label_transforms()

func set_zoom_progress(progress: float) -> void:
	set_camera_view(_focus_lon_deg, _focus_lat_deg, lerpf(4.0, 38.0, clampf(progress, 0.0, 1.0)), progress)

func get_last_lut_upload_us() -> int:
	return _last_lut_upload_us

func get_label_rebuild_count() -> int:
	return _label_rebuild_count

func get_label_tier_count(tier: int) -> int:
	var count := 0
	for t in _label_tiers:
		if t == tier:
			count += 1
	return count

func is_heightmap_16bit() -> bool:
	return _heightmap_is_16bit

func is_world_layer_loaded() -> bool:
	return _world_layer_loaded

func lon_lat_to_mexico_uv(lon_deg: float, lat_deg: float) -> Vector2:
	var lon_w := GlobeProj.wrap_lon_deg(lon_deg)
	return Vector2(
		(lon_w - _mex_lon_min) / maxf(_mex_lon_max - _mex_lon_min, 0.001),
		(_mex_lat_max - lat_deg) / maxf(_mex_lat_max - _mex_lat_min, 0.001)
	)

func mexico_uv_to_lon_lat(u: float, v: float) -> Vector2:
	return Vector2(lerpf(_mex_lon_min, _mex_lon_max, u), lerpf(_mex_lat_max, _mex_lat_min, v))

func sample_height_norm_at_uv(u: float, v: float) -> float:
	if _height_floats.is_empty() or _height_w <= 1 or _height_h <= 1:
		return 0.0
	if u < 0.0 or u > 1.0 or v < 0.0 or v > 1.0:
		return 0.0
	var fx := clampf(u * float(_height_w) - 0.5, 0.0, float(_height_w - 1))
	var fy := clampf(v * float(_height_h) - 0.5, 0.0, float(_height_h - 1))
	var x0 := int(floor(fx))
	var y0 := int(floor(fy))
	var x1 := mini(x0 + 1, _height_w - 1)
	var y1 := mini(y0 + 1, _height_h - 1)
	var tx := fx - float(x0)
	var ty := fy - float(y0)
	var row0 := y0 * _height_w
	var row1 := y1 * _height_w
	var h0 := _height_floats[row0 + x0] + (_height_floats[row0 + x1] - _height_floats[row0 + x0]) * tx
	var h1 := _height_floats[row1 + x0] + (_height_floats[row1 + x1] - _height_floats[row1 + x0]) * tx
	return h0 + (h1 - h0) * ty

func sample_height_norm_at_lon_lat(lon_deg: float, lat_deg: float) -> float:
	var uv := lon_lat_to_mexico_uv(lon_deg, lat_deg)
	if uv.x < 0.0 or uv.x > 1.0 or uv.y < 0.0 or uv.y > 1.0:
		return 0.0
	return sample_height_norm_at_uv(uv.x, uv.y)

func sample_height_world_at_lon_lat(lon_deg: float, lat_deg: float) -> float:
	return sample_height_norm_at_lon_lat(lon_deg, lat_deg) * HEIGHT_SCALE * (1.0 - 0.85 * _globe_factor)

func geo_to_surface_point_at(
	lon_deg: float,
	lat_deg: float,
	focus_lon_deg: float,
	focus_lat_deg: float,
	globe_factor: float,
	include_height: bool = true
) -> Vector3:
	var res := GlobeProj.geo_to_base_point_and_normal(lon_deg, lat_deg, focus_lon_deg, focus_lat_deg, globe_factor)
	var p_base: Vector3 = res[0]
	if not include_height:
		return p_base
	var n_base: Vector3 = res[1]
	var disp := sample_height_norm_at_lon_lat(lon_deg, lat_deg) * HEIGHT_SCALE * (1.0 - 0.85 * globe_factor)
	return p_base + n_base * disp

func geo_to_surface_point(lon_deg: float, lat_deg: float, include_height: bool = true) -> Vector3:
	return geo_to_surface_point_at(lon_deg, lat_deg, _focus_lon_deg, _focus_lat_deg, _globe_factor, include_height)

## Exact all-zoom picking returning Vector2(lon_deg, lat_deg) or Vector2(NAN, NAN) on space miss.
func pick_world_ray_to_lon_lat(ray_origin: Vector3, ray_dir: Vector3) -> Vector2:
	return pick_ray_at_view(ray_origin, ray_dir, _focus_lon_deg, _focus_lat_deg, _globe_factor)

func pick_ray_at_view(
	ray_origin: Vector3,
	ray_dir: Vector3,
	focus_lon_deg: float,
	focus_lat_deg: float,
	globe_factor: float
) -> Vector2:
	var dir := ray_dir.normalized()
	if globe_factor >= 0.99:
		return GlobeProj.pick_sphere_ray(ray_origin, dir, focus_lon_deg, focus_lat_deg)
	if globe_factor <= 0.01:
		var sampler := Callable(self, "sample_height_norm_at_lon_lat") if not _height_floats.is_empty() else Callable()
		return GlobeProj.pick_flat_ray(ray_origin, dir, focus_lon_deg, focus_lat_deg, HEIGHT_SCALE, sampler)
	return GlobeProj.pick_transition_ray(ray_origin, dir, focus_lon_deg, focus_lat_deg, globe_factor)

## In-place language refresh: zero Label3D destroy/create churn on EN <-> ES toggles (G-06).
func _on_language_changed(_lang: String) -> void:
	for i in range(_label_nodes.size()):
		var next_text := UiStore.tr_key(_label_keys[i]).to_upper()
		if _label_nodes[i].text != next_text:
			_label_nodes[i].text = next_text

## Victoria 3 DD #76 guardrail: rebuild Label3D nodes ONLY when labels_version changes.
func _on_labels_updated(labels: Array, labels_version: int) -> void:
	if _labels_root == null:
		return
	if labels_version == _last_labels_version and not _label_nodes.is_empty():
		return
	_last_labels_version = labels_version

	for child in _labels_root.get_children():
		child.queue_free()
	_label_nodes.clear()
	_label_keys.clear()
	_label_lons.clear()
	_label_lats.clear()
	_label_tiers.clear()
	_label_base_heights.clear()

	_labels_root.position = Vector3.ZERO
	_label_rebuild_count += 1

	for item in labels:
		if not (item is Dictionary):
			continue
		var text_key: String = str(item.get("text_key", ""))
		var loc_count: int = int(item.get("location_count", 1))
		var tier: int = int(item.get("tier", 1))
		var lon_deg: float
		var lat_deg: float
		if item.has("lon") and item.has("lat"):
			lon_deg = float(item.get("lon", -102.0))
			lat_deg = float(item.get("lat", 23.5))
		else:
			var fallback_geo := mexico_uv_to_lon_lat(float(item.get("u", 0.5)), float(item.get("v", 0.5)))
			lon_deg = fallback_geo.x
			lat_deg = fallback_geo.y

		var lbl := Label3D.new()
		lbl.text = UiStore.tr_key(text_key).to_upper()
		if tier == 0:
			lbl.pixel_size = 0.0145
			lbl.font_size = clampi(32 + mini(loc_count, 10), 34, 44)
			lbl.outline_size = 9
		elif tier == 2:
			lbl.pixel_size = 0.00145
			lbl.font_size = 30
			lbl.outline_size = 6
		else:
			lbl.pixel_size = 0.0046
			lbl.font_size = clampi(28 + loc_count, 30, 42)
			lbl.outline_size = 7
		lbl.no_depth_test = true
		lbl.render_priority = 2 if tier == 2 else 1
		lbl.shaded = false

		_labels_root.add_child(lbl)
		_label_nodes.append(lbl)
		_label_keys.append(text_key)
		_label_lons.append(lon_deg)
		_label_lats.append(lat_deg)
		_label_tiers.append(tier)
		_label_base_heights.append(sample_height_norm_at_lon_lat(lon_deg, lat_deg))

	_update_label_transforms()

func _update_label_transforms() -> void:
	if _label_nodes.is_empty():
		return
	var fl := deg_to_rad(_focus_lat_deg)
	var sl := sin(fl)
	var cl := maxf(cos(fl), 0.05)
	var relief := HEIGHT_SCALE * (1.0 - 0.85 * _globe_factor)
	var clearance := LABEL_SURFACE_CLEARANCE * clampf(_altitude / 12.0, 0.22, 2.4)

	var t0_alt_alpha := smoothstep(14.0, 20.0, _altitude)
	var t1_alt_alpha := smoothstep(3.2, 5.2, _altitude) * (1.0 - smoothstep(13.5, 18.0, _altitude))
	var t2_alt_alpha := 1.0 - smoothstep(3.0, 5.8, _altitude)

	var t0_scale := clampf(_altitude / 32.0, 0.72, 1.32)
	var t1_scale := clampf(_altitude / 9.2, 0.65, 1.25)
	var t2_scale := clampf(_altitude / 2.2, 0.55, 1.35)

	for i in range(_label_nodes.size()):
		var lbl := _label_nodes[i]
		var tier := _label_tiers[i]
		var base_alpha := t0_alt_alpha if tier == 0 else (t2_alt_alpha if tier == 2 else t1_alt_alpha)
		if base_alpha <= 0.02:
			lbl.visible = false
			continue

		var res := GlobeProj.geo_to_base_point_and_normal(_label_lons[i], _label_lats[i], _focus_lon_deg, _focus_lat_deg, _globe_factor)
		var p_base: Vector3 = res[0]
		var n_base: Vector3 = res[1]
		var n_sphere: Vector3 = res[2]
		if n_sphere.y < 0.20:
			lbl.visible = false
			continue
		var alpha := base_alpha * smoothstep(0.20, 0.38, n_sphere.y) * 0.94
		if alpha <= 0.02:
			lbl.visible = false
			continue

		lbl.visible = true
		var dlon := deg_to_rad(GlobeProj.wrap_lon_deg(_label_lons[i] - _focus_lon_deg))
		var raw_east := Vector3.RIGHT.lerp(Vector3(cos(dlon), -sin(dlon) * cl, -sin(dlon) * sl), _globe_factor)
		var x_axis := raw_east - n_base * raw_east.dot(n_base)
		x_axis = Vector3.RIGHT if x_axis.length_squared() < 0.0001 else x_axis.normalized()
		var y_axis := n_base.cross(x_axis).normalized()

		var s := t0_scale if tier == 0 else (t2_scale if tier == 2 else t1_scale)
		lbl.position = p_base + n_base * (_label_base_heights[i] * relief + clearance)
		lbl.basis = Basis(x_axis * s, y_axis * s, n_base)
		lbl.modulate = Color(0.95, 0.92, 0.84, alpha) if tier == 0 else (
			Color(0.94, 0.96, 0.99, alpha) if tier == 2 else Color(0.98, 0.95, 0.87, alpha)
		)
		lbl.outline_modulate = Color(0.04, 0.06, 0.10, alpha)
