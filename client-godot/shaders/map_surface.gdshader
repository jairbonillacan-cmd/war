shader_type spatial;
render_mode cull_back, diffuse_lambert, specular_schlick_ggx;

// Imperator: Rome / Intel 2-Texture Indirection + Hybrid 3D <-> 2D Relief Morph (ADR-004)
uniform sampler2D map_ids_tex : filter_nearest, repeat_disable;
uniform sampler2D heightmap_tex : filter_linear, repeat_disable;
uniform sampler2D borders_sdf_tex : filter_linear, repeat_disable;
uniform sampler2D lut_tex : filter_nearest, repeat_disable;

uniform int location_count = 84;
uniform float height_scale = 1.65;
uniform float zoom_progress : hint_range(0.0, 1.0) = 0.55;

varying float v_elevation;

void vertex() {
	float relief_factor = 1.0 - zoom_progress;
	float h = texture(heightmap_tex, UV).r;
	v_elevation = h;
	VERTEX.y += h * height_scale * relief_factor;

	// Analytical heightmap gradient normal blended smoothly toward flat +Y in 2D mode.
	vec2 texel = 1.0 / vec2(textureSize(heightmap_tex, 0));
	float h_l = texture(heightmap_tex, clamp(UV - vec2(texel.x, 0.0), vec2(0.0), vec2(1.0))).r;
	float h_r = texture(heightmap_tex, clamp(UV + vec2(texel.x, 0.0), vec2(0.0), vec2(1.0))).r;
	float h_d = texture(heightmap_tex, clamp(UV - vec2(0.0, texel.y), vec2(0.0), vec2(1.0))).r;
	float h_u = texture(heightmap_tex, clamp(UV + vec2(0.0, texel.y), vec2(0.0), vec2(1.0))).r;

	float slope_strength = height_scale * relief_factor * 14.0;
	vec3 relief_n = normalize(vec3((h_l - h_r) * slope_strength, 1.0, (h_d - h_u) * slope_strength));
	NORMAL = normalize(mix(relief_n, vec3(0.0, 1.0, 0.0), zoom_progress * 0.85));
}

void fragment() {
	vec4 id_sample = texture(map_ids_tex, UV);
	vec3 sdf = texture(borders_sdf_tex, UV).rgb;

	// Ocean rendering (water pixels have alpha == 0.0 in map_ids.png)
	if (id_sample.a < 0.5) {
		// sdf.b encodes signed coastline distance: 0.5 at shoreline, < 0.5 into ocean.
		float shelf = smoothstep(0.28, 0.50, sdf.b);
		vec3 deep_ocean = vec3(0.068, 0.125, 0.205);
		vec3 coastal_shelf = vec3(0.115, 0.225, 0.315);
		vec3 ocean_col = mix(deep_ocean, coastal_shelf, shelf);

		// Crisp dark shoreline ink line
		float shore_aa = max(fwidth(sdf.b), 0.004);
		float shore_line = 1.0 - smoothstep(0.475 - shore_aa, 0.50, sdf.b);
		ocean_col = mix(ocean_col, vec3(0.035, 0.065, 0.110), (1.0 - shore_line) * 0.65);

		// Subtle tactical lat/lon graticule visible in 2D overview
		vec2 grid_uv = fract(UV * vec2(16.0, 10.0));
		vec2 grid_dist = min(grid_uv, 1.0 - grid_uv);
		float grid_line = 1.0 - smoothstep(0.004, 0.012, min(grid_dist.x, grid_dist.y));
		ocean_col += vec3(0.04, 0.06, 0.09) * grid_line * (0.25 + 0.55 * zoom_progress);

		ALBEDO = ocean_col;
		ROUGHNESS = mix(0.32, 0.78, zoom_progress);
		SPECULAR = mix(0.45, 0.08, zoom_progress);
	} else {
		// Decode 16-bit location ID from R (low byte) + G (high byte)
		int loc_id = int(round(id_sample.r * 255.0)) + int(round(id_sample.g * 255.0)) * 256;
		float lut_u = (float(loc_id) + 0.5) / float(max(location_count, 1));

		vec3 primary_col = texture(lut_tex, vec2(lut_u, 0.5 / 3.0)).rgb;
		vec3 secondary_col = texture(lut_tex, vec2(lut_u, 1.5 / 3.0)).rgb;
		vec4 mask_col = texture(lut_tex, vec2(lut_u, 2.5 / 3.0));

		vec3 col = primary_col;

		// Diagonal occupation stripes when military controller != legal owner (Row 1)
		if (length(primary_col - secondary_col) > 0.025) {
			float stripe = step(0.5, fract((UV.x + UV.y) * 95.0));
			col = mix(primary_col, secondary_col, stripe * 0.72);
		}

		// EU5-style impassable Sierra Madre ridge diagonal hachure (Row 2 Alpha)
		if (mask_col.a > 0.5) {
			float hatch = smoothstep(0.35, 0.65, sin((UV.x * 260.0 - UV.y * 260.0) * 3.14159));
			col = mix(col * 0.72, vec3(0.24, 0.25, 0.28), hatch * 0.48);
		}

		// Subtle 3D elevation lighting modulation (fades smoothly in 2D mode)
		float relief_tint = mix(0.86, 1.14, clamp(v_elevation * 1.15, 0.0, 1.0));
		col *= mix(relief_tint, 1.0, zoom_progress * 0.65);

		// Precomputed SDF borders with fwidth() anti-aliasing (zero raster jaggies)
		float loc_fw = max(fwidth(sdf.r), 0.006);
		float loc_edge = 1.0 - smoothstep(0.05, 0.13 + loc_fw * 1.6, sdf.r);

		float state_fw = max(fwidth(sdf.g), 0.006);
		float state_edge = 1.0 - smoothstep(0.06, 0.16 + state_fw * 1.8, sdf.g);

		float coast_fw = max(fwidth(sdf.b), 0.005);
		float coast_edge = 1.0 - smoothstep(0.50, 0.545 + coast_fw * 1.5, sdf.b);

		// Subtle inner darkened border gradient (Imperator/EU5 legibility)
		float inner_grad = 1.0 - smoothstep(0.08, 0.42, sdf.g);
		col = mix(col, col * 0.80, inner_grad * (0.28 + 0.18 * zoom_progress));

		// Apply location, state, and coastal borders
		col = mix(col, col * 0.52, loc_edge * 0.45);
		col = mix(col, vec3(0.09, 0.10, 0.12), state_edge * 0.68);
		col = mix(col, vec3(0.06, 0.09, 0.14), coast_edge * 0.85);

		// Row 2 interactive highlight mask: B = same state, G = hover, R = selected
		if (mask_col.b > 0.1) {
			col = mix(col, vec3(0.96, 0.92, 0.76), 0.13);
		}
		if (mask_col.g > 0.5) {
			col = mix(col, vec3(1.0, 0.98, 0.90), 0.22);
		}
		if (mask_col.r > 0.5) {
			col = mix(col, vec3(1.0, 0.88, 0.48), 0.28 + loc_edge * 0.55);
		}

		ALBEDO = col;
		ROUGHNESS = mix(0.82, 0.94, zoom_progress);
		SPECULAR = mix(0.14, 0.03, zoom_progress);
	}
}
