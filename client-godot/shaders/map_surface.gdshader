shader_type spatial;
render_mode cull_back, diffuse_lambert, specular_schlick_ggx;

// Stage B Hardened Focus-Centered Tangent-Plane 3D Globe <-> Flat Map Shader (ADR-004)
// Dual-resolution world (4096x2048) + high-detail Mexico inset (1024x664) with 2-texture LUT indirection.
uniform sampler2D mexico_ids_tex : filter_nearest, repeat_disable;
uniform sampler2D mexico_heightmap_tex : filter_linear, repeat_disable;
uniform sampler2D mexico_borders_sdf_tex : filter_linear, repeat_disable;

uniform sampler2D world_ids_tex : filter_nearest, repeat_enable;
uniform sampler2D world_heightmap_tex : filter_linear, repeat_enable;
uniform sampler2D world_borders_sdf_tex : filter_linear, repeat_enable;

uniform sampler2D lut_tex : source_color, filter_nearest, repeat_disable;
uniform sampler2D paper_grain_tex : filter_linear_mipmap, repeat_enable;

uniform bool has_world_layer = true;
uniform bool has_paper_grain = false;
uniform int location_count = 280;
uniform float globe_radius = 20.0;
uniform float height_scale = 0.0;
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

const float COAST_ZERO = 128.0 / 255.0;

varying float v_lon_deg;
varying float v_lat_deg;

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

float compute_hillshade(
	vec2 world_uv,
	vec2 mex_uv,
	bool use_mex_detail,
	float intl_fade,
	float mex_coast_taper
) {
	vec2 grad = vec2(0.0);
	if (has_world_layer) {
		vec2 w_texel = 1.0 / vec2(textureSize(world_heightmap_tex, 0));
		float w_l = texture(world_heightmap_tex, vec2(world_uv.x - w_texel.x, world_uv.y)).r;
		float w_r = texture(world_heightmap_tex, vec2(world_uv.x + w_texel.x, world_uv.y)).r;
		float w_u = texture(world_heightmap_tex, vec2(world_uv.x, clamp(world_uv.y - w_texel.y, 0.0005, 0.9995))).r;
		float w_d = texture(world_heightmap_tex, vec2(world_uv.x, clamp(world_uv.y + w_texel.y, 0.0005, 0.9995))).r;
		grad = vec2(w_r - w_l, w_d - w_u) * 11.0;
	}

	if (use_mex_detail) {
		// Normalize 16-bit Mexico gradient using 2-texel step & matched slope scale (G-B7).
		vec2 m_step = 2.0 / vec2(textureSize(mexico_heightmap_tex, 0));
		float m_l = texture(mexico_heightmap_tex, clamp(mex_uv - vec2(m_step.x, 0.0), vec2(0.0), vec2(1.0))).r;
		float m_r = texture(mexico_heightmap_tex, clamp(mex_uv + vec2(m_step.x, 0.0), vec2(0.0), vec2(1.0))).r;
		float m_u = texture(mexico_heightmap_tex, clamp(mex_uv - vec2(0.0, m_step.y), vec2(0.0), vec2(1.0))).r;
		float m_d = texture(mexico_heightmap_tex, clamp(mex_uv + vec2(0.0, m_step.y), vec2(0.0), vec2(1.0))).r;
		vec2 m_grad = vec2(m_r - m_l, m_d - m_u) * (24.0 * mex_coast_taper);
		grad = mix(grad, m_grad, intl_fade);
	}

	vec3 relief_n = normalize(vec3(-grad.x, 1.0, -grad.y));
	vec3 sun_dir = normalize(vec3(-0.60, 0.62, -0.50));
	float ndotl = dot(relief_n, sun_dir);
	return clamp((ndotl - sun_dir.y) * 1.55, -0.40, 0.40);
}

vec3 compute_ocean_color(
	vec3 world_sdf,
	float w_sb_fw,
	vec3 mex_sdf,
	float m_coast_fw,
	float mex_box_fade,
	float g15_line,
	float g5_line
) {
	float w_shelf = has_world_layer ? pow(1.0 - smoothstep(0.0, 0.85, world_sdf.g), 1.35) : 0.0;
	float m_shelf = smoothstep(0.24, COAST_ZERO, mex_sdf.b);
	float shelf = mix(w_shelf, max(w_shelf, m_shelf), mex_box_fade * (1.0 - globe_factor * 0.65));

	vec3 ocean_col = mix(deep_ocean_color, coastal_shelf_color, shelf * 0.78);

	// Subtle geographic graticule (15 deg global + 5 deg local when zoomed in flat).
	float grid_alpha = g15_line * mix(0.22, 0.16, globe_factor) + g5_line * 0.10 * (1.0 - globe_factor);
	ocean_col = mix(ocean_col, grid_line_color, clamp(grid_alpha, 0.0, 0.30));

	// Crisp dark shoreline ink along coastlines — un-halved outside Mexico coast (G-B6).
	float w_shore = has_world_layer
		? (1.0 - smoothstep(0.0, w_sb_fw * 1.25 + 0.004, abs(world_sdf.b - COAST_ZERO)))
		: 0.0;
	float m_shore = 1.0 - smoothstep(0.0, m_coast_fw * 1.25 + 0.005, abs(mex_sdf.b - COAST_ZERO));
	float shore_ink = mix(w_shore, max(w_shore, m_shore), mex_box_fade * (1.0 - globe_factor * 0.5));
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

	// Subtle archival cartographic paper grain (flat 2D mode only, +-3.5% around neutral 0.5).
	vec2 paper_uv = vec2(v_lon_deg, -v_lat_deg) * 0.16;
	float flat_grain_w = 1.0 - smoothstep(0.0, 0.72, globe_factor);
	float paper_delta = has_paper_grain ? (texture(paper_grain_tex, paper_uv).r - 0.502) : 0.0;

	vec3 ocean_col = compute_ocean_color(
		world_sdf, w_sb_fw, mex_sdf, m_coast_fw, mex_box_fade, g15_line, g5_line
	);
	ocean_col *= (1.0 + paper_delta * 0.85 * flat_grain_w);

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

		// Refined engraved cartographic hachures for Sierra Madre impassables (Row 2 Alpha, G-B8).
		if (mask_col.a > 0.5) {
			float hatch_tri = abs(fract(hatch_coord) * 2.0 - 1.0);
			float hatch = smoothstep(0.58 - hatch_fw, 0.58 + hatch_fw, hatch_tri);
			float hatch_fade = 1.0 - smoothstep(0.25, 0.85, globe_factor);
			col = mix(col * 0.90, hachure_ink_color, hatch * 0.26 * hatch_fade);
		}

		// Crisp Imperator: Rome fragment-level directional hillshade & pixel-exact elevation tint (G-B7).
		float intl_fade = has_world_layer ? smoothstep(0.0, 0.18, world_sdf.r) : 1.0;
		float is_ocean_coast = has_world_layer ? smoothstep(0.08, 0.28, world_sdf.r) : 1.0;
		float mex_coast_taper = mix(
			1.0,
			smoothstep(0.0, 0.055, max(mex_sdf.b - COAST_ZERO, 0.0)),
			is_ocean_coast
		);
		float hs = compute_hillshade(world_uv, mex_uv, use_mexico, intl_fade, mex_coast_taper);
		float hs_strength = mix(1.0, 0.52, globe_factor);
		vec3 warm_lit = col * vec3(1.22, 1.18, 1.08);
		vec3 cool_shadow = col * vec3(0.72, 0.77, 0.87);
		col = hs >= 0.0
			? mix(col, warm_lit, clamp(hs * 2.25 * hs_strength, 0.0, 0.56))
			: mix(col, cool_shadow, clamp(-hs * 2.25 * hs_strength, 0.0, 0.52));

		float frag_h = has_world_layer ? texture(world_heightmap_tex, world_uv).r : 0.0;
		if (use_mexico) {
			frag_h = mix(frag_h, texture(mexico_heightmap_tex, mex_uv).r, intl_fade);
		}
		float elev_tint = mix(0.93, 1.09, clamp(frag_h, 0.0, 1.0));
		col *= mix(elev_tint, 1.0, globe_factor * 0.55);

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

			// Soft Imperator inner darkening along states & national edges.
			float inner_grad = 1.0 - smoothstep(0.04, 0.24, mex_sdf.g);
			col = mix(col, col * 0.86, inner_grad * state_frontier_mask * mix(0.22, 0.12, globe_factor));

			// Subtle location borders (fade out gently on high 3D globe so Mexico stays clean).
			col = mix(col, col * 0.60, loc_edge * 0.40 * (1.0 - globe_factor * 0.68));
			col = mix(col, state_border_color, state_edge * 0.72 * (1.0 - globe_factor * 0.48));
			col = mix(col, intl_border_color, intl_edge * 0.84);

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
		float coast_ink_weight = mask_col.r > 0.5 ? 0.30 : 0.78;
		final_col = mix(final_col, coast_border_color, coast_ink * coast_ink_weight);
		final_col = mix(final_col, atmosphere_color * 0.65, atmo_rim * 0.26);

		ALBEDO = final_col;
		EMISSION = atmosphere_color * (atmo_rim * 0.62);
		ROUGHNESS = mix(mix(0.42, 0.62, globe_factor), mix(0.84, 0.92, globe_factor), land_mask);
		SPECULAR = mix(mix(0.32, 0.16, globe_factor), mix(0.10, 0.04, globe_factor), land_mask);
	}
}
