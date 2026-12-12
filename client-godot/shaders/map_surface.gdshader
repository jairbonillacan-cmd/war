shader_type spatial;
render_mode cull_back, diffuse_lambert, specular_schlick_ggx;

// Stage A Focus-Centered Tangent-Plane 3D Globe <-> Flat Map Shader (ADR-004)
// Dual-resolution world (4096x2048) + high-detail Mexico inset (1024x664) with 2-texture LUT indirection.
uniform sampler2D mexico_ids_tex : filter_nearest, repeat_disable;
uniform sampler2D mexico_heightmap_tex : filter_linear, repeat_disable;
uniform sampler2D mexico_borders_sdf_tex : filter_linear, repeat_disable;

uniform sampler2D world_ids_tex : filter_nearest, repeat_enable;
uniform sampler2D world_heightmap_tex : filter_linear, repeat_enable;
uniform sampler2D world_borders_sdf_tex : filter_linear, repeat_enable;

uniform sampler2D lut_tex : source_color, filter_nearest, repeat_disable;

uniform bool has_world_layer = true;
uniform int location_count = 280;
uniform float globe_radius = 20.0;
uniform float height_scale = 0.14;
uniform float focus_lon_deg = -102.0;
uniform float focus_lat_deg = 23.5;
uniform float globe_factor : hint_range(0.0, 1.0) = 0.0;

uniform float mexico_lon_min = -118.5;
uniform float mexico_lon_max = -86.5;
uniform float mexico_lat_min = 14.0;
uniform float mexico_lat_max = 33.0;

// Imperator: Rome cartographic palette authored in sRGB and hardware-decoded to linear space.
uniform vec3 deep_ocean_color : source_color = vec3(0.039, 0.098, 0.176);
uniform vec3 coastal_shelf_color : source_color = vec3(0.086, 0.196, 0.314);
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

varying float v_lon_deg;
varying float v_lat_deg;
varying float v_elevation;
varying vec3 v_sphere_normal;
varying float v_globe_facing;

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
	vec3 n_base = normalize(mix(n_flat, n_sphere, globe_factor));

	float lon_unwrapped = focus_lon_deg + degrees(dlon);
	float lat_deg = degrees(lat);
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

	float disp = h * height_scale * (1.0 - 0.85 * globe_factor);
	VERTEX = p_base + n_base * disp;
	NORMAL = n_base;

	v_lon_deg = lon_unwrapped;
	v_lat_deg = lat_deg;
	v_elevation = h;
	v_sphere_normal = n_sphere;
	v_globe_facing = n_sphere.y;
}

float compute_hillshade(vec2 world_uv, vec2 mex_uv, bool use_mex_detail, float intl_fade) {
	vec2 grad = vec2(0.0);
	if (has_world_layer) {
		vec2 w_texel = 1.0 / vec2(textureSize(world_heightmap_tex, 0));
		float w_l = texture(world_heightmap_tex, vec2(world_uv.x - w_texel.x, world_uv.y)).r;
		float w_r = texture(world_heightmap_tex, vec2(world_uv.x + w_texel.x, world_uv.y)).r;
		float w_u = texture(world_heightmap_tex, vec2(world_uv.x, clamp(world_uv.y - w_texel.y, 0.0005, 0.9995))).r;
		float w_d = texture(world_heightmap_tex, vec2(world_uv.x, clamp(world_uv.y + w_texel.y, 0.0005, 0.9995))).r;
		grad = vec2(w_r - w_l, w_d - w_u) * 6.5;
	}

	if (use_mex_detail) {
		vec2 m_texel = 1.0 / vec2(textureSize(mexico_heightmap_tex, 0));
		float m_l = texture(mexico_heightmap_tex, clamp(mex_uv - vec2(m_texel.x, 0.0), vec2(0.0), vec2(1.0))).r;
		float m_r = texture(mexico_heightmap_tex, clamp(mex_uv + vec2(m_texel.x, 0.0), vec2(0.0), vec2(1.0))).r;
		float m_u = texture(mexico_heightmap_tex, clamp(mex_uv - vec2(0.0, m_texel.y), vec2(0.0), vec2(1.0))).r;
		float m_d = texture(mexico_heightmap_tex, clamp(mex_uv + vec2(0.0, m_texel.y), vec2(0.0), vec2(1.0))).r;
		vec2 m_grad = vec2(m_r - m_l, m_d - m_u) * 8.2;
		grad = mix(grad, m_grad, intl_fade);
	}

	vec3 relief_n = normalize(vec3(-grad.x, 1.0, -grad.y));
	vec3 sun_dir = normalize(vec3(-0.60, 0.62, -0.50));
	float ndotl = dot(relief_n, sun_dir);
	return clamp((ndotl - sun_dir.y) * 1.45, -0.35, 0.35);
}

vec3 compute_ocean_color(
	vec3 world_sdf,
	float w_coast_fw,
	vec3 mex_sdf,
	float m_coast_fw,
	float mex_box_fade,
	float g15_line,
	float g5_line
) {
	float w_shelf = has_world_layer ? pow(1.0 - smoothstep(0.0, 0.85, world_sdf.g), 1.35) : 0.0;
	float m_shelf = smoothstep(0.24, 0.50, mex_sdf.b);
	float shelf = mix(w_shelf, max(w_shelf, m_shelf), mex_box_fade * (1.0 - globe_factor * 0.65));

	vec3 ocean_col = mix(deep_ocean_color, coastal_shelf_color, shelf * 0.78);

	// Subtle geographic graticule (15 deg global + 5 deg local when zoomed in flat).
	float grid_alpha = g15_line * mix(0.22, 0.16, globe_factor) + g5_line * 0.10 * (1.0 - globe_factor);
	ocean_col = mix(ocean_col, grid_line_color, clamp(grid_alpha, 0.0, 0.30));

	// Crisp dark shoreline ink along coastlines.
	float w_shore = has_world_layer ? (1.0 - smoothstep(0.0, w_coast_fw * 1.35 + 0.028, world_sdf.g)) : 0.0;
	float m_shore = 1.0 - smoothstep(0.0, m_coast_fw * 1.4 + 0.010, abs(mex_sdf.b - 0.50));
	float shore_ink = mix(w_shore, max(w_shore * 0.5, m_shore), mex_box_fade * (1.0 - globe_factor * 0.5));
	ocean_col = mix(ocean_col, shore_ink_color, shore_ink * 0.72);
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

	// Sample textures and compute screen-space derivatives unconditionally (uniform control flow).
	vec4 world_id_sample = has_world_layer ? texture(world_ids_tex, world_uv) : vec4(0.0);
	vec3 world_sdf = has_world_layer ? texture(world_borders_sdf_tex, world_uv).rgb : vec3(1.0);
	vec4 mex_id_sample = texture(mexico_ids_tex, mex_uv);
	vec3 mex_sdf = texture(mexico_borders_sdf_tex, mex_uv).rgb;

	float w_intl_fw = max(fwidth(world_sdf.r), 0.002);
	float w_coast_fw = max(fwidth(world_sdf.g), 0.002);
	float m_loc_fw = max(fwidth(mex_sdf.r), 0.002);
	float m_state_fw = max(fwidth(mex_sdf.g), 0.002);
	float m_coast_fw = max(fwidth(mex_sdf.b), 0.002);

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
	float hatch_coord = (geo_pattern_uv.x - geo_pattern_uv.y) * 6.5;
	float hatch_fw = max(fwidth(hatch_coord) * 2.0, 0.03);

	// Resolve dual-resolution ID: Mexico high-res inset takes priority over global world layer.
	bool use_mexico = in_mex_box && (mex_id_sample.a > 0.5);
	int loc_id = -1;
	if (use_mexico) {
		loc_id = int(round(mex_id_sample.r * 255.0)) + int(round(mex_id_sample.g * 255.0)) * 256;
	} else if (has_world_layer && world_id_sample.a > 0.5) {
		loc_id = int(round(world_id_sample.r * 255.0)) + int(round(world_id_sample.g * 255.0)) * 256;
	}

	vec3 ocean_col = compute_ocean_color(
		world_sdf, w_coast_fw, mex_sdf, m_coast_fw, mex_box_fade, g15_line, g5_line
	);

	// Fresnel atmospheric scattering rim on the 3D Globe silhouette.
	float ndotv = clamp(dot(normalize(NORMAL), normalize(VIEW)), 0.0, 1.0);
	float fresnel = pow(1.0 - ndotv, 3.2);
	float atmo_rim = fresnel * smoothstep(0.05, 0.85, globe_factor);

	if (loc_id < 0 || loc_id >= location_count) {
		ALBEDO = mix(ocean_col, atmosphere_color * 0.55, atmo_rim * 0.30);
		EMISSION = atmosphere_color * (atmo_rim * 0.72);
		ROUGHNESS = mix(0.42, 0.62, globe_factor);
		SPECULAR = mix(0.32, 0.16, globe_factor);
	} else {
		int safe_id = clamp(loc_id, 0, max(location_count - 1, 0));
		float lut_u = (float(safe_id) + 0.5) / float(max(location_count, 1));

		vec3 primary_col = texture(lut_tex, vec2(lut_u, 0.5 / 3.0)).rgb;
		vec4 secondary_sample = texture(lut_tex, vec2(lut_u, 1.5 / 3.0));
		vec4 mask_col = texture(lut_tex, vec2(lut_u, 2.5 / 3.0));

		vec3 col = primary_col;

		// Diagonal occupation stripes gated strictly on Row 1 alpha (Political occupied playable only).
		if (secondary_sample.a > 0.5) {
			float stripe_tri = abs(fract(stripe_coord) * 2.0 - 1.0);
			float stripe = smoothstep(0.5 - stripe_fw, 0.5 + stripe_fw, stripe_tri);
			col = mix(primary_col, secondary_sample.rgb, stripe * 0.72);
		}

		// EU5-style impassable Sierra Madre ridge diagonal ink hachures (Row 2 Alpha).
		if (mask_col.a > 0.5) {
			float hatch_tri = abs(fract(hatch_coord) * 2.0 - 1.0);
			float hatch = smoothstep(0.54 - hatch_fw, 0.54 + hatch_fw, hatch_tri);
			col = mix(col * 0.78, hachure_ink_color, hatch * 0.56);
		}

		// Crisp Imperator: Rome fragment-level directional hillshade (zero cartoon vertex spikes).
		float intl_fade = has_world_layer ? smoothstep(0.0, 0.18, world_sdf.r) : 1.0;
		float hs = compute_hillshade(world_uv, mex_uv, use_mexico, intl_fade);
		float hs_strength = mix(1.0, 0.48, globe_factor);
		vec3 warm_lit = col * vec3(1.18, 1.15, 1.07);
		vec3 cool_shadow = col * vec3(0.76, 0.80, 0.88);
		col = hs >= 0.0
			? mix(col, warm_lit, clamp(hs * 2.15 * hs_strength, 0.0, 0.52))
			: mix(col, cool_shadow, clamp(-hs * 2.15 * hs_strength, 0.0, 0.48));

		float elev_tint = mix(0.95, 1.07, clamp(v_elevation, 0.0, 1.0));
		col *= mix(elev_tint, 1.0, globe_factor * 0.55);

		// International land border SDF (world_sdf.r).
		float intl_half = min(0.11, w_intl_fw * 1.10 + 0.032);
		float intl_edge = has_world_layer
			? (1.0 - smoothstep(intl_half * 0.35, intl_half + w_intl_fw * 1.15, world_sdf.r))
			: 0.0;

		float land_mask = 1.0;
		float coast_ink = 0.0;
		float select_rim = intl_edge;

		if (use_mexico) {
			float loc_half = min(0.045, m_loc_fw * 0.85 + 0.010);
			float loc_edge = 1.0 - smoothstep(loc_half * 0.35, loc_half + m_loc_fw * 1.05, mex_sdf.r);

			float state_half = min(0.068, m_state_fw * 1.10 + 0.016);
			float state_edge = 1.0 - smoothstep(state_half * 0.35, state_half + m_state_fw * 1.15, mex_sdf.g);

			// Soft Imperator inner darkening along states & national edges.
			float inner_grad = 1.0 - smoothstep(0.05, 0.28, mex_sdf.g);
			col = mix(col, col * 0.84, inner_grad * mix(0.24, 0.14, globe_factor));

			// Subtle location borders (fade out gently on high 3D globe so Mexico stays clean).
			col = mix(col, col * 0.58, loc_edge * 0.42 * (1.0 - globe_factor * 0.68));
			col = mix(col, state_border_color, state_edge * 0.72 * (1.0 - globe_factor * 0.48));
			col = mix(col, intl_border_color, intl_edge * 0.84);

			select_rim = max(loc_edge, intl_edge);

			// Coastline AA strictly on true ocean edges (never draw ocean sliver on USA/GTM/BLZ land border).
			float is_ocean_coast = has_world_layer ? smoothstep(0.08, 0.28, world_sdf.r) : 1.0;
			float raw_land_mask = smoothstep(0.50 - m_coast_fw * 0.9, 0.50 + m_coast_fw * 0.9, mex_sdf.b);
			land_mask = mix(1.0, raw_land_mask, is_ocean_coast);
			float mex_coast_ink = 1.0 - smoothstep(0.0, m_coast_fw * 1.4 + 0.010, abs(mex_sdf.b - 0.50));
			coast_ink = mex_coast_ink * is_ocean_coast;
		} else {
			// Foreign countries: Imperator inner darkening + crisp international & coastal ink.
			float country_edge_dist = min(world_sdf.r, world_sdf.b);
			float inner_grad = 1.0 - smoothstep(0.04, 0.34, country_edge_dist);
			col = mix(col, col * 0.80, inner_grad * 0.26);

			col = mix(col, intl_border_color, intl_edge * 0.80);

			float w_coast_ink = 1.0 - smoothstep(0.0, w_coast_fw * 1.35 + 0.032, world_sdf.g);
			coast_ink = w_coast_ink;
			select_rim = max(intl_edge, w_coast_ink);
		}

		// Row 2 interactive highlight mask: B = same state, G = hover, R = selected.
		if (mask_col.b > 0.1) {
			col = mix(col, same_state_highlight_color, 0.14);
		}
		if (mask_col.g > 0.5) {
			col = mix(col, hover_highlight_color, 0.22);
		}
		if (mask_col.r > 0.5) {
			col = mix(col, select_highlight_color, 0.24 + select_rim * 0.58);
		}

		vec3 final_col = mix(ocean_col, col, land_mask);
		final_col = mix(final_col, coast_border_color, coast_ink * 0.78);
		final_col = mix(final_col, atmosphere_color * 0.65, atmo_rim * 0.26);

		ALBEDO = final_col;
		EMISSION = atmosphere_color * (atmo_rim * 0.62);
		ROUGHNESS = mix(mix(0.42, 0.62, globe_factor), mix(0.84, 0.92, globe_factor), land_mask);
		SPECULAR = mix(mix(0.32, 0.16, globe_factor), mix(0.10, 0.04, globe_factor), land_mask);
	}
}
