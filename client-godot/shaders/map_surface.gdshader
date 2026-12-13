shader_type spatial;
render_mode cull_back, diffuse_lambert, specular_schlick_ggx;

// Focus-Centered Tangent-Plane 3D Globe <-> Flat Map Shader with EU5 Seamless Zoom Transformation (ADR-004).
// Dual-resolution world (8192x4096) + high-detail Mexico inset (2048x1328) with 2-texture LUT indirection.
uniform sampler2D mexico_ids_tex : filter_nearest, repeat_disable;
uniform sampler2D mexico_heightmap_tex : filter_linear, repeat_disable;
uniform sampler2D mexico_borders_sdf_tex : filter_linear_mipmap_anisotropic, repeat_disable;

uniform sampler2D world_ids_tex : filter_nearest, repeat_enable;
uniform sampler2D world_heightmap_tex : filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D world_borders_sdf_tex : filter_linear_mipmap_anisotropic, repeat_enable;

uniform sampler2D lut_tex : source_color, filter_nearest, repeat_disable;
uniform sampler2D paper_grain_tex : filter_linear_mipmap, repeat_enable;

uniform bool has_world_layer = true;
uniform bool has_paper_grain = false;
uniform int location_count = 280;
uniform int map_mode = 0; // 0 = Political (EU5 zoom blend), 1 = Terrain (Physical), 2 = Supply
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

// Cartographic palette authored in sRGB and hardware-decoded to linear space.
uniform vec3 deep_ocean_color : source_color = vec3(0.039, 0.098, 0.176);
uniform vec3 coastal_shelf_color : source_color = vec3(0.086, 0.196, 0.314);
uniform vec3 shallow_shoal_color : source_color = vec3(0.165, 0.445, 0.545);
uniform vec3 shore_ink_color : source_color = vec3(0.022, 0.048, 0.088);
uniform vec3 grid_line_color : source_color = vec3(0.140, 0.235, 0.355);
uniform vec3 state_border_color : source_color = vec3(0.085, 0.095, 0.125);
uniform vec3 intl_border_color : source_color = vec3(0.055, 0.062, 0.085);
uniform vec3 coast_border_color : source_color = vec3(0.032, 0.060, 0.105);
uniform vec3 hachure_ink_color : source_color = vec3(0.095, 0.105, 0.125);
uniform vec3 same_state_highlight_color : source_color = vec3(0.950, 0.900, 0.720);
uniform vec3 hover_highlight_color : source_color = vec3(1.000, 0.970, 0.860);
uniform vec3 select_highlight_color : source_color = vec3(1.000, 0.860, 0.420);
uniform vec3 atmosphere_color : source_color = vec3(0.240, 0.580, 0.960);

const float COAST_ZERO = 128.0 / 255.0;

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
	float a = hash21(i);
	float b = hash21(i + vec2(1.0, 0.0));
	float c = hash21(i + vec2(0.0, 1.0));
	float d = hash21(i + vec2(1.0, 1.0));
	return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm3(vec2 p) {
	float v = 0.0;
	v += 0.54 * vnoise(p);
	v += 0.30 * vnoise(p * 2.13 + vec2(17.3, 9.2));
	v += 0.16 * vnoise(p * 4.51 + vec2(3.7, 29.1));
	return v;
}

void vertex() {
	float dlon = (UV.x - 0.5) * 2.0 * PI;
	float lat = (0.5 - UV.y) * PI;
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

	float lon_unwrapped = focus_lon_deg + degrees(dlon);
	float lat_deg = degrees(lat);

	// Pixel-exact fragment hillshade drives relief; vertex displacement is 0 by default (G-B9).
	float disp = 0.0;
	if (height_scale > 0.0001) {
		float lon_wrapped = mod(lon_unwrapped + 180.0, 360.0) - 180.0;
		vec2 world_uv = vec2(
			lon_unwrapped / 360.0 + 0.5,
			clamp((90.0 - lat_deg) / 180.0, 0.0005, 0.9995)
		);
		float h = has_world_layer ? texture(world_heightmap_tex, world_uv).r : 0.0;
		float mex_u = (lon_wrapped - mexico_lon_min) / max(mexico_lon_max - mexico_lon_min, 0.001);
		float mex_v = (mexico_lat_max - lat_deg) / max(mexico_lat_max - mexico_lat_min, 0.001);
		if (mex_u >= 0.0 && mex_u <= 1.0 && mex_v >= 0.0 && mex_v <= 1.0) {
			vec2 mex_uv = vec2(mex_u, mex_v);
			if (texture(mexico_ids_tex, mex_uv).a > 0.5) {
				float h_mex = texture(mexico_heightmap_tex, mex_uv).r;
				float intl_fade = has_world_layer
					? smoothstep(0.0, 0.20, texture(world_borders_sdf_tex, world_uv).r)
					: 1.0;
				h = mix(h, h_mex, intl_fade);
			}
		}
		disp = h * height_scale * (1.0 - 0.85 * globe_factor);
	}

	VERTEX = p_base + n_base * disp;
	NORMAL = n_base;

	v_lon_deg = lon_unwrapped;
	v_lat_deg = lat_deg;
}

vec3 compute_relief_grad_and_hs(
	vec2 world_uv,
	vec2 mex_uv,
	bool use_mex_detail,
	float intl_fade,
	float mex_coast_taper,
	vec2 geo_pos,
	float detail_zoom
) {
	vec2 grad = vec2(0.0);
	if (has_world_layer) {
		vec2 w_texel = 1.0 / vec2(textureSize(world_heightmap_tex, 0));
		float w_l = texture(world_heightmap_tex, vec2(world_uv.x - w_texel.x, world_uv.y)).r;
		float w_r = texture(world_heightmap_tex, vec2(world_uv.x + w_texel.x, world_uv.y)).r;
		float w_u = texture(world_heightmap_tex, vec2(world_uv.x, clamp(world_uv.y - w_texel.y, 0.0005, 0.9995))).r;
		float w_d = texture(world_heightmap_tex, vec2(world_uv.x, clamp(world_uv.y + w_texel.y, 0.0005, 0.9995))).r;
		grad = vec2(w_r - w_l, w_d - w_u) * 22.0;
	}

	if (use_mex_detail) {
		// Normalize 16-bit Mexico gradient using 2-texel step & matched slope scale for 2048x1328 (G-B7).
		vec2 m_step = 2.0 / vec2(textureSize(mexico_heightmap_tex, 0));
		float m_l = texture(mexico_heightmap_tex, clamp(mex_uv - vec2(m_step.x, 0.0), vec2(0.0), vec2(1.0))).r;
		float m_r = texture(mexico_heightmap_tex, clamp(mex_uv + vec2(m_step.x, 0.0), vec2(0.0), vec2(1.0))).r;
		float m_u = texture(mexico_heightmap_tex, clamp(mex_uv - vec2(0.0, m_step.y), vec2(0.0), vec2(1.0))).r;
		float m_d = texture(mexico_heightmap_tex, clamp(mex_uv + vec2(0.0, m_step.y), vec2(0.0), vec2(1.0))).r;
		vec2 m_grad = vec2(m_r - m_l, m_d - m_u) * (44.0 * mex_coast_taper);
		grad = mix(grad, m_grad, intl_fade);
	}

	// Crisp micro-ridge detail at deep zoom so mountains sculpt organically with zero upscaling blur.
	float slope_mag = clamp(length(grad), 0.0, 2.5);
	if (detail_zoom > 0.05) {
		float n_x = vnoise(geo_pos * 18.0 + vec2(0.15, 0.0)) - vnoise(geo_pos * 18.0 - vec2(0.15, 0.0));
		float n_y = vnoise(geo_pos * 18.0 + vec2(0.0, 0.15)) - vnoise(geo_pos * 18.0 - vec2(0.0, 0.15));
		grad += vec2(n_x, n_y) * (0.45 + slope_mag * 0.95) * detail_zoom;
	}

	vec3 relief_n = normalize(vec3(-grad.x, 1.0, -grad.y));
	vec3 sun_dir = normalize(vec3(-0.62, 0.58, -0.52));
	float ndotl = dot(relief_n, sun_dir);
	float hs = clamp((ndotl - sun_dir.y) * mix(1.60, 2.05, detail_zoom), -0.48, 0.52);
	return vec3(hs, slope_mag, relief_n.y);
}

vec3 compute_physical_biome(
	float lon_wrapped,
	float lat_deg,
	float frag_h,
	float slope_mag,
	float coast_inland,
	bool use_mexico,
	float detail_zoom
) {
	vec2 gp = vec2(lon_wrapped, lat_deg);
	float n_macro = fbm3(gp * 1.35);
	float n_forest = fbm3(gp * 4.80 + vec2(11.2, 5.7));
	float n_micro = vnoise(gp * 16.5);

	// Climate zones tailored to Mexico & the Americas (desert North, temperate Bajio, tropical South).
	float aridity = 0.0;
	float tropical = 0.0;
	if (use_mexico) {
		aridity = smoothstep(20.8, 28.5, lat_deg) * smoothstep(-97.5, -106.0, lon_wrapped);
		tropical = smoothstep(23.5, 16.5, lat_deg) * smoothstep(-103.5, -92.0, lon_wrapped);
	} else {
		float abs_lat = abs(lat_deg);
		tropical = 1.0 - smoothstep(10.0, 24.0, abs_lat);
		aridity = smoothstep(14.0, 25.0, abs_lat) * (1.0 - smoothstep(32.0, 42.0, abs_lat)) * smoothstep(0.30, 0.72, n_macro);
	}

	vec3 valley_green = srgb_to_lin(vec3(0.41, 0.47, 0.24));
	vec3 arid_ochre = srgb_to_lin(vec3(0.57, 0.47, 0.31));
	vec3 tropical_emerald = srgb_to_lin(vec3(0.18, 0.36, 0.16));
	vec3 pine_forest = srgb_to_lin(vec3(0.15, 0.26, 0.13));
	vec3 highland_rock = srgb_to_lin(vec3(0.39, 0.37, 0.34));
	vec3 alpine_snow = srgb_to_lin(vec3(0.92, 0.94, 0.97));
	vec3 coast_sand = srgb_to_lin(vec3(0.67, 0.58, 0.40));

	vec3 base = mix(valley_green, arid_ochre, clamp(aridity + (n_macro - 0.5) * 0.28, 0.0, 0.92));
	base = mix(base, tropical_emerald, clamp(tropical * 0.85, 0.0, 0.85));

	// Organic woodland groves on foothills & Sierra Madre slopes (EU5 Shot 8 forest clusters).
	float forest_mask = smoothstep(0.42, 0.66, n_forest + 0.16 * tropical - 0.36 * aridity + smoothstep(0.18, 0.56, frag_h) * 0.24);
	forest_mask *= (1.0 - smoothstep(0.72, 0.86, frag_h));
	base = mix(base, pine_forest, forest_mask * 0.76);

	// Steep sierra rock faces & volcanic slopes (crisp granite/basalt crags).
	float rock_mask = clamp(smoothstep(0.66, 0.84, frag_h + (n_forest - 0.5) * 0.08) + smoothstep(0.55, 1.45, slope_mag) * 0.62, 0.0, 1.0);
	base = mix(base, highland_rock, rock_mask * 0.78);

	// Glistening alpine snow strictly on Mexico's highest volcanic summits & Sierra peaks (Popocatepetl / Orizaba).
	float snow_line = use_mexico ? 0.83 : 0.78;
	float snow_h = frag_h + (n_forest - 0.5) * 0.07 - clamp(slope_mag * 0.05, 0.0, 0.10);
	float snow_mask = smoothstep(snow_line, snow_line + 0.11, snow_h);
	base = mix(base, alpine_snow, snow_mask * 0.90);

	// Warm coastal beach sand rim visible at deep zoom (EU5 Shot 9).
	float beach_mask = (1.0 - smoothstep(0.0, 0.045, coast_inland)) * (1.0 - smoothstep(0.06, 0.16, frag_h)) * detail_zoom;
	base = mix(base, coast_sand, beach_mask * 0.68);

	// Subtle field/canopy micro-variation so zoom close-ups look crisp and tactile.
	base *= mix(0.90, 1.10, n_micro);
	return base;
}

vec3 compute_ocean_color(
	vec3 world_sdf,
	float w_sb_fw,
	vec3 mex_sdf,
	float m_coast_fw,
	float mex_box_fade,
	float g15_line,
	float g5_line,
	float detail_zoom,
	vec2 geo_pos
) {
	float w_shelf = has_world_layer ? pow(1.0 - smoothstep(0.0, 0.85, world_sdf.g), 1.35) : 0.0;
	float m_shelf = smoothstep(0.24, COAST_ZERO, mex_sdf.b);
	float shelf = mix(w_shelf, max(w_shelf, m_shelf), mex_box_fade * (1.0 - globe_factor * 0.65));

	// EU5 zoom transformation: deep atlas navy blooms into luminous turquoise shoals close-up.
	vec3 near_coast_water = mix(coastal_shelf_color, shallow_shoal_color, detail_zoom * 0.78);
	vec3 ocean_col = mix(deep_ocean_color, near_coast_water, shelf * mix(0.78, 0.94, detail_zoom));

	// Soft painterly water swell shimmer in deep zoom (EU5 Shot 9 coastal bays).
	if (detail_zoom > 0.08) {
		float w1 = vnoise(geo_pos * 5.5 + vec2(TIME * 0.09, -TIME * 0.06));
		float w2 = vnoise(geo_pos * 11.0 + vec2(-TIME * 0.07, TIME * 0.10));
		float wave = smoothstep(0.56, 0.86, 0.55 * w1 + 0.45 * w2);
		ocean_col += shallow_shoal_color * (wave * 0.12 * detail_zoom * mix(0.35, 1.0, shelf));
	}

	// Subtle geographic graticule (fades gently at deep physical zoom so bays stay clean).
	float grid_alpha = (g15_line * mix(0.22, 0.16, globe_factor) + g5_line * 0.10 * (1.0 - globe_factor)) * (1.0 - detail_zoom * 0.65);
	ocean_col = mix(ocean_col, grid_line_color, clamp(grid_alpha, 0.0, 0.30));

	// Crisp dark shoreline ink along coastlines — un-halved outside Mexico coast (G-B6).
	float w_shore = has_world_layer
		? (1.0 - smoothstep(0.0, w_sb_fw * 1.25 + 0.004, abs(world_sdf.b - COAST_ZERO)))
		: 0.0;
	float m_shore = 1.0 - smoothstep(0.0, m_coast_fw * 1.25 + 0.005, abs(mex_sdf.b - COAST_ZERO));
	float shore_ink = mix(w_shore, max(w_shore, m_shore), mex_box_fade * (1.0 - globe_factor * 0.5));
	ocean_col = mix(ocean_col, shore_ink_color, shore_ink * mix(0.72, 0.42, detail_zoom));
	return ocean_col;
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
	float mex_box_fade = in_mex_box
		? smoothstep(0.0, 0.05, min(min(mex_u, 1.0 - mex_u), min(mex_v, 1.0 - mex_v)))
		: 0.0;

	// EU5 4-stage zoom factor: 0.0 at Globe/Regional (alt >= 7.2) -> 1.0 at Deep Close-Up (alt <= 1.35).
	float detail_zoom = 1.0 - smoothstep(1.35, 7.2, camera_altitude);

	// Dual-corner half-texel UV shift aligns single-crossing SDFs to exact pixel boundaries (G-B6).
	vec2 w_sdf_uv = world_uv - 0.5 / vec2(textureSize(world_borders_sdf_tex, 0));
	vec2 m_sdf_uv = clamp(mex_uv - 0.5 / vec2(textureSize(mexico_borders_sdf_tex, 0)), vec2(0.0), vec2(1.0));

	// Sample textures and compute screen-space derivatives unconditionally (uniform control flow).
	vec4 world_id_sample = has_world_layer ? texture(world_ids_tex, world_uv) : vec4(0.0);
	vec3 world_sdf = has_world_layer ? texture(world_borders_sdf_tex, w_sdf_uv).rgb : vec3(1.0);
	vec4 mex_id_sample = texture(mexico_ids_tex, mex_uv);
	vec3 mex_sdf = texture(mexico_borders_sdf_tex, m_sdf_uv).rgb;

	float w_intl_fw = max(fwidth(world_sdf.r), 0.0015);
	float w_sb_fw = max(fwidth(world_sdf.b), 0.0015);
	float m_loc_fw = max(fwidth(mex_sdf.r), 0.0015);
	float m_state_fw = max(fwidth(mex_sdf.g), 0.0015);
	float m_coast_fw = max(fwidth(mex_sdf.b), 0.0015);

	// Geographic graticule derivatives (unwrapped lon -> zero antimeridian seam).
	float mer_fade = smoothstep(82.0, 68.0, abs(v_lat_deg));
	vec2 g15 = vec2(v_lon_deg / 15.0, v_lat_deg / 15.0);
	vec2 d15 = abs(fract(g15 - 0.5) - 0.5) / max(fwidth(g15), vec2(0.002));
	float g15_line = max((1.0 - clamp(d15.x, 0.0, 1.0)) * mer_fade, 1.0 - clamp(d15.y, 0.0, 1.0));

	vec2 g5 = vec2(v_lon_deg / 5.0, v_lat_deg / 5.0);
	vec2 d5 = abs(fract(g5 - 0.5) - 0.5) / max(fwidth(g5), vec2(0.002));
	float g5_line = max((1.0 - clamp(d5.x, 0.0, 1.0)) * mer_fade, 1.0 - clamp(d5.y, 0.0, 1.0));

	// Precompute occupation/hachure stripe derivatives unconditionally.
	vec2 geo_pattern_uv = vec2(v_lon_deg, -v_lat_deg);
	float stripe_coord = (geo_pattern_uv.x + geo_pattern_uv.y) * 2.8;
	float stripe_fw = max(fwidth(stripe_coord) * 2.0, 0.02);
	float hatch_coord = (geo_pattern_uv.x - geo_pattern_uv.y) * 12.0;
	float hatch_fw = max(fwidth(hatch_coord) * 2.0, 0.04);

	// Resolve dual-resolution ID: Mexico high-res inset takes priority over global world layer.
	bool use_mexico = in_mex_box && (mex_id_sample.a > 0.5);
	int loc_id = -1;
	if (use_mexico) {
		loc_id = int(round(mex_id_sample.r * 255.0)) + int(round(mex_id_sample.g * 255.0)) * 256;
	} else if (has_world_layer && world_id_sample.a > 0.5) {
		loc_id = int(round(world_id_sample.r * 255.0)) + int(round(world_id_sample.g * 255.0)) * 256;
	}

	// Subtle archival cartographic paper grain (flat atlas mode, fading out in deep physical zoom).
	vec2 paper_uv = vec2(v_lon_deg, -v_lat_deg) * 0.16;
	float flat_grain_w = (1.0 - smoothstep(0.0, 0.72, globe_factor)) * (1.0 - detail_zoom * 0.65);
	float paper_delta = has_paper_grain ? (texture(paper_grain_tex, paper_uv).r - 0.502) : 0.0;

	vec3 ocean_col = compute_ocean_color(
		world_sdf, w_sb_fw, mex_sdf, m_coast_fw, mex_box_fade, g15_line, g5_line, detail_zoom, vec2(lon_wrapped, v_lat_deg)
	);
	ocean_col *= (1.0 + paper_delta * 0.85 * flat_grain_w);

	// Fresnel atmospheric scattering rim on the 3D Globe silhouette.
	float ndotv = clamp(dot(normalize(NORMAL), normalize(VIEW)), 0.0, 1.0);
	float fresnel = pow(1.0 - ndotv, 3.2);
	float atmo_rim = fresnel * smoothstep(0.05, 0.85, globe_factor);

	if (loc_id < 0 || loc_id >= location_count) {
		ALBEDO = mix(ocean_col, atmosphere_color * 0.55, atmo_rim * 0.30);
		EMISSION = atmosphere_color * (atmo_rim * 0.72);
		ROUGHNESS = mix(mix(0.40, 0.26, detail_zoom), 0.62, globe_factor);
		SPECULAR = mix(mix(0.34, 0.52, detail_zoom), 0.16, globe_factor);
	} else {
		int safe_id = clamp(loc_id, 0, max(location_count - 1, 0));
		float lut_u = (float(safe_id) + 0.5) / float(max(location_count, 1));

		vec3 primary_col = texture(lut_tex, vec2(lut_u, 0.5 / 3.0)).rgb;
		vec4 secondary_sample = texture(lut_tex, vec2(lut_u, 1.5 / 3.0));
		vec4 mask_col = texture(lut_tex, vec2(lut_u, 2.5 / 3.0));

		vec3 political_col = primary_col;

		// Soften foreign countries slightly in Political mode so Mexico commands MVP focus (EU5 Shot 5).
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

		// Compute pixel-exact elevation, slope, and physical biome landscape.
		float intl_fade = has_world_layer ? smoothstep(0.0, 0.18, world_sdf.r) : 1.0;
		float is_ocean_coast = has_world_layer ? smoothstep(0.08, 0.28, world_sdf.r) : 1.0;
		float mex_coast_taper = mix(
			1.0,
			smoothstep(0.0, 0.055, max(mex_sdf.b - COAST_ZERO, 0.0)),
			is_ocean_coast
		);
		float frag_h = has_world_layer ? texture(world_heightmap_tex, world_uv).r : 0.0;
		if (use_mexico) {
			frag_h = mix(frag_h, texture(mexico_heightmap_tex, mex_uv).r, intl_fade);
		}

		vec3 relief_info = compute_relief_grad_and_hs(
			world_uv, mex_uv, use_mexico, intl_fade, mex_coast_taper, vec2(lon_wrapped, v_lat_deg), detail_zoom
		);
		float hs = relief_info.x;
		float slope_mag = relief_info.y;

		float coast_inland = use_mexico
			? mix(1.0, clamp((mex_sdf.b - COAST_ZERO) * 2.0, 0.0, 1.0), is_ocean_coast)
			: clamp((world_sdf.b - COAST_ZERO) * 2.0, 0.0, 1.0);

		vec3 biome_col = compute_physical_biome(
			lon_wrapped, v_lat_deg, frag_h, slope_mag, coast_inland, use_mexico, detail_zoom
		);

		// EU5 Political <-> Physical zoom blend with vivid political frontier ribbons!
		vec3 col = political_col;
		if (map_mode == 0) {
			float frontier_dist = use_mexico
				? min(mex_sdf.g, has_world_layer ? world_sdf.r : 1.0)
				: min(world_sdf.r, coast_inland);
			float political_ribbon = 1.0 - smoothstep(0.015, 0.20, frontier_dist);
			float phys_blend = detail_zoom * mix(0.84, 0.24, political_ribbon);
			vec3 tinted_biome = mix(biome_col, political_col * 1.10, 0.18);
			col = mix(political_col, tinted_biome, phys_blend);
		} else if (map_mode == 1) {
			col = mix(political_col, biome_col, mix(0.72, 0.94, detail_zoom));
		}

		// Refined engraved cartographic hachures for Sierra Madre impassables (Row 2 Alpha, G-B8).
		if (mask_col.a > 0.5) {
			float hatch_tri = abs(fract(hatch_coord) * 2.0 - 1.0);
			float hatch = smoothstep(0.58 - hatch_fw, 0.58 + hatch_fw, hatch_tri);
			float hatch_fade = (1.0 - smoothstep(0.25, 0.85, globe_factor)) * (1.0 - detail_zoom * 0.45);
			col = mix(col * 0.90, hachure_ink_color, hatch * 0.26 * hatch_fade);
		}

		// Crisp Imperator/EU5 directional hillshade & subtle elevation luminance.
		float hs_strength = mix(mix(1.05, 1.38, detail_zoom), 0.52, globe_factor);
		vec3 warm_lit = col * vec3(1.25, 1.20, 1.08);
		vec3 cool_shadow = col * vec3(0.68, 0.74, 0.86);
		col = hs >= 0.0
			? mix(col, warm_lit, clamp(hs * 2.25 * hs_strength, 0.0, 0.62))
			: mix(col, cool_shadow, clamp(-hs * 2.25 * hs_strength, 0.0, 0.58));

		float elev_tint = mix(0.93, 1.08, clamp(frag_h, 0.0, 1.0));
		col *= mix(elev_tint, 1.0, max(globe_factor * 0.55, detail_zoom * 0.50));

		// International land border SDF (world_sdf.r — single-crossing, tight fwidth, G-B6).
		float intl_half = min(0.075, w_intl_fw * 0.95 + 0.005);
		float intl_edge = has_world_layer
			? (1.0 - smoothstep(intl_half * 0.25, intl_half + w_intl_fw * 1.10, world_sdf.r))
			: 0.0;

		float land_mask = 1.0;
		float coast_ink = 0.0;
		float select_rim = intl_edge;

		if (use_mexico) {
			float loc_half = min(0.032, m_loc_fw * 0.65 + 0.0018);
			float loc_edge = 1.0 - smoothstep(loc_half * 0.20, loc_half + m_loc_fw * 0.95, mex_sdf.r);

			float state_half = min(0.048, m_state_fw * 0.85 + 0.0025);
			float raw_state_edge = 1.0 - smoothstep(state_half * 0.25, state_half + m_state_fw * 1.05, mex_sdf.g);
			// Suppress duplicate state border along Mexico's international frontier (G-B6).
			float state_frontier_mask = has_world_layer ? smoothstep(0.08, 0.25, world_sdf.r) : 1.0;
			float state_edge = raw_state_edge * state_frontier_mask;

			// Soft inner darkening along states & national edges.
			float inner_grad = 1.0 - smoothstep(0.04, 0.24, mex_sdf.g);
			col = mix(col, col * 0.86, inner_grad * state_frontier_mask * mix(0.22, 0.12, globe_factor));

			// Subtle location borders + crisp state & national ink (sharper when zoomed in).
			col = mix(col, col * 0.56, loc_edge * mix(0.42, 0.58, detail_zoom) * (1.0 - globe_factor * 0.68));
			col = mix(col, state_border_color, state_edge * mix(0.72, 0.84, detail_zoom) * (1.0 - globe_factor * 0.48));
			col = mix(col, intl_border_color, intl_edge * 0.86);

			// Coastline AA strictly on true ocean edges (never draw ocean sliver on USA/GTM/BLZ border).
			float raw_land_mask = smoothstep(COAST_ZERO - m_coast_fw * 0.9, COAST_ZERO + m_coast_fw * 0.9, mex_sdf.b);
			land_mask = mix(1.0, raw_land_mask, is_ocean_coast);
			float mex_coast_ink = 1.0 - smoothstep(0.0, m_coast_fw * 1.25 + 0.005, abs(mex_sdf.b - COAST_ZERO));
			coast_ink = mex_coast_ink * is_ocean_coast;
			select_rim = max(max(loc_edge, intl_edge), coast_ink);
		} else {
			// Foreign countries: Imperator inner darkening + crisp international & AA coastal ink (G-B6).
			float w_inland = clamp((world_sdf.b - COAST_ZERO) * 2.0, 0.0, 1.0);
			float country_edge_dist = min(world_sdf.r, w_inland);
			float inner_grad = 1.0 - smoothstep(0.03, 0.30, country_edge_dist);
			col = mix(col, col * 0.80, inner_grad * 0.26);

			col = mix(col, intl_border_color, intl_edge * 0.80);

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

		vec3 final_col = mix(ocean_col, col * (1.0 + paper_delta * 1.15 * flat_grain_w), land_mask);
		float coast_ink_weight = mask_col.r > 0.5 ? 0.30 : mix(0.76, 0.34, detail_zoom);
		final_col = mix(final_col, coast_border_color, coast_ink * coast_ink_weight);
		final_col = mix(final_col, atmosphere_color * 0.65, atmo_rim * 0.26);

		ALBEDO = final_col;
		EMISSION = atmosphere_color * (atmo_rim * 0.62);
		ROUGHNESS = mix(mix(0.40, 0.62, globe_factor), mix(0.84, 0.92, globe_factor), land_mask);
		SPECULAR = mix(mix(0.34, 0.16, globe_factor), mix(0.10, 0.04, globe_factor), land_mask);
	}
}
