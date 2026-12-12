class_name GlobeProjection
extends RefCounted

## Focus-centered tangent-plane 3D Globe <-> Flat Map projection & exact all-zoom ray picking.
## Matches `client-godot/shaders/map_surface.gdshader` vertex math identically.

const GLOBE_RADIUS: float = 20.0
const MIN_ALTITUDE: float = 0.75

static func wrap_lon_deg(lon_deg: float) -> float:
	var wrapped := fmod(lon_deg + 180.0, 360.0)
	if wrapped < 0.0:
		wrapped += 360.0
	return wrapped - 180.0

static func pitch_deg_for_altitude(alt: float) -> float:
	if alt >= 26.0:
		return -90.0
	if alt >= 12.0:
		return lerpf(-76.0, -90.0, smoothstep(12.0, 26.0, alt))
	return lerpf(-54.0, -76.0, smoothstep(MIN_ALTITUDE, 12.0, alt))

static func camera_pose_for_altitude(alt: float) -> Transform3D:
	var pitch_deg := pitch_deg_for_altitude(alt)
	var pitch_rad := deg_to_rad(pitch_deg)
	var back_dist := 0.0 if pitch_deg <= -89.9 else (alt / maxf(0.15, tan(-pitch_rad)))
	var cam_pos := Vector3(0.0, alt, back_dist)
	return Transform3D(Basis.from_euler(Vector3(pitch_rad, 0.0, 0.0)), cam_pos)

static func geo_to_base_point_and_normal(
	lon_deg: float,
	lat_deg: float,
	focus_lon_deg: float,
	focus_lat_deg: float,
	globe_factor: float
) -> Array:
	var dlon := deg_to_rad(wrap_lon_deg(lon_deg - focus_lon_deg))
	var lat := deg_to_rad(clampf(lat_deg, -89.9, 89.9))
	var fl := deg_to_rad(focus_lat_deg)
	var sl := sin(fl)
	var cl := cos(fl)
	var cl_flat := maxf(cl, 0.05)

	var sx0 := cos(lat) * sin(dlon)
	var sy0 := sin(lat)
	var sz0 := cos(lat) * cos(dlon)
	var n_sphere := Vector3(sx0, sy0 * sl + sz0 * cl, -sy0 * cl + sz0 * sl)
	var p_sphere := Vector3(
		GLOBE_RADIUS * n_sphere.x,
		GLOBE_RADIUS * (n_sphere.y - 1.0),
		GLOBE_RADIUS * n_sphere.z
	)
	var p_flat := Vector3(GLOBE_RADIUS * dlon * cl_flat, 0.0, GLOBE_RADIUS * (fl - lat))
	var p_base := p_flat.lerp(p_sphere, globe_factor)
	# Guard antipode g=0.5 zero-length normal identically to map_surface.gdshader (G-B1).
	var n_raw := Vector3.UP.lerp(n_sphere, globe_factor)
	var n_base := n_raw.normalized() if n_raw.length_squared() > 1e-8 else n_sphere
	return [p_base, n_base, n_sphere]

static func pick_sphere_ray(ray_origin: Vector3, dir: Vector3, focus_lon_deg: float, focus_lat_deg: float) -> Vector2:
	var center := Vector3(0.0, -GLOBE_RADIUS, 0.0)
	var oc := ray_origin - center
	var b := oc.dot(dir)
	var c := oc.dot(oc) - GLOBE_RADIUS * GLOBE_RADIUS
	var disc := b * b - c
	if disc < 0.0:
		return Vector2(NAN, NAN)
	var t := -b - sqrt(disc)
	if t <= 0.0:
		return Vector2(NAN, NAN)
	var hit := ray_origin + dir * t
	var n := (hit - center) / GLOBE_RADIUS
	if n.dot(dir) >= 0.0:
		return Vector2(NAN, NAN)
	var fl := deg_to_rad(focus_lat_deg)
	var sl := sin(fl)
	var cl := cos(fl)
	var sx0 := n.x
	var sy0 := n.y * sl - n.z * cl
	var sz0 := n.y * cl + n.z * sl
	var lat_deg := rad_to_deg(asin(clampf(sy0, -1.0, 1.0)))
	var lon_deg := wrap_lon_deg(focus_lon_deg + rad_to_deg(atan2(sx0, sz0)))
	return Vector2(lon_deg, lat_deg)

static func flat_xz_to_lon_lat(pos: Vector3, focus_lon_deg: float, focus_lat_deg: float) -> Vector2:
	var fl := deg_to_rad(focus_lat_deg)
	var cl := maxf(cos(fl), 0.05)
	var dlon_rad := pos.x / (GLOBE_RADIUS * cl)
	var lat_rad := fl - pos.z / GLOBE_RADIUS
	if absf(dlon_rad) > PI or absf(lat_rad) > PI * 0.5:
		return Vector2(NAN, NAN)
	return Vector2(wrap_lon_deg(focus_lon_deg + rad_to_deg(dlon_rad)), rad_to_deg(lat_rad))

static func pick_flat_ray(
	ray_origin: Vector3,
	dir: Vector3,
	focus_lon_deg: float,
	focus_lat_deg: float,
	height_scale: float,
	height_sampler: Callable
) -> Vector2:
	if dir.y >= -0.0001:
		return Vector2(NAN, NAN)
	var t_bot := -ray_origin.y / dir.y
	if t_bot <= 0.0:
		return Vector2(NAN, NAN)
	if height_scale < 0.01 or not height_sampler.is_valid():
		return flat_xz_to_lon_lat(ray_origin + dir * t_bot, focus_lon_deg, focus_lat_deg)

	# 16-step slab march + 6-step bisection when vertex height relief is explicitly enabled.
	var t_top := maxf(0.0, (height_scale - ray_origin.y) / dir.y)
	const STEPS := 16
	var dt := (t_bot - t_top) / float(STEPS)
	var prev_t := t_top
	for i in range(1, STEPS + 1):
		var cur_t := t_top + dt * float(i)
		var p := ray_origin + dir * cur_t
		var geo := flat_xz_to_lon_lat(p, focus_lon_deg, focus_lat_deg)
		if is_nan(geo.x):
			continue
		var surf_y: float = float(height_sampler.call(geo.x, geo.y)) * height_scale
		if p.y <= surf_y:
			if surf_y <= 0.00001:
				return flat_xz_to_lon_lat(ray_origin + dir * t_bot, focus_lon_deg, focus_lat_deg)
			var lo := prev_t
			var hi := cur_t
			for _b in range(6):
				var mid := 0.5 * (lo + hi)
				var mp := ray_origin + dir * mid
				var mgeo := flat_xz_to_lon_lat(mp, focus_lon_deg, focus_lat_deg)
				if not is_nan(mgeo.x) and mp.y <= float(height_sampler.call(mgeo.x, mgeo.y)) * height_scale:
					hi = mid
				else:
					lo = mid
			return flat_xz_to_lon_lat(ray_origin + dir * hi, focus_lon_deg, focus_lat_deg)
		prev_t = cur_t

	return flat_xz_to_lon_lat(ray_origin + dir * t_bot, focus_lon_deg, focus_lat_deg)

## 6-iteration 3x3 Newton-Raphson intersection on mix(P_flat, P_sphere, g) (< 0.005 deg error).
static func pick_transition_ray(
	ray_origin: Vector3,
	dir: Vector3,
	focus_lon_deg: float,
	focus_lat_deg: float,
	g: float
) -> Vector2:
	var sphere_geo := pick_sphere_ray(ray_origin, dir, focus_lon_deg, focus_lat_deg)
	var plane_geo := Vector2(NAN, NAN)
	var t_plane := -1.0
	if dir.y < -0.0001:
		t_plane = -ray_origin.y / dir.y
		if t_plane > 0.0:
			plane_geo = flat_xz_to_lon_lat(ray_origin + dir * t_plane, focus_lon_deg, focus_lat_deg)

	var has_s := not is_nan(sphere_geo.x)
	var has_p := not is_nan(plane_geo.x)
	if not has_s and not has_p:
		return Vector2(NAN, NAN)

	var dlon := 0.0
	var lat := deg_to_rad(focus_lat_deg)
	var t := maxf(1.0, ray_origin.y)
	if has_s and has_p:
		var ds := deg_to_rad(wrap_lon_deg(sphere_geo.x - focus_lon_deg))
		var dp := deg_to_rad(wrap_lon_deg(plane_geo.x - focus_lon_deg))
		dlon = lerpf(dp, ds, g)
		lat = lerpf(deg_to_rad(plane_geo.y), deg_to_rad(sphere_geo.y), g)
		var sp: Vector3 = geo_to_base_point_and_normal(sphere_geo.x, sphere_geo.y, focus_lon_deg, focus_lat_deg, 1.0)[0]
		t = lerpf(t_plane, (sp - ray_origin).dot(dir), g)
	elif has_s:
		dlon = deg_to_rad(wrap_lon_deg(sphere_geo.x - focus_lon_deg))
		lat = deg_to_rad(sphere_geo.y)
		var sp: Vector3 = geo_to_base_point_and_normal(sphere_geo.x, sphere_geo.y, focus_lon_deg, focus_lat_deg, 1.0)[0]
		t = maxf(0.1, (sp - ray_origin).dot(dir))
	else:
		dlon = clampf(deg_to_rad(wrap_lon_deg(plane_geo.x - focus_lon_deg)), -PI * 0.92, PI * 0.92)
		lat = clampf(deg_to_rad(plane_geo.y), -PI * 0.48, PI * 0.48)
		t = t_plane

	var fl := deg_to_rad(focus_lat_deg)
	var sl := sin(fl)
	var cl := cos(fl)
	var cl_flat := maxf(cl, 0.05)
	var dp_flat_dlon := Vector3(GLOBE_RADIUS * cl_flat, 0.0, 0.0)
	var dp_flat_dlat := Vector3(0.0, 0.0, -GLOBE_RADIUS)

	for _iter in range(6):
		var c_lat := cos(lat)
		var s_lat := sin(lat)
		var s_dl := sin(dlon)
		var c_dl := cos(dlon)
		var sx0 := c_lat * s_dl
		var sy0 := s_lat
		var sz0 := c_lat * c_dl

		var n_sphere := Vector3(sx0, sy0 * sl + sz0 * cl, -sy0 * cl + sz0 * sl)
		var p_sphere := Vector3(GLOBE_RADIUS * n_sphere.x, GLOBE_RADIUS * (n_sphere.y - 1.0), GLOBE_RADIUS * n_sphere.z)
		var p_flat := Vector3(GLOBE_RADIUS * dlon * cl_flat, 0.0, GLOBE_RADIUS * (fl - lat))
		var p_surf := p_flat.lerp(p_sphere, g)
		var residual := p_surf - (ray_origin + dir * t)
		if residual.length_squared() < 1e-8:
			break

		var dn_dlon := Vector3(sz0, -sx0 * cl, -sx0 * sl)
		var dsx_lat := -s_lat * s_dl
		var dsy_lat := c_lat
		var dsz_lat := -s_lat * c_dl
		var dn_dlat := Vector3(dsx_lat, dsy_lat * sl + dsz_lat * cl, -dsy_lat * cl + dsz_lat * sl)

		var jac := Basis(dp_flat_dlon.lerp(dn_dlon * GLOBE_RADIUS, g), dp_flat_dlat.lerp(dn_dlat * GLOBE_RADIUS, g), -dir)
		if absf(jac.determinant()) < 1e-6:
			break
		var step := jac.inverse() * residual
		dlon = clampf(dlon - clampf(step.x, -0.5, 0.5), -PI, PI)
		lat = clampf(lat - clampf(step.y, -0.5, 0.5), -PI * 0.499, PI * 0.499)
		t = maxf(0.01, t - step.z)

	# Recompute final residual & normal AFTER the Newton loop and reject back-facing hits (G-B9).
	var fc_lat := cos(lat)
	var fs_lat := sin(lat)
	var fs_dl := sin(dlon)
	var fc_dl := cos(dlon)
	var fsx0 := fc_lat * fs_dl
	var fsy0 := fs_lat
	var fsz0 := fc_lat * fc_dl
	var final_n_sphere := Vector3(fsx0, fsy0 * sl + fsz0 * cl, -fsy0 * cl + fsz0 * sl)
	var final_p_sphere := Vector3(
		GLOBE_RADIUS * final_n_sphere.x,
		GLOBE_RADIUS * (final_n_sphere.y - 1.0),
		GLOBE_RADIUS * final_n_sphere.z
	)
	var final_p_flat := Vector3(GLOBE_RADIUS * dlon * cl_flat, 0.0, GLOBE_RADIUS * (fl - lat))
	var final_p_surf := final_p_flat.lerp(final_p_sphere, g)
	var final_residual := final_p_surf - (ray_origin + dir * t)
	if final_residual.length() > 0.20 or t <= 0.0:
		return Vector2(NAN, NAN)

	var final_n_raw := Vector3.UP.lerp(final_n_sphere, g)
	var final_n_base := final_n_raw.normalized() if final_n_raw.length_squared() > 1e-8 else final_n_sphere
	if final_n_base.dot(dir) >= 0.0:
		return Vector2(NAN, NAN)
	return Vector2(wrap_lon_deg(focus_lon_deg + rad_to_deg(dlon)), rad_to_deg(lat))

## Computes an upright tangent-plane label Basis (x_axis.x > 0 strictly, never flipped near poles, G-B3).
static func label_tangent_basis(
	lon_deg: float,
	lat_deg: float,
	focus_lon_deg: float,
	sl: float,
	cl: float,
	globe_factor: float,
	n_base: Vector3,
	scale_xy: float
) -> Basis:
	var raw_east: Vector3
	if absf(lat_deg) > 65.0:
		raw_east = Vector3.RIGHT
	else:
		var dlon := deg_to_rad(wrap_lon_deg(lon_deg - focus_lon_deg))
		raw_east = Vector3.RIGHT.lerp(Vector3(cos(dlon), -sin(dlon) * cl, -sin(dlon) * sl), globe_factor)
	var x_axis := raw_east - n_base * raw_east.dot(n_base)
	if x_axis.length_squared() < 0.0001:
		x_axis = Vector3.RIGHT - n_base * n_base.x
	x_axis = x_axis.normalized()
	if x_axis.x < 0.0:
		x_axis = -x_axis
	if x_axis.x < 0.05:
		x_axis = (Vector3.RIGHT - n_base * n_base.x).normalized()
	var y_axis := n_base.cross(x_axis).normalized()
	return Basis(x_axis * scale_xy, y_axis * scale_xy, n_base)
