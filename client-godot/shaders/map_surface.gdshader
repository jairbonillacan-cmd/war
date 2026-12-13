shader_type spatial;
render_mode cull_back, diffuse_burley, specular_schlick_ggx;

// Visual Phase 1: Focus-Centered 3D Globe <-> High-Density Sculpted Mexico Relief PBR Shader (ADR-004)
// Real SRTM/GEBCO satellite DEM + baked normal map + Natural Earth rivers + 5-biome PBR Texture2DArrays + FFT ocean.
uniform sampler2D mexico_ids_tex : filter_nearest, repeat_disable;
uniform sampler2D mexico_heightmap_tex : filter_linear, repeat_disable;
uniform sampler2D mexico_borders_sdf_tex : filter_linear_mipmap_anisotropic, repeat_disable;
uniform sampler2D mexico_terrain_normal_tex : filter_linear_mipmap_anisotropic, repeat_disable;
uniform sampler2D mexico_terrain_splat_tex : filter_linear_mipmap_anisotropic, repeat_disable;

uniform sampler2D world_ids_tex : filter_nearest, repeat_enable;
uniform sampler2D world_heightmap_tex : filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D world_borders_sdf_tex : filter_linear_mipmap_anisotropic, repeat_enable;

uniform sampler2D lut_tex : source_color, filter_nearest, repeat_disable;
uniform sampler2D paper_grain_tex : filter_linear_mipmap, repeat_enable;

uniform sampler2DArray biome_albedo_arr : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray biome_normal_arr : filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D water_normal_tex : filter_linear_mipmap_anisotropic, repeat_enable;

uniform bool is_mexico_patch = false;
uniform bool mexico_patch_active = false;
uniform bool has_world_layer = true;
uniform bool has_paper_grain = false;
uniform bool has_mexico_satellite = false;
uniform bool has_pbr_biomes = false;
uniform bool has_water_normal = false;

uniform int location_count = 280;
uniform int map_mode = 0; // 0 = Political (EU5 zoom blend), 1 = Terrain (Physical PBR), 2 = Supply
uniform float globe_radius = 20.0;
uniform float height_scale = 0.0;
uniform float focus_lon_deg = -102.0;
uniform float focus_lat_deg = 23.5;
uniform float globe_factor : hint_range(0.0, 1.0) = 0.0;
uniform float camera_altitude = 9.5;

uniform float mexico_lon_min = -118.5;
uniform float mexico_lon_max = -86.5;
uniform float mexico_lat_min = 14.0;
uniform float mexico_lat_max = 33.0;

// Cartographic & oceanic palette authored in sRGB and hardware-decoded to linear space.
uniform vec3 deep_ocean_color : source_color = vec3(0.042, 0.116, 0.218);
uniform vec3 mid_ocean_color : source_color = vec3(0.068, 0.192, 0.320);
uniform vec3 coastal_shelf_color : source_color = vec3(0.125, 0.365, 0.475);
uniform vec3 shallow_shoal_color : source_color = vec3(0.195, 0.515, 0.585);
uniform vec3 river_water_color : source_color = vec3(0.095, 0.285, 0.435);
uniform vec3 coastal_foam_color : source_color = vec3(0.820, 0.905, 0.935);
uniform vec3 shore_ink_color : source_color = vec3(0.022, 0.048, 0.088);
uniform vec3 grid_line_color : source_color = vec3(0.140, 0.235, 0.355);
uniform vec3 state_border_color : source_color = vec3(0.085, 0.095, 0.125);
uniform vec3 terrain_border_color : source_color = vec3(0.165, 0.140, 0.115);
uniform vec3 intl_border_color : source_color = vec3(0.055, 0.062, 0.085);
uniform vec3 coast_border_color : source_color = vec3(0.032, 0.060, 0.105);
uniform vec3 hachure_ink_color : source_color = vec3(0.095, 0.105, 0.125);
uniform vec3 same_state_highlight_color : source_color = vec3(0.950, 0.900, 0.720);
uniform vec3 hover_highlight_color : source_color = vec3(1.000, 0.970, 0.860);
uniform vec3 select_highlight_color : source_color = vec3(1.000, 0.860, 0.420);
uniform vec3 atmosphere_color : source_color = vec3(0.240, 0.580, 0.960);

const float COAST_ZERO = 128.0 / 255.0;
const float PATCH_CUTOFF_GF = 0.18;

varying float v_lon_deg;
varying float v_lat_deg;

vec3 srgb_to_lin(vec3 c) {
	return pow(max(c, vec3(0.0)), vec3(2.2));
}

float hash21(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(
		mix(hash21(i), hash21(i + vec2(1.0, 0.0)), u.x),
		mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x),
		u.y
	);
}

// Dual-scale rotated UV sampling eliminates all visual tiling repetition at any zoom level.
void sample_biome_dual(int layer, vec2 geo_uv, float detail_zoom, out vec3 col, out vec3 nrm) {
	vec2 uv_fine = geo_uv * 1.45;
	vec2 uv_macro = mat2(vec2(0.80, -0.60), vec2(0.60, 0.80)) * (geo_uv * 0.48) + vec2(0.37, 0.19);
	float l_f = float(layer);
	vec3 c_fine = texture(biome_albedo_arr, vec3(uv_fine, l_f)).rgb;
	vec3 c_macro = texture(biome_albedo_arr, vec3(uv_macro, l_f)).rgb;
	col = mix(c_macro, c_fine, mix(0.45, 0.72, detail_zoom));

	vec3 n_fine = texture(biome_normal_arr, vec3(uv_fine, l_f)).rgb * 2.0 - 1.0;
	vec3 n_macro = texture(biome_normal_arr, vec3(uv_macro, l_f)).rgb * 2.0 - 1.0;
	nrm = normalize(mix(n_macro, n_fine, 0.65));
}

// UDN tangent-space normal map blending (combines real satellite DEM normal + PBR micro-normal).
vec3 blend_normals_udn(vec3 base_n, vec3 detail_n, float detail_weight) {
	vec3 dn = mix(vec3(0.0, 0.0, 1.0), detail_n, detail_weight);
	return normalize(vec3(base_n.xy + dn.xy, max(base_n.z, 0.15)));
}

void vertex() {
	float dlon;
	float lat;
	float lon_unwrapped;
	float lat_deg;

	if (is_mexico_patch) {
		lon_unwrapped = mix(mexico_lon_min, mexico_lon_max, UV.x);
		lat_deg = mix(mexico_lat_max, mexico_lat_min, UV.y);
		float dlon_deg = mod(lon_unwrapped - focus_lon_deg + 180.0, 360.0) - 180.0;
		dlon = radians(dlon_deg);
		lat = radians(lat_deg);
	} else {
		dlon = (UV.x - 0.5) * 2.0 * PI;
		lat = (0.5 - UV.y) * PI;
		lon_unwrapped = focus_lon_deg + degrees(dlon);
		lat_deg = degrees(lat);
	}

	float fl = radians(focus_lat_deg);
	float sl = sin(fl);
	float cl = cos(fl);

	float sx0 = cos(lat) * sin(dlon);
	float sy0 = sin(lat);
	float sz0 = cos(lat) * cos(dlon);

	vec3 n_sphere = vec3(sx0, sy0 * sl + sz0 * cl, -sy0 * cl + sz0 * sl);
	vec3 p_sphere = vec3(
		globe_radius * n_sphere.x,
		globe_radius * (n_sphere.y - 1.0),
		globe_radius * n_sphere.z
	);
	vec3 p_flat = vec3(
		globe_radius * dlon * max(cl, 0.05),
		0.0,
		globe_radius * (fl - lat)
	);
	vec3 n_flat = vec3(0.0, 1.0, 0.0);

	vec3 p_base = mix(p_flat, p_sphere, globe_factor);
	// Guard antipode g=0.5 zero-length normal so normalize() never produces NaN (G-B1).
	vec3 n_raw = mix(n_flat, n_sphere, globe_factor);
	vec3 n_base = length(n_raw) > 1e-4 ? normalize(n_raw) : n_sphere;

	// Sculpted 3D Mexico vertex relief on the dedicated 256x166 patch (smoothly zeroed before globe morph).
	float disp = 0.0;
	if (is_mexico_patch && height_scale > 0.0001) {
		float relief_fade = 1.0 - smoothstep(0.0, PATCH_CUTOFF_GF, globe_factor);
		if (relief_fade > 0.001 && texture(mexico_ids_tex, UV).a > 0.5) {
			float h_mex = texture(mexico_heightmap_tex, UV).r;
			vec2 w_uv = vec2(
				lon_unwrapped / 360.0 + 0.5,
				clamp((90.0 - lat_deg) / 180.0, 0.0005, 0.9995)
			);
			float intl_taper = has_world_layer
				? smoothstep(0.0, 0.14, texture(world_borders_sdf_tex, w_uv).r)
				: 1.0;
			disp = h_mex * height_scale * relief_fade * intl_taper;
		}
	}

	VERTEX = p_base + n_base * disp;
	NORMAL = n_base;
	// Consistent East tangent so NORMAL_MAP aligns accurately across both flat & globe frames.
	vec3 raw_east = mix(vec3(1.0, 0.0, 0.0), vec3(cos(dlon), -sin(dlon) * cl, -sin(dlon) * sl), globe_factor);
	vec3 tang = raw_east - n_base * dot(raw_east, n_base);
	TANGENT = length(tang) > 1e-4 ? normalize(tang) : vec3(1.0, 0.0, 0.0);
	BINORMAL = normalize(cross(n_base, TANGENT));

	v_lon_deg = lon_unwrapped;
	v_lat_deg = lat_deg;
}

vec3 compute_world_hillshade_normal(vec2 world_uv) {
	if (!has_world_layer) {
		return vec3(0.0, 0.0, 1.0);
	}
	vec2 w_texel = 1.0 / vec2(textureSize(world_heightmap_tex, 0));
	float w_l = texture(world_heightmap_tex, vec2(world_uv.x - w_texel.x, world_uv.y)).r;
	float w_r = texture(world_heightmap_tex, vec2(world_uv.x + w_texel.x, world_uv.y)).r;
	float w_u = texture(world_heightmap_tex, vec2(world_uv.x, clamp(world_uv.y - w_texel.y, 0.0005, 0.9995))).r;
	float w_d = texture(world_heightmap_tex, vec2(world_uv.x, clamp(world_uv.y + w_texel.y, 0.0005, 0.9995))).r;
	vec2 g = vec2(w_r - w_l, w_d - w_u) * 18.0;
	return normalize(vec3(-g.x, g.y, 1.0));
}

void compute_ocean_surface(
	vec3 world_sdf,
	float w_sb_fw,
	vec3 mex_sdf,
	float m_coast_fw,
	float mex_box_fade,
	float mex_bathy,
	float g15_line,
	float g5_line,
	float detail_zoom,
	vec2 geo_pos,
	out vec3 ocean_col,
	out vec3 water_nrm,
	out float foam_mask
) {
	float w_shelf = has_world_layer ? pow(1.0 - smoothstep(0.0, 0.85, world_sdf.g), 1.4) : 0.0;
	float m_sdf_shelf = smoothstep(0.24, COAST_ZERO, mex_sdf.b);
	float m_shelf = has_mexico_satellite ? mix(m_sdf_shelf, mex_bathy, 0.78) : m_sdf_shelf;
	float shelf = mix(w_shelf, max(w_shelf * 0.55, m_shelf), mex_box_fade * (1.0 - globe_factor * 0.65));

	// 3-stop real bathymetric ocean gradient (abyssal navy -> shelf blue -> turquoise reefs).
	vec3 base_sea = mix(deep_ocean_color, mid_ocean_color, smoothstep(0.08, 0.58, shelf));
	vec3 near_shoal = mix(coastal_shelf_color, shallow_shoal_color, detail_zoom * 0.82);
	ocean_col = mix(base_sea, near_shoal, smoothstep(0.45, 0.96, shelf) * mix(0.68, 0.95, detail_zoom));

	// Dual-scrolling FFT ocean wave normal map for realistic specular sunlight glints.
	water_nrm = vec3(0.0, 0.0, 1.0);
	if (has_water_normal) {
		vec2 w_uv1 = geo_pos * 1.45 + vec2(TIME * 0.011, -TIME * 0.008);
		vec2 w_uv2 = mat2(vec2(0.86, 0.50), vec2(-0.50, 0.86)) * (geo_pos * 3.10) + vec2(-TIME * 0.009, TIME * 0.013);
		vec3 wn1 = texture(water_normal_tex, w_uv1).rgb * 2.0 - 1.0;
		vec3 wn2 = texture(water_normal_tex, w_uv2).rgb * 2.0 - 1.0;
		float wave_amp = mix(0.32, 0.95, detail_zoom) * (1.0 - globe_factor * 0.82);
		water_nrm = normalize(vec3((wn1.xy + wn2.xy * 0.65) * wave_amp, 1.0));
	}

	// Subtle animated shoreline foam hugging Mexico's coast when zoomed in.
	float coast_dist = abs(mex_sdf.b - COAST_ZERO);
	float foam_wave = sin(coast_dist * 190.0 - TIME * 1.8) * 0.5 + 0.5;
	float foam_band = (1.0 - smoothstep(0.002, 0.022, coast_dist)) * mex_box_fade * detail_zoom;
	foam_mask = foam_band * mix(0.30, 0.65, foam_wave) * (1.0 - globe_factor);
	ocean_col = mix(ocean_col, coastal_foam_color, foam_mask * 0.62);

	// Geographic graticule fades cleanly at close physical zoom so coastal bays look natural.
	float grid_alpha = (g15_line * mix(0.20, 0.15, globe_factor) + g5_line * 0.09 * (1.0 - globe_factor)) * (1.0 - detail_zoom * 0.85);
	ocean_col = mix(ocean_col, grid_line_color, clamp(grid_alpha, 0.0, 0.28));

	// Crisp dark shoreline ink (softer at close physical zoom where beaches & foam take over).
	float w_shore = has_world_layer
		? (1.0 - smoothstep(0.0, w_sb_fw * 1.25 + 0.004, abs(world_sdf.b - COAST_ZERO)))
		: 0.0;
	float m_shore = 1.0 - smoothstep(0.0, m_coast_fw * 1.25 + 0.005, abs(mex_sdf.b - COAST_ZERO));
	float shore_ink = mix(w_shore, max(w_shore, m_shore), mex_box_fade * (1.0 - globe_factor * 0.5));
	ocean_col = mix(ocean_col, shore_ink_color, shore_ink * mix(0.68, 0.22, detail_zoom));
}

void fragment() {
	float lon_wrapped = mod(v_lon_deg + 180.0, 360.0) - 180.0;
	vec2 world_uv = vec2(
		v_lon_deg / 360.0 + 0.5,
		clamp((90.0 - v_lat_deg) / 180.0, 0.0005, 0.9995)
	);

	float mex_u = (lon_wrapped - mexico_lon_min) / max(mexico_lon_max - mexico_lon_min, 0.001);
	float mex_v = (mexico_lat_max - v_lat_deg) / max(mexico_lat_max - mexico_lat_min, 0.001);
	bool in_mex_box = (mex_u >= 0.0 && mex_u <= 1.0 && mex_v >= 0.0 && mex_v <= 1.0);
	vec2 mex_uv = clamp(vec2(mex_u, mex_v), vec2(0.0), vec2(1.0));

	// Sample textures & derivatives unconditionally in uniform control flow BEFORE any discard.
	vec2 w_sdf_uv = world_uv - 0.5 / vec2(textureSize(world_borders_sdf_tex, 0));
	vec2 m_sdf_uv = clamp(mex_uv - 0.5 / vec2(textureSize(mexico_borders_sdf_tex, 0)), vec2(0.0), vec2(1.0));

	vec4 world_id_sample = has_world_layer ? texture(world_ids_tex, world_uv) : vec4(0.0);
	vec3 world_sdf = has_world_layer ? texture(world_borders_sdf_tex, w_sdf_uv).rgb : vec3(1.0);
	vec4 mex_id_sample = texture(mexico_ids_tex, mex_uv);
	vec3 mex_sdf = texture(mexico_borders_sdf_tex, m_sdf_uv).rgb;
	vec3 sat_nrm_sample = has_mexico_satellite ? (texture(mexico_terrain_normal_tex, mex_uv).rgb * 2.0 - 1.0) : vec3(0.0, 0.0, 1.0);
	vec4 sat_splat = has_mexico_satellite ? texture(mexico_terrain_splat_tex, mex_uv) : vec4(0.0, 0.0, 0.0, 0.5);

	float w_intl_fw = max(fwidth(world_sdf.r), 0.0015);
	float w_sb_fw = max(fwidth(world_sdf.b), 0.0015);
	float m_loc_fw = max(fwidth(mex_sdf.r), 0.0015);
	float m_state_fw = max(fwidth(mex_sdf.g), 0.0015);
	float m_coast_fw = max(fwidth(mex_sdf.b), 0.0015);

	// Exclusive dual-mesh partition: zero Z-fighting and zero overdraw between EarthMapMesh & MexicoReliefMesh.
	if (!is_mexico_patch && mexico_patch_active && in_mex_box) {
		discard;
	}

	float mex_box_fade = in_mex_box
		? smoothstep(0.0, 0.04, min(min(mex_u, 1.0 - mex_u), min(mex_v, 1.0 - mex_v)))
		: 0.0;
	float detail_zoom = 1.0 - smoothstep(1.35, 7.6, camera_altitude);

	// Geographic graticule derivatives (unwrapped lon -> zero antimeridian seam).
	float mer_fade = smoothstep(82.0, 68.0, abs(v_lat_deg));
	vec2 g15 = vec2(v_lon_deg / 15.0, v_lat_deg / 15.0);
	vec2 d15 = abs(fract(g15 - 0.5) - 0.5) / max(fwidth(g15), vec2(0.002));
	float g15_line = max((1.0 - clamp(d15.x, 0.0, 1.0)) * mer_fade, 1.0 - clamp(d15.y, 0.0, 1.0));

	vec2 g5 = vec2(v_lon_deg / 5.0, v_lat_deg / 5.0);
	vec2 d5 = abs(fract(g5 - 0.5) - 0.5) / max(fwidth(g5), vec2(0.002));
	float g5_line = max((1.0 - clamp(d5.x, 0.0, 1.0)) * mer_fade, 1.0 - clamp(d5.y, 0.0, 1.0));

	vec2 geo_pattern_uv = vec2(v_lon_deg, -v_lat_deg);
	float stripe_coord = (geo_pattern_uv.x + geo_pattern_uv.y) * 2.8;
	float stripe_fw = max(fwidth(stripe_coord) * 2.0, 0.02);
	float hatch_coord = (geo_pattern_uv.x - geo_pattern_uv.y) * 12.0;
	float hatch_fw = max(fwidth(hatch_coord) * 2.0, 0.04);

	bool use_mexico = in_mex_box && (mex_id_sample.a > 0.5);
	int loc_id = -1;
	if (use_mexico) {
		loc_id = int(round(mex_id_sample.r * 255.0)) + int(round(mex_id_sample.g * 255.0)) * 256;
	} else if (has_world_layer && world_id_sample.a > 0.5) {
		loc_id = int(round(world_id_sample.r * 255.0)) + int(round(world_id_sample.g * 255.0)) * 256;
	}

	// Subtle archival cartographic paper grain (flat atlas mode only).
	vec2 paper_uv = geo_pattern_uv * 0.16;
	float flat_grain_w = (1.0 - smoothstep(0.0, 0.72, globe_factor)) * (1.0 - detail_zoom * 0.85);
	float paper_delta = has_paper_grain ? (texture(paper_grain_tex, paper_uv).r - 0.502) : 0.0;

	vec3 ocean_col;
	vec3 water_nrm;
	float foam_mask;
	compute_ocean_surface(
		world_sdf, w_sb_fw, mex_sdf, m_coast_fw, mex_box_fade, sat_splat.a,
		g15_line, g5_line, detail_zoom, vec2(lon_wrapped, v_lat_deg),
		ocean_col, water_nrm, foam_mask
	);
	ocean_col *= (1.0 + paper_delta * 0.75 * flat_grain_w);

	// Fresnel atmospheric rim on the 3D Globe silhouette.
	float ndotv = clamp(dot(normalize(NORMAL), normalize(VIEW)), 0.0, 1.0);
	float fresnel = pow(1.0 - ndotv, 3.2);
	float atmo_rim = fresnel * smoothstep(0.05, 0.85, globe_factor);

	if (loc_id < 0 || loc_id >= location_count) {
		ALBEDO = mix(ocean_col, atmosphere_color * 0.55, atmo_rim * 0.30);
		EMISSION = atmosphere_color * (atmo_rim * 0.72);
		NORMAL_MAP = water_nrm * 0.5 + 0.5;
		NORMAL_MAP_DEPTH = mix(0.85, 0.20, globe_factor);
		ROUGHNESS = mix(mix(0.30, 0.15, detail_zoom), 0.60, globe_factor);
		SPECULAR = mix(mix(0.45, 0.72, detail_zoom), 0.18, globe_factor);
	} else {
		int safe_id = clamp(loc_id, 0, max(location_count - 1, 0));
		float lut_u = (float(safe_id) + 0.5) / float(max(location_count, 1));

		vec3 primary_col = texture(lut_tex, vec2(lut_u, 0.5 / 3.0)).rgb;
		vec4 secondary_sample = texture(lut_tex, vec2(lut_u, 1.5 / 3.0));
		vec4 mask_col = texture(lut_tex, vec2(lut_u, 2.5 / 3.0));

		vec3 political_col = primary_col;
		if (!use_mexico && map_mode == 0) {
			float luma = dot(political_col, vec3(0.299, 0.587, 0.114));
			political_col = mix(political_col, vec3(luma) * vec3(0.84, 0.86, 0.90), 0.34 * (1.0 - detail_zoom * 0.55));
		}

		// Diagonal occupation stripes gated strictly on Row 1 alpha (Political occupied playable only).
		if (secondary_sample.a > 0.5) {
			float stripe_tri = abs(fract(stripe_coord) * 2.0 - 1.0);
			float stripe = smoothstep(0.5 - stripe_fw, 0.5 + stripe_fw, stripe_tri);
			political_col = mix(political_col, secondary_sample.rgb, stripe * 0.72);
		}

		// Real satellite elevation + tangent-space normal map.
		float intl_fade = has_world_layer ? smoothstep(0.0, 0.15, world_sdf.r) : 1.0;
		float is_ocean_coast = has_world_layer ? smoothstep(0.08, 0.28, world_sdf.r) : 1.0;
		float frag_h = has_world_layer ? texture(world_heightmap_tex, world_uv).r : 0.0;
		vec3 macro_nrm = compute_world_hillshade_normal(world_uv);
		if (use_mexico) {
			frag_h = mix(frag_h, texture(mexico_heightmap_tex, mex_uv).r, intl_fade);
			if (has_mexico_satellite) {
				macro_nrm = normalize(mix(macro_nrm, normalize(sat_nrm_sample), intl_fade));
			}
		}

		float slope = clamp(1.0 - macro_nrm.z, 0.0, 1.0) * 3.8;
		float coast_inland = use_mexico
			? mix(1.0, clamp((mex_sdf.b - COAST_ZERO) * 2.0, 0.0, 1.0), is_ocean_coast)
			: clamp((world_sdf.b - COAST_ZERO) * 2.0, 0.0, 1.0);

		// Multi-biome PBR Texture Splatting (real Albedo + Normal + Roughness per biome!).
		vec3 biome_col = primary_col;
		vec3 land_nrm = macro_nrm;
		float land_rough = 0.86;
		float land_spec = 0.12;
		float river_w = 0.0;

		if (has_pbr_biomes) {
			vec2 pbr_uv = vec2(lon_wrapped, -v_lat_deg);
			float edge_jit = (vnoise(pbr_uv * 4.5) - 0.5) * 0.14;

			vec3 c_farm, n_farm, c_for, n_for, c_des, n_des, c_rock, n_rock, c_snow, n_snow;
			sample_biome_dual(0, pbr_uv, detail_zoom, c_farm, n_farm);
			sample_biome_dual(1, pbr_uv, detail_zoom, c_for, n_for);
			sample_biome_dual(2, pbr_uv, detail_zoom, c_des, n_des);
			sample_biome_dual(3, pbr_uv, detail_zoom, c_rock, n_rock);
			sample_biome_dual(4, pbr_uv, detail_zoom, c_snow, n_snow);

			// Real geographic biome weights (aligned across US/Guatemala borders for zero seam!).
			float foreign_arid = smoothstep(22.0, 31.0, v_lat_deg) * smoothstep(-97.5, -104.0, lon_wrapped) * 0.85
				+ smoothstep(15.0, 26.0, abs(v_lat_deg)) * (1.0 - smoothstep(32.0, 42.0, abs(v_lat_deg))) * 0.35;
			float foreign_forest = (1.0 - smoothstep(12.0, 22.0, abs(v_lat_deg))) * 0.82;
			float arid_w = use_mexico && has_mexico_satellite ? sat_splat.r : clamp(foreign_arid, 0.0, 0.92);
			float forest_w = use_mexico && has_mexico_satellite ? sat_splat.g : clamp(foreign_forest, 0.0, 0.85);
			float rock_w = clamp(smoothstep(0.16, 0.58, slope + edge_jit * 0.35) + smoothstep(0.60, 0.78, frag_h) * 0.52, 0.0, 1.0);
			// Snow strictly on Mexico's true high volcanic summits (Pico de Orizaba, Popocatepetl, Iztaccihuatl, Toluca).
			float snow_w = smoothstep(0.71, 0.84, frag_h + edge_jit * 0.14);

			// Hierarchical splat composition (richer, less chalky natural palette under ACES Filmic).
			vec3 base_c = mix(c_farm * vec3(0.86, 0.90, 0.80), c_des * vec3(0.84, 0.78, 0.70), clamp(arid_w + edge_jit, 0.0, 1.0));
			vec3 base_n = mix(n_farm, n_des, clamp(arid_w + edge_jit, 0.0, 1.0));
			float f_blend = clamp(forest_w + edge_jit * 0.8, 0.0, 1.0);
			base_c = mix(base_c, c_for * 0.94, f_blend);
			base_n = mix(base_n, n_for, f_blend);
			base_c = mix(base_c, c_rock * 0.88, rock_w * 0.88);
			base_n = mix(base_n, n_rock, rock_w * 0.88);
			base_c = mix(base_c, c_snow * 1.08, snow_w * 0.96);
			base_n = mix(base_n, n_snow, snow_w * 0.96);

			// Subtle warm sandy beach edge at coastal sea level (EU5 Shot 9).
			float beach_w = (1.0 - smoothstep(0.0, 0.032, coast_inland)) * (1.0 - smoothstep(0.02, 0.09, frag_h)) * detail_zoom;
			base_c = mix(base_c, srgb_to_lin(vec3(0.68, 0.59, 0.42)), beach_w * 0.72);

			// Real Natural Earth 1:10m Rivers & Lakes (Río Bravo, Lerma-Santiago, Chapala, Balsas, Grijalva!).
			river_w = (use_mexico && has_mexico_satellite) ? sat_splat.b : 0.0;
			float river_bank = smoothstep(0.04, 0.25, river_w) * (1.0 - smoothstep(0.32, 0.65, river_w));
			base_c = mix(base_c, base_c * vec3(0.66, 0.74, 0.60), river_bank * 0.55);
			float river_core = smoothstep(0.28, 0.62, river_w);
			base_c = mix(base_c, river_water_color, river_core * 0.92);

			biome_col = base_c;
			vec3 micro_blend_n = blend_normals_udn(macro_nrm, base_n, mix(0.22, 0.58, detail_zoom));
			land_nrm = normalize(mix(micro_blend_n, water_nrm, river_core));
			land_rough = mix(mix(0.86, 0.48, snow_w), 0.16, river_core);
			land_spec = mix(mix(0.12, 0.34, snow_w), 0.65, river_core);
		}

		// EU5 Political <-> Physical PBR zoom blend with vivid political frontier ribbons!
		vec3 col = political_col;
		float pbr_visible = 0.0;
		if (map_mode == 0) {
			float frontier_dist = use_mexico
				? min(mex_sdf.g, has_world_layer ? world_sdf.r : 1.0)
				: min(world_sdf.r, coast_inland);
			float political_ribbon = 1.0 - smoothstep(0.015, 0.22, frontier_dist);
			pbr_visible = detail_zoom * mix(0.88, 0.24, political_ribbon);
			vec3 tinted_biome = mix(biome_col, political_col * 1.08, 0.15);
			col = mix(political_col, tinted_biome, pbr_visible);
			// Keep gleaming rivers crisp even over semi-political zoom transitions.
			col = mix(col, river_water_color, smoothstep(0.35, 0.70, river_w) * mix(0.30, 0.85, detail_zoom));
		} else if (map_mode == 1) {
			pbr_visible = 1.0;
			col = biome_col;
		}

		// Refined engraved cartographic hachures for Sierra Madre impassables (Row 2 Alpha, G-B8).
		if (mask_col.a > 0.5) {
			float hatch_tri = abs(fract(hatch_coord) * 2.0 - 1.0);
			float hatch = smoothstep(0.58 - hatch_fw, 0.58 + hatch_fw, hatch_tri);
			float hatch_fade = (1.0 - smoothstep(0.25, 0.85, globe_factor)) * (map_mode == 1 ? 0.35 : (1.0 - detail_zoom * 0.45));
			col = mix(col * 0.90, hachure_ink_color, hatch * 0.24 * hatch_fade);
		}

		// Soft ambient occlusion in deep canyons + crisp directional warmth from satellite normal.
		vec3 sun_t = normalize(vec3(-0.56, 0.52, 0.64));
		float relief_lit = dot(macro_nrm, sun_t) - sun_t.z;
		float hs_w = mix(mix(0.85, 0.42, pbr_visible), 0.40, globe_factor);
		col *= clamp(1.0 + relief_lit * 1.25 * hs_w, 0.68, 1.26);

		// International land border SDF (world_sdf.r — single-crossing, tight fwidth, G-B6).
		float intl_half = min(0.075, w_intl_fw * 0.95 + 0.005);
		float intl_edge = has_world_layer
			? (1.0 - smoothstep(intl_half * 0.25, intl_half + w_intl_fw * 1.10, world_sdf.r))
			: 0.0;

		float land_mask = 1.0;
		float coast_ink = 0.0;
		float select_rim = intl_edge;
		float border_soft = (map_mode == 1) ? 0.44 : 1.0;
		vec3 s_border_col = (map_mode == 1) ? terrain_border_color : state_border_color;

		if (use_mexico) {
			float loc_half = min(0.032, m_loc_fw * 0.65 + 0.0018);
			float loc_edge = 1.0 - smoothstep(loc_half * 0.20, loc_half + m_loc_fw * 0.95, mex_sdf.r);

			float state_half = min(0.048, m_state_fw * 0.85 + 0.0025);
			float raw_state_edge = 1.0 - smoothstep(state_half * 0.25, state_half + m_state_fw * 1.05, mex_sdf.g);
			float state_frontier_mask = has_world_layer ? smoothstep(0.08, 0.25, world_sdf.r) : 1.0;
			float state_edge = raw_state_edge * state_frontier_mask;

			// Soft Imperator inner darkening in Political/Supply modes (clean pure terrain in Mode 2).
			float inner_grad = 1.0 - smoothstep(0.04, 0.24, mex_sdf.g);
			col = mix(col, col * 0.86, inner_grad * state_frontier_mask * mix(0.20, 0.10, globe_factor) * border_soft);

			col = mix(col, col * 0.60, loc_edge * mix(0.38, 0.48, detail_zoom) * (1.0 - globe_factor * 0.68) * border_soft);
			col = mix(col, s_border_col, state_edge * 0.70 * (1.0 - globe_factor * 0.48) * border_soft);
			col = mix(col, intl_border_color, intl_edge * mix(0.84, 0.56, map_mode == 1 ? 1.0 : 0.0));

			// Coastline AA strictly on true ocean edges (never draw ocean sliver on USA/GTM/BLZ border).
			float raw_land_mask = smoothstep(COAST_ZERO - m_coast_fw * 0.9, COAST_ZERO + m_coast_fw * 0.9, mex_sdf.b);
			land_mask = mix(1.0, raw_land_mask, is_ocean_coast);
			float mex_coast_ink = 1.0 - smoothstep(0.0, m_coast_fw * 1.25 + 0.005, abs(mex_sdf.b - COAST_ZERO));
			coast_ink = mex_coast_ink * is_ocean_coast;
			select_rim = max(max(loc_edge, intl_edge), coast_ink);
		} else {
			float w_inland = clamp((world_sdf.b - COAST_ZERO) * 2.0, 0.0, 1.0);
			float country_edge_dist = min(world_sdf.r, w_inland);
			float inner_grad = 1.0 - smoothstep(0.03, 0.30, country_edge_dist);
			col = mix(col, col * 0.80, inner_grad * 0.24 * border_soft);
			col = mix(col, intl_border_color, intl_edge * 0.78 * mix(1.0, 0.65, map_mode == 1 ? 1.0 : 0.0));

			float w_coast_ink = 1.0 - smoothstep(0.0, w_sb_fw * 1.25 + 0.004, abs(world_sdf.b - COAST_ZERO));
			land_mask = smoothstep(COAST_ZERO - w_sb_fw * 1.1 - 0.002, COAST_ZERO + w_sb_fw * 0.65, world_sdf.b);
			coast_ink = w_coast_ink;
			select_rim = max(intl_edge, w_coast_ink);
		}

		// Row 2 interactive highlight mask: hue-preserving interior + golden selection rim (G-B4 / A-01).
		if (mask_col.b > 0.1) {
			col = col * 1.07 + vec3(0.010);
			col = mix(col, same_state_highlight_color, select_rim * 0.25);
		}
		if (mask_col.g > 0.5) {
			col = col * 1.11 + vec3(0.016);
			col = mix(col, hover_highlight_color, select_rim * 0.45);
		}
		if (mask_col.r > 0.5) {
			col = col * 1.13 + vec3(0.020);
			col = mix(col, select_highlight_color, select_rim * 0.85);
		}

		vec3 final_col = mix(ocean_col, col * (1.0 + paper_delta * 0.95 * flat_grain_w), land_mask);
		float coast_ink_weight = mask_col.r > 0.5 ? 0.30 : mix(0.68, 0.16, detail_zoom);
		final_col = mix(final_col, coast_border_color, coast_ink * coast_ink_weight);
		final_col = mix(final_col, atmosphere_color * 0.65, atmo_rim * 0.26);

		vec3 final_nrm = normalize(mix(water_nrm, land_nrm, land_mask));
		ALBEDO = final_col;
		EMISSION = atmosphere_color * (atmo_rim * 0.62);
		NORMAL_MAP = final_nrm * 0.5 + 0.5;
		NORMAL_MAP_DEPTH = mix(mix(0.82, 1.15, pbr_visible), 0.35, globe_factor);
		ROUGHNESS = mix(mix(0.30, 0.15, detail_zoom), mix(land_rough, 0.92, globe_factor), land_mask);
		SPECULAR = mix(mix(0.45, 0.72, detail_zoom), mix(land_spec, 0.05, globe_factor), land_mask);
	}
}
