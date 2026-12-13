extends Node3D

## Visual Phase 1 Focus-Centered 3D Globe <-> Sculpted Mexico Relief Map Renderer (ADR-004).
## Owns the global Earth mesh (384x192) + dedicated high-density 3D Mexico relief mesh (256x166),
## real SRTM/GEBCO satellite DEM/normals/splat/rivers, 5-biome PBR Texture2DArrays, FFT ocean normals,
## unified 280-entry Color LUT, all-zoom picking bridge, and dirty-gated 3-tier Label3D cache.

const GlobeProj = preload("res://scripts/map/globe_projection.gd")

signal globe_factor_changed(globe_factor: float)

const GLOBE_RADIUS: float = GlobeProj.GLOBE_RADIUS
const HEIGHT_SCALE: float = 0.24
const PATCH_CUTOFF_GLOBE_FACTOR: float = 0.18
const LABEL_SURFACE_CLEARANCE: float = 0.09
const EARTH_CUSTOM_AABB: AABB = AABB(Vector3(-65.0, -45.0, -60.0), Vector3(130.0, 50.0, 120.0))

const BIOME_NAMES: Array[String] = ["farmland", "forest", "desert", "rock", "snow"]

# State-area Tier-2 font sizing so compact central Mexican states never collide or overflow (G-B5).
const TIER2_STATE_FONT_SIZES: Dictionary = {
	"state_cdmx": 21, "state_tlaxcala": 21, "state_morelos": 22, "state_aguascalientes": 22,
	"state_colima": 23, "state_queretaro": 23, "state_edomex": 24, "state_guanajuato": 25,
	"state_hidalgo": 25, "state_nayarit": 26, "state_tabasco": 26,
	"state_chihuahua": 34, "state_sonora": 34, "state_coahuila": 33, "state_durango": 32,
	"state_oaxaca": 32, "state_jalisco": 32, "state_veracruz": 31, "state_chiapas": 31,
	"state_guerrero": 31, "state_tamaulipas": 31, "state_michoacan": 30, "state_nuevo_leon": 30,
	"state_slp": 30, "state_zacatecas": 30, "state_bc": 30, "state_bcs": 30, "state_sinaloa": 30,
}

var _mesh_instance: MeshInstance3D = null
var _mexico_mesh: MeshInstance3D = null
var _shader_mat: ShaderMaterial = null
var _mex_patch_mat: ShaderMaterial = null
var _labels_root: Node3D = null
var _height_floats: PackedFloat32Array = PackedFloat32Array()
var _height_w: int = 0
var _height_h: int = 0
var _heightmap_is_16bit: bool = false
var _world_layer_loaded: bool = false
var _paper_grain_loaded: bool = false
var _pbr_biomes_loaded: bool = false

var _mex_lon_min: float = -118.5
var _mex_lon_max: float = -86.5
var _mex_lat_min: float = 14.0
var _mex_lat_max: float = 33.0

var _focus_lon_deg: float = -102.0
var _focus_lat_deg: float = 23.5
var _altitude: float = 9.5
var _globe_factor: float = 0.0
var _map_mode: int = 0
var _cam_pos: Vector3 = Vector3(0.0, 9.5, 3.0)
var _view_initialized: bool = false

var _lut_image: Image = null
var _lut_tex: ImageTexture = null
var _last_lut_upload_us: int = 0
var _label_rebuild_count: int = 0
var _label_transform_update_count: int = 0
var _last_labels_version: int = -1

var _label_nodes: Array[Label3D] = []
var _label_keys: PackedStringArray = PackedStringArray()
var _label_lons: PackedFloat32Array = PackedFloat32Array()
var _label_lats: PackedFloat32Array = PackedFloat32Array()
var _label_tiers: PackedInt32Array = PackedInt32Array()
var _label_base_heights: PackedFloat32Array = PackedFloat32Array()

func _ready() -> void:
	_read_map_bounds()
	_cam_pos = GlobeProj.camera_pose_for_altitude(_altitude).origin
	_build_map_meshes()
	_labels_root = Node3D.new()
	_labels_root.name = "CachedMapLabels"
	add_child(_labels_root)
	_load_static_map_textures()

	UiStore.lut_updated.connect(_on_lut_updated)
	UiStore.labels_updated.connect(_on_labels_updated)
	UiStore.language_changed.connect(_on_language_changed)
	UiStore.top_bar_updated.connect(_on_top_bar_updated)
	if not UiStore.top_bar_cache.is_empty():
		_on_top_bar_updated(UiStore.top_bar_cache)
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

func _set_both_param(param: StringName, val: Variant) -> void:
	if _shader_mat != null:
		_shader_mat.set_shader_parameter(param, val)
	if _mex_patch_mat != null:
		_mex_patch_mat.set_shader_parameter(param, val)

func _build_map_meshes() -> void:
	var shader: Shader = load("res://shaders/map_surface.gdshader")
	_shader_mat = ShaderMaterial.new()
	_shader_mat.shader = shader
	_mex_patch_mat = ShaderMaterial.new()
	_mex_patch_mat.shader = shader

	for kv in [
		["globe_radius", GLOBE_RADIUS], ["focus_lon_deg", _focus_lon_deg],
		["focus_lat_deg", _focus_lat_deg], ["globe_factor", _globe_factor],
		["camera_altitude", _altitude], ["map_mode", _map_mode],
		["has_world_layer", false], ["has_paper_grain", false],
		["has_mexico_satellite", false], ["has_pbr_biomes", false], ["has_water_normal", false],
		["mexico_lon_min", _mex_lon_min], ["mexico_lon_max", _mex_lon_max],
		["mexico_lat_min", _mex_lat_min], ["mexico_lat_max", _mex_lat_max],
	]:
		_set_both_param(kv[0], kv[1])

	_shader_mat.set_shader_parameter("is_mexico_patch", false)
	_shader_mat.set_shader_parameter("height_scale", 0.0)
	_mex_patch_mat.set_shader_parameter("is_mexico_patch", true)
	_mex_patch_mat.set_shader_parameter("height_scale", HEIGHT_SCALE)

	var earth_plane := PlaneMesh.new()
	earth_plane.size = Vector2(2.0, 2.0)
	earth_plane.subdivide_width = 384
	earth_plane.subdivide_depth = 192
	_mesh_instance = MeshInstance3D.new()
	_mesh_instance.name = "EarthMapMesh"
	_mesh_instance.mesh = earth_plane
	_mesh_instance.custom_aabb = EARTH_CUSTOM_AABB
	_mesh_instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_mesh_instance.material_override = _shader_mat
	add_child(_mesh_instance)

	# Dedicated high-density 3D sculpted Mexico mesh (256x166 = 42,496 verts -> ~60x higher relief density).
	var mex_plane := PlaneMesh.new()
	mex_plane.size = Vector2(2.0, 2.0)
	mex_plane.subdivide_width = 256
	mex_plane.subdivide_depth = 166
	_mexico_mesh = MeshInstance3D.new()
	_mexico_mesh.name = "MexicoReliefMesh"
	_mexico_mesh.mesh = mex_plane
	_mexico_mesh.custom_aabb = EARTH_CUSTOM_AABB
	_mexico_mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON
	_mexico_mesh.material_override = _mex_patch_mat
	add_child(_mexico_mesh)
	_sync_mexico_patch_visibility()

func _sync_mexico_patch_visibility() -> void:
	var active := _globe_factor < PATCH_CUTOFF_GLOBE_FACTOR
	if _mexico_mesh != null:
		_mexico_mesh.visible = active
	_set_both_param("mexico_patch_active", active)

func _resolve_dir(reported_key: String, sentinel_file: String, rel_subpath: String) -> String:
	var reported := str(UiStore.get_map_info().get(reported_key, ""))
	if not reported.is_empty() and FileAccess.file_exists(reported.path_join(sentinel_file)):
		return reported
	var proj_root := ProjectSettings.globalize_path("res://")
	for cand in [proj_root.path_join("../").path_join(rel_subpath), proj_root.path_join(rel_subpath), rel_subpath]:
		if FileAccess.file_exists(cand.path_join(sentinel_file)):
			return cand
	return ""

## Loads 16-bit heightmap.r16 (preferred, ADR-004 / R-11) for zero-banding 3D relief & raymarch picking.
func load_heightmap_from_dir(map_dir: String, expected_w: int = 2048, expected_h: int = 1328) -> Image:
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

func _create_mipmapped_tex(img: Image) -> ImageTexture:
	var copy: Image = img.duplicate()
	if not copy.has_mipmaps():
		copy.generate_mipmaps()
	return ImageTexture.create_from_image(copy)

func _build_pbr_texture_array(suffix: String) -> Texture2DArray:
	var imgs: Array[Image] = []
	for bname in BIOME_NAMES:
		var res: Resource = load("res://assets/terrain/biome_%s_%s.png" % [bname, suffix])
		if not (res is Texture2D):
			return null
		var img: Image = (res as Texture2D).get_image()
		if img == null or img.is_empty():
			return null
		var copy: Image = img.duplicate()
		if copy.is_compressed():
			copy.decompress()
		if copy.get_format() != Image.FORMAT_RGB8:
			copy.convert(Image.FORMAT_RGB8)
		if not copy.has_mipmaps():
			copy.generate_mipmaps()
		imgs.append(copy)
	var arr := Texture2DArray.new()
	if arr.create_from_images(imgs) != OK:
		return null
	return arr

func _load_static_map_textures() -> void:
	var info := UiStore.get_map_info()
	var map_dir := _resolve_dir("map_dir", "map_ids.png", "data/maps/mexico")
	if not map_dir.is_empty():
		var ids_img := Image.load_from_file(map_dir.path_join("map_ids.png"))
		var height_img := load_heightmap_from_dir(map_dir, int(info.get("width", 2048)), int(info.get("height", 1328)))
		var sdf_img := Image.load_from_file(map_dir.path_join("borders_sdf.png"))
		if ids_img != null and height_img != null and sdf_img != null:
			_set_both_param("mexico_ids_tex", ImageTexture.create_from_image(ids_img))
			_set_both_param("mexico_heightmap_tex", ImageTexture.create_from_image(height_img))
			_set_both_param("mexico_borders_sdf_tex", _create_mipmapped_tex(sdf_img))
		else:
			push_error("Failed to load compiled Mexico map textures from: %s" % map_dir)

		var nrm_path := map_dir.path_join("terrain_normal.png")
		var splat_path := map_dir.path_join("terrain_splat.png")
		if FileAccess.file_exists(nrm_path) and FileAccess.file_exists(splat_path):
			var nrm_img := Image.load_from_file(nrm_path)
			var splat_img := Image.load_from_file(splat_path)
			if nrm_img != null and splat_img != null:
				_set_both_param("mexico_terrain_normal_tex", _create_mipmapped_tex(nrm_img))
				_set_both_param("mexico_terrain_splat_tex", _create_mipmapped_tex(splat_img))
				_set_both_param("has_mexico_satellite", true)

	var world_dir := _resolve_dir("world_dir", "world_ids.png", "data/maps/world_mvp")
	if not world_dir.is_empty():
		var w_ids := Image.load_from_file(world_dir.path_join("world_ids.png"))
		var w_sdf := Image.load_from_file(world_dir.path_join("world_borders_sdf.png"))
		var w_h := Image.load_from_file(world_dir.path_join("world_heightmap.png"))
		if w_ids != null and w_sdf != null and w_h != null:
			_set_both_param("world_ids_tex", ImageTexture.create_from_image(w_ids))
			_set_both_param("world_borders_sdf_tex", _create_mipmapped_tex(w_sdf))
			_set_both_param("world_heightmap_tex", _create_mipmapped_tex(w_h))
			_set_both_param("has_world_layer", true)
			_world_layer_loaded = true
		else:
			push_error("Failed to load compiled World map textures from: %s" % world_dir)

	var paper_res: Resource = load("res://assets/ui/cartography/paper_grain.png")
	if paper_res is Texture2D:
		var raw_img: Image = (paper_res as Texture2D).get_image()
		if raw_img != null and not raw_img.is_empty():
			_set_both_param("paper_grain_tex", _create_mipmapped_tex(raw_img))
			_set_both_param("has_paper_grain", true)
			_paper_grain_loaded = true

	var albedo_arr := _build_pbr_texture_array("albedo")
	var normal_arr := _build_pbr_texture_array("normal")
	if albedo_arr != null and normal_arr != null:
		_set_both_param("biome_albedo_arr", albedo_arr)
		_set_both_param("biome_normal_arr", normal_arr)
		_set_both_param("has_pbr_biomes", true)
		_pbr_biomes_loaded = true

	var water_res: Resource = load("res://assets/terrain/water_normal.png")
	if water_res is Texture2D:
		var w_img: Image = (water_res as Texture2D).get_image()
		if w_img != null and not w_img.is_empty():
			_set_both_param("water_normal_tex", _create_mipmapped_tex(w_img))
			_set_both_param("has_water_normal", true)

func _on_lut_updated(lut_bytes: PackedByteArray, location_count: int, _lut_version: int) -> void:
	if _shader_mat == null or location_count <= 0 or lut_bytes.size() != location_count * 3 * 4:
		return
	var t0 := Time.get_ticks_usec()
	if _lut_image == null or _lut_image.get_width() != location_count:
		_lut_image = Image.create_from_data(location_count, 3, false, Image.FORMAT_RGBA8, lut_bytes)
		_lut_tex = ImageTexture.create_from_image(_lut_image)
		_set_both_param("lut_tex", _lut_tex)
		_set_both_param("location_count", location_count)
	else:
		_lut_image.set_data(location_count, 3, false, Image.FORMAT_RGBA8, lut_bytes)
		_lut_tex.update(_lut_image)
	_last_lut_upload_us = Time.get_ticks_usec() - t0

func set_camera_view(focus_lon_deg: float, focus_lat_deg: float, altitude: float, globe_factor: float, cam_pos: Vector3 = Vector3(NAN, NAN, NAN)) -> void:
	var next_lon := GlobeProj.wrap_lon_deg(focus_lon_deg)
	var next_lat := clampf(focus_lat_deg, -85.0, 85.0)
	var next_gf := clampf(globe_factor, 0.0, 1.0)
	var next_cam := GlobeProj.camera_pose_for_altitude(altitude).origin if is_nan(cam_pos.x) else cam_pos
	if _view_initialized and absf(GlobeProj.wrap_lon_deg(next_lon - _focus_lon_deg)) <= 1e-5 \
			and absf(next_lat - _focus_lat_deg) <= 1e-5 and absf(altitude - _altitude) <= 1e-5 \
			and absf(next_gf - _globe_factor) <= 1e-5 and next_cam.distance_squared_to(_cam_pos) <= 1e-10:
		return

	var gf_changed := (not _view_initialized) or absf(next_gf - _globe_factor) > 1e-5
	_view_initialized = true
	_focus_lon_deg = next_lon
	_focus_lat_deg = next_lat
	_altitude = altitude
	_globe_factor = next_gf
	_cam_pos = next_cam
	_set_both_param("focus_lon_deg", _focus_lon_deg)
	_set_both_param("focus_lat_deg", _focus_lat_deg)
	_set_both_param("globe_factor", _globe_factor)
	_set_both_param("camera_altitude", _altitude)
	_sync_mexico_patch_visibility()
	if gf_changed:
		globe_factor_changed.emit(_globe_factor)
	_update_label_transforms()

func _on_top_bar_updated(data: Dictionary) -> void:
	var next_mode := clampi(int(data.get("map_mode", 0)), 0, 2)
	if next_mode != _map_mode:
		_map_mode = next_mode
		_set_both_param("map_mode", _map_mode)

func set_zoom_progress(progress: float) -> void:
	set_camera_view(_focus_lon_deg, _focus_lat_deg, lerpf(4.0, 38.0, clampf(progress, 0.0, 1.0)), progress)

func get_last_lut_upload_us() -> int: return _last_lut_upload_us
func get_label_rebuild_count() -> int: return _label_rebuild_count
func get_label_transform_update_count() -> int: return _label_transform_update_count
func is_heightmap_16bit() -> bool: return _heightmap_is_16bit
func is_world_layer_loaded() -> bool: return _world_layer_loaded
func is_paper_grain_loaded() -> bool: return _paper_grain_loaded
func is_pbr_biomes_loaded() -> bool: return _pbr_biomes_loaded
func get_globe_factor() -> float: return _globe_factor

func get_label_tier_count(tier: int) -> int:
	var count := 0
	for t in _label_tiers:
		if t == tier:
			count += 1
	return count

func lon_lat_to_mexico_uv(lon_deg: float, lat_deg: float) -> Vector2:
	var lon_w := GlobeProj.wrap_lon_deg(lon_deg)
	return Vector2(
		(lon_w - _mex_lon_min) / maxf(_mex_lon_max - _mex_lon_min, 0.001),
		(_mex_lat_max - lat_deg) / maxf(_mex_lat_max - _mex_lat_min, 0.001)
	)

func mexico_uv_to_lon_lat(u: float, v: float) -> Vector2:
	return Vector2(lerpf(_mex_lon_min, _mex_lon_max, u), lerpf(_mex_lat_max, _mex_lat_min, v))

func sample_height_norm_at_uv(u: float, v: float) -> float:
	if _height_floats.is_empty() or _height_w <= 1 or _height_h <= 1 or u < 0.0 or u > 1.0 or v < 0.0 or v > 1.0:
		return 0.0
	var fx := clampf(u * float(_height_w) - 0.5, 0.0, float(_height_w - 1))
	var fy := clampf(v * float(_height_h) - 0.5, 0.0, float(_height_h - 1))
	var x0 := int(floor(fx))
	var y0 := int(floor(fy))
	var x1 := mini(x0 + 1, _height_w - 1)
	var y1 := mini(y0 + 1, _height_h - 1)
	var row0 := y0 * _height_w
	var row1 := y1 * _height_w
	var h0 := lerpf(_height_floats[row0 + x0], _height_floats[row0 + x1], fx - float(x0))
	var h1 := lerpf(_height_floats[row1 + x0], _height_floats[row1 + x1], fx - float(x0))
	return lerpf(h0, h1, fy - float(y0))

func sample_height_norm_at_lon_lat(lon_deg: float, lat_deg: float) -> float:
	var uv := lon_lat_to_mexico_uv(lon_deg, lat_deg)
	return sample_height_norm_at_uv(uv.x, uv.y)

func _effective_relief_scale(globe_factor: float) -> float:
	return HEIGHT_SCALE * (1.0 - smoothstep(0.0, PATCH_CUTOFF_GLOBE_FACTOR, globe_factor))

func sample_height_world_at_lon_lat(lon_deg: float, lat_deg: float) -> float:
	return sample_height_norm_at_lon_lat(lon_deg, lat_deg) * _effective_relief_scale(_globe_factor)

func geo_to_surface_point_at(lon_deg: float, lat_deg: float, focus_lon_deg: float, focus_lat_deg: float, globe_factor: float, include_height: bool = true) -> Vector3:
	var res := GlobeProj.geo_to_base_point_and_normal(lon_deg, lat_deg, focus_lon_deg, focus_lat_deg, globe_factor)
	var p_base: Vector3 = res[0]
	var eff_h := _effective_relief_scale(globe_factor)
	if not include_height or eff_h < 0.0001:
		return p_base
	var disp := sample_height_norm_at_lon_lat(lon_deg, lat_deg) * eff_h
	return p_base + (res[1] as Vector3) * disp

func geo_to_surface_point(lon_deg: float, lat_deg: float, include_height: bool = true) -> Vector3:
	return geo_to_surface_point_at(lon_deg, lat_deg, _focus_lon_deg, _focus_lat_deg, _globe_factor, include_height)

## Exact all-zoom picking returning Vector2(lon_deg, lat_deg) or Vector2(NAN, NAN) on space miss.
func pick_world_ray_to_lon_lat(ray_origin: Vector3, ray_dir: Vector3) -> Vector2:
	return pick_ray_at_view(ray_origin, ray_dir, _focus_lon_deg, _focus_lat_deg, _globe_factor)

func pick_ray_at_view(ray_origin: Vector3, ray_dir: Vector3, focus_lon_deg: float, focus_lat_deg: float, globe_factor: float) -> Vector2:
	var dir := ray_dir.normalized()
	if globe_factor >= 0.99:
		return GlobeProj.pick_sphere_ray(ray_origin, dir, focus_lon_deg, focus_lat_deg)
	if globe_factor <= 0.01:
		var eff_h := _effective_relief_scale(globe_factor)
		var sampler := Callable(self, "sample_height_norm_at_lon_lat") if (eff_h >= 0.01 and not _height_floats.is_empty()) else Callable()
		return GlobeProj.pick_flat_ray(ray_origin, dir, focus_lon_deg, focus_lat_deg, eff_h, sampler)
	return GlobeProj.pick_transition_ray(ray_origin, dir, focus_lon_deg, focus_lat_deg, globe_factor)

## In-place language refresh: zero Label3D destroy/create churn on EN <-> ES toggles (G-06).
func _on_language_changed(_lang: String) -> void:
	for i in range(_label_nodes.size()):
		var next_text := UiStore.tr_key(_label_keys[i]).to_upper()
		if _label_nodes[i].text != next_text:
			_label_nodes[i].text = next_text

## Victoria 3 DD #76 guardrail: rebuild Label3D nodes ONLY when labels_version changes.
func _on_labels_updated(labels: Array, labels_version: int) -> void:
	if _labels_root == null or (labels_version == _last_labels_version and not _label_nodes.is_empty()):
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
	_label_rebuild_count += 1

	for item in labels:
		if not (item is Dictionary):
			continue
		var text_key: String = str(item.get("text_key", ""))
		var loc_count: int = int(item.get("location_count", 1))
		var tier: int = int(item.get("tier", 1))
		var geo := Vector2(float(item.get("lon", -102.0)), float(item.get("lat", 23.5))) if (item.has("lon") and item.has("lat")) \
			else mexico_uv_to_lon_lat(float(item.get("u", 0.5)), float(item.get("v", 0.5)))

		var lbl := Label3D.new()
		lbl.text = UiStore.tr_key(text_key).to_upper()
		if tier == 0:
			lbl.pixel_size = 0.0145
			lbl.font_size = clampi(32 + mini(loc_count, 10), 34, 44)
			lbl.outline_size = 9
		elif tier == 2:
			lbl.pixel_size = 0.00110
			var sz: int = int(TIER2_STATE_FONT_SIZES.get(text_key, clampi(25 + loc_count * 2, 23, 33)))
			lbl.font_size = sz
			lbl.outline_size = 5 if sz <= 25 else 6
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
		_label_lons.append(geo.x)
		_label_lats.append(geo.y)
		_label_tiers.append(tier)
		_label_base_heights.append(sample_height_norm_at_lon_lat(geo.x, geo.y))

	_update_label_transforms()

func _update_label_transforms() -> void:
	if _label_nodes.is_empty():
		return
	_label_transform_update_count += 1
	var fl := deg_to_rad(_focus_lat_deg)
	var sl := sin(fl)
	var cl := cos(fl)
	var relief := _effective_relief_scale(_globe_factor)
	var clearance := LABEL_SURFACE_CLEARANCE * clampf(_altitude / 12.0, 0.28, 2.4)

	var t0_alt_alpha := smoothstep(10.5, 14.5, _altitude)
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
		var to_cam := _cam_pos - p_base
		var view_dot := n_base.dot(to_cam.normalized()) if to_cam.length_squared() > 1e-8 else 1.0
		if view_dot < 0.30:
			lbl.visible = false
			continue
		var alpha := base_alpha * smoothstep(0.30, 0.52, view_dot) * 0.94
		if alpha <= 0.02:
			lbl.visible = false
			continue

		lbl.visible = true
		var s := t0_scale if tier == 0 else (t2_scale if tier == 2 else t1_scale)
		lbl.position = p_base + n_base * (_label_base_heights[i] * relief + clearance)
		lbl.basis = GlobeProj.label_tangent_basis(_label_lons[i], _label_lats[i], _focus_lon_deg, sl, cl, _globe_factor, n_base, s)
		lbl.modulate = Color(0.95, 0.92, 0.84, alpha) if tier == 0 else (
			Color(0.94, 0.96, 0.99, alpha) if tier == 2 else Color(0.98, 0.95, 0.87, alpha)
		)
		lbl.outline_modulate = Color(0.04, 0.06, 0.10, alpha)
