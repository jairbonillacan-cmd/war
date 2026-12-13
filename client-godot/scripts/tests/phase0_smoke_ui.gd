extends RefCounted

## Stage C Obsidian Brass UI Durability & Asset-Integrity Suite.
## Invoked by `res://scripts/tests/phase0_smoke.gd` to keep every smoke script well under 450 LOC.

const KuroTooltipScript = preload("res://scripts/ui/kuro_tooltip.gd")

const REQUIRED_UI_ASSETS: Array[String] = [
	# 5 Frames
	"res://assets/ui/frames/panel_frame_9slice.png",
	"res://assets/ui/frames/topbar_frame_9slice.png",
	"res://assets/ui/frames/button_normal_9slice.png",
	"res://assets/ui/frames/button_hover_9slice.png",
	"res://assets/ui/frames/button_active_9slice.png",
	# 9 Emblems
	"res://assets/ui/emblems/bloc_northeast.png",
	"res://assets/ui/emblems/bloc_central_highlands.png",
	"res://assets/ui/emblems/bloc_gulf_south.png",
	"res://assets/ui/emblems/bloc_north.png",
	"res://assets/ui/emblems/bloc_west.png",
	"res://assets/ui/emblems/bloc_bajio.png",
	"res://assets/ui/emblems/bloc_northwest.png",
	"res://assets/ui/emblems/bloc_yucatan.png",
	"res://assets/ui/emblems/world_diplomatic.png",
	# 18 Icons
	"res://assets/ui/icons/money.png",
	"res://assets/ui/icons/material.png",
	"res://assets/ui/icons/manpower.png",
	"res://assets/ui/icons/stability.png",
	"res://assets/ui/icons/political_power.png",
	"res://assets/ui/icons/mode_political.png",
	"res://assets/ui/icons/mode_terrain.png",
	"res://assets/ui/icons/mode_supply.png",
	"res://assets/ui/icons/capital_star.png",
	"res://assets/ui/icons/pause.png",
	"res://assets/ui/icons/play.png",
	"res://assets/ui/icons/terrain_plains.png",
	"res://assets/ui/icons/terrain_hills.png",
	"res://assets/ui/icons/terrain_forest.png",
	"res://assets/ui/icons/terrain_jungle.png",
	"res://assets/ui/icons/terrain_urban.png",
	"res://assets/ui/icons/terrain_mountain.png",
	"res://assets/ui/icons/terrain_impassable_ridge.png",
	# 2 Cartography
	"res://assets/ui/cartography/compass_rose.png",
	"res://assets/ui/cartography/paper_grain.png",
]

const REQUIRED_TOOLTIP_KEYS: Array[String] = [
	"tt_money_title", "tt_money_body",
	"tt_material_title", "tt_material_body",
	"tt_manpower_title", "tt_manpower_body",
	"tt_stability_title", "tt_stability_body",
	"tt_pp_title", "tt_pp_body",
	"tt_mode_political", "tt_mode_terrain", "tt_mode_supply",
]

static func verify_theme_and_assets(en_dict: Dictionary, es_dict: Dictionary) -> String:
	var theme: Theme = load("res://themes/kuro_tactical.tres")
	if theme == null:
		return "Stage C failed to load res://themes/kuro_tactical.tres"

	var panel_sb := theme.get_stylebox("panel", "PanelContainer") as StyleBoxTexture
	if panel_sb == null or panel_sb.texture == null or panel_sb.texture_margin_left != 20.0 or panel_sb.texture_margin_top != 20.0:
		return "Stage C Theme PanelContainer/panel must be StyleBoxTexture with 20px margins"

	var topbar_sb := theme.get_stylebox("panel", "TopBarContainer") as StyleBoxTexture
	if topbar_sb == null or topbar_sb.texture == null or topbar_sb.texture_margin_left != 20.0 or topbar_sb.texture_margin_bottom != 12.0:
		return "Stage C Theme TopBarContainer/panel must be StyleBoxTexture with topbar_frame_9slice margins"

	for state in ["normal", "hover", "pressed"]:
		var btn_sb := theme.get_stylebox(state, "Button") as StyleBoxTexture
		if btn_sb == null or btn_sb.texture == null or btn_sb.texture_margin_left != 8.0 or btn_sb.texture_margin_bottom != 8.0:
			return "Stage C Theme Button/%s must be StyleBoxTexture with 8px margins (VC-04)" % state

	var fill_sb := theme.get_stylebox("fill", "ProgressBar") as StyleBoxFlat
	if fill_sb == null or fill_sb.expand_margin_top > -0.5 or fill_sb.expand_margin_bottom > -0.5:
		return "Stage C Theme ProgressBar/fill must inset inside 1px steel border (VC-05)"

	if not (theme.get_stylebox("focus", "Button") is StyleBoxEmpty):
		return "Stage C Theme Button/focus must be StyleBoxEmpty"

	var tnum_font := theme.get_font("font", "TabularLabel") as FontVariation
	if tnum_font == null or int(tnum_font.opentype_features.get(1953396077, 0)) != 1:
		return "Stage C Theme TabularLabel missing FontVariation with OpenType tnum=1"

	for asset_path in REQUIRED_UI_ASSETS:
		var tex: Resource = load(asset_path)
		if not (tex is Texture2D) or (tex as Texture2D).get_width() <= 0:
			return "Stage C UI asset failed to load as non-null Texture2D: %s" % asset_path

	if en_dict.size() != es_dict.size() or en_dict.size() < 384:
		return "Stage C l10n parity/count mismatch (en=%d es=%d expected>=384)" % [en_dict.size(), es_dict.size()]
	for k in REQUIRED_TOOLTIP_KEYS:
		if not en_dict.has(k) or not es_dict.has(k) or str(en_dict[k]).strip_edges().is_empty() or str(es_dict[k]).strip_edges().is_empty():
			return "Stage C missing/empty tooltip localization key: %s" % k

	var shader_src := FileAccess.get_file_as_string("res://shaders/map_surface.gdshader")
	for needle in ["paper_grain_tex", "filter_linear_mipmap", "repeat_enable", "has_paper_grain"]:
		if not shader_src.contains(needle):
			return "Stage C map_surface.gdshader missing paper grain contract '%s'" % needle
	return ""

static func verify_live_ui(
	hud_root: Control,
	inspector: PanelContainer,
	map_renderer: Node,
	cam: Node,
	ui_store: Node,
	bridge: Node,
	usa_id: int
) -> String:
	if not bool(map_renderer.call("is_paper_grain_loaded")):
		return "Stage C MapRenderer failed to load cartographic paper_grain.png"
	if not bool(map_renderer.call("is_pbr_biomes_loaded")):
		return "Visual Phase 1 MapRenderer failed to load 5-biome PBR Texture2DArrays"

	# Verify CompassRose visibility & opacity vs globe_factor (hidden on 3D globe, visible on flat map).
	var compass: TextureRect = hud_root.get_node("%CompassRose") as TextureRect
	if compass == null or compass.texture == null or compass.mouse_filter != Control.MOUSE_FILTER_IGNORE:
		return "Stage C CompassRose missing texture or MOUSE_FILTER_IGNORE"
	cam.call("set_view_geo_immediate", -95.0, 22.0, 40.0)
	if compass.visible or compass.modulate.a > 0.01:
		return "Stage C CompassRose must hide on 3D Globe (visible=%s alpha=%.3f)" % [str(compass.visible), compass.modulate.a]
	cam.call("set_view_geo_immediate", -102.0, 23.5, 9.2)
	if not compass.visible or compass.modulate.a < 0.35 or compass.modulate.a > 0.48:
		return "Stage C CompassRose alpha invalid in flat mode (visible=%s alpha=%.3f)" % [str(compass.visible), compass.modulate.a]

	# Verify Inspector emblems, capital star, and terrain medallion for CDMX vs Foreign USA.
	ui_store.call("select_location", 6)
	OS.delay_msec(15)
	ui_store.call("_poll_now", false)
	inspector.call("snap_reveal_immediate")
	# Durable guard: Inspector must clear 56px Left Tactical Rail & bottom NewsTicker in closed/open drawer states.
	if inspector.offset_left < 68.0 or inspector.offset_bottom > -64.0:
		return "Left-clip regression: Inspector offset_left=%.1f offset_bottom=%.1f overlaps LeftRail or NewsTicker" % [
			inspector.offset_left, inspector.offset_bottom
		]
	ui_store.call("set_drawer_open", true)
	if inspector.offset_left < 488.0:
		ui_store.call("set_drawer_open", false)
		return "Drawer-overlap regression: Inspector offset_left=%.1f must shift >= 488 when drawer opens" % inspector.offset_left
	ui_store.call("set_drawer_open", false)
	if inspector.offset_left < 68.0 or inspector.offset_left > 72.0:
		return "Drawer-close regression: Inspector offset_left=%.1f did not return to 68" % inspector.offset_left

	# Durable guard: Holding Right Mouse Button and dragging pans the camera smoothly.
	cam.call("set_view_geo_immediate", -100.0, 22.0, 9.2)
	var lon_before_rmb: float = float(cam.call("get_focus_lon_deg"))
	var rmb_down := InputEventMouseButton.new()
	rmb_down.button_index = MOUSE_BUTTON_RIGHT
	rmb_down.pressed = true
	rmb_down.position = Vector2(640.0, 360.0)
	cam.call("_unhandled_input", rmb_down)
	var rmb_move := InputEventMouseMotion.new()
	rmb_move.position = Vector2(760.0, 360.0)
	rmb_move.relative = Vector2(120.0, 0.0)
	cam.call("_unhandled_input", rmb_move)
	var rmb_up := InputEventMouseButton.new()
	rmb_up.button_index = MOUSE_BUTTON_RIGHT
	rmb_up.pressed = false
	rmb_up.position = Vector2(760.0, 360.0)
	cam.call("_unhandled_input", rmb_up)
	var lon_after_rmb: float = float(cam.call("get_focus_lon_deg"))
	if absf(lon_after_rmb - lon_before_rmb) < 0.05:
		return "Hold-RMB drag pan regression: camera lon did not move (before=%.3f after=%.3f)" % [lon_before_rmb, lon_after_rmb]
	cam.call("set_view_geo_immediate", -102.0, 23.5, 9.2)

	var emb: TextureRect = inspector.get_node("%OwnerEmblem") as TextureRect
	var cap_star: TextureRect = inspector.get_node("%CapitalIcon") as TextureRect
	var ter_icon: TextureRect = inspector.get_node("%TerrainIcon") as TextureRect
	if emb == null or emb.texture == null or not emb.texture.resource_path.ends_with("bloc_central_highlands.png"):
		return "Stage C CDMX Inspector missing bloc_central_highlands emblem"
	if cap_star == null or not cap_star.visible or cap_star.texture == null:
		return "Stage C CDMX Inspector missing visible capital_star icon"
	if ter_icon == null or ter_icon.texture == null or not ter_icon.texture.resource_path.ends_with("terrain_urban.png"):
		return "Stage C CDMX Inspector missing terrain_urban medallion"

	ui_store.call("select_location", usa_id)
	OS.delay_msec(15)
	ui_store.call("_poll_now", false)
	inspector.call("snap_reveal_immediate")
	if not emb.texture.resource_path.ends_with("world_diplomatic.png") or cap_star.visible:
		return "Stage C USA Inspector failed world_diplomatic emblem or left capital_star visible"

	# Verify KuroTooltip deterministic clamping across 720p, 1080p, 1440p at all 4 corners + far edges.
	var tip_sz := Vector2(300.0, 96.0)
	for vp in [Vector2(1280.0, 720.0), Vector2(1920.0, 1080.0), Vector2(2560.0, 1440.0)]:
		for anchor in [Vector2(0.0, 0.0), Vector2(vp.x, 0.0), Vector2(0.0, vp.y), Vector2(vp.x, vp.y), Vector2(vp.x - 4.0, vp.y - 4.0)]:
			var p: Vector2 = KuroTooltipScript.clamp_tooltip_pos(anchor, tip_sz, vp)
			if p.x < 0.0 or p.y < 0.0 or p.x + tip_sz.x > vp.x or p.y + tip_sz.y > vp.y:
				return "Stage C KuroTooltip clamped outside viewport %s at anchor %s -> %s" % [str(vp), str(anchor), str(p)]

	# Verify live KuroTooltip audit helper clears TopBar brass rail (VC-02) and stays inside viewport (VC-03).
	var tip: PanelContainer = hud_root.get_node("%KuroTooltip") as PanelContainer
	var top_bar: Control = hud_root.get_node("%TopBarPanel") as Control
	var vp_sz: Vector2 = hud_root.get_viewport().get_visible_rect().size
	if tip == null or tip.mouse_filter != Control.MOUSE_FILTER_IGNORE:
		return "Stage C KuroTooltip missing or does not ignore mouse"
	hud_root.call("show_audit_tooltip", "money")
	if not tip.visible or tip.position.x < 0.0 or tip.position.y < 0.0 or tip.position.x + tip.size.x > vp_sz.x or tip.position.y + tip.size.y > vp_sz.y:
		return "Stage C live KuroTooltip out of viewport %s bounds: pos=%s size=%s" % [str(vp_sz), str(tip.position), str(tip.size)]
	if tip.global_position.y < top_bar.get_global_rect().end.y + 4.0:
		return "VC-02 regression: KuroTooltip y=%.1f overlaps TopBar end_y=%.1f" % [tip.global_position.y, top_bar.get_global_rect().end.y]
	hud_root.call("show_audit_tooltip", "")
	if tip.visible:
		return "Stage C KuroTooltip failed to hide via show_audit_tooltip('')"

	# Verify mipmap filtering on minified emblems/icons/compass (VC-06).
	for tex_node in [hud_root.get_node("%PlayerEmblem") as CanvasItem, compass, emb, ter_icon]:
		if tex_node == null or tex_node.texture_filter != CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS:
			return "VC-06 regression: %s missing TEXTURE_FILTER_LINEAR_WITH_MIPMAPS" % (tex_node.name if tex_node != null else "null")

	# Verify Pause/Play icon dynamically swaps when toggling pause state.
	var pause_btn: Button = hud_root.get_node("%PauseBtn") as Button
	if pause_btn == null or pause_btn.icon == null or not pause_btn.icon.resource_path.ends_with("play.png"):
		return "Stage C PauseBtn expected play.png when paused"
	bridge.call("set_paused", false)
	OS.delay_msec(15)
	ui_store.call("_poll_now", false)
	if pause_btn.icon == null or not pause_btn.icon.resource_path.ends_with("pause.png"):
		bridge.call("set_paused", true)
		return "Stage C PauseBtn failed to swap to pause.png when running"
	bridge.call("set_paused", true)
	OS.delay_msec(15)
	ui_store.call("_poll_now", false)
	if pause_btn.icon == null or not pause_btn.icon.resource_path.ends_with("play.png"):
		return "Stage C PauseBtn failed to swap back to play.png when paused"

	# Verify strict 1-of-3 ButtonGroup mutual exclusion across programmatic map_mode 0->1->2->0 switches.
	var mode_btns: Array[Button] = [
		hud_root.get_node("%ModePoliticalBtn") as Button,
		hud_root.get_node("%ModeTerrainBtn") as Button,
		hud_root.get_node("%ModeSupplyBtn") as Button,
	]
	for target_mode: int in [1, 2, 0]:
		bridge.call("set_map_mode", target_mode)
		OS.delay_msec(15)
		ui_store.call("_poll_now", false)
		for bi in range(mode_btns.size()):
			var expected: bool = (bi == target_mode)
			if mode_btns[bi].button_pressed != expected:
				return "Stage C MapMode ButtonGroup exclusion failed for mode=%d btn=%d (pressed=%s)" % [
					target_mode, bi, str(mode_btns[bi].button_pressed)
				]
	return ""
