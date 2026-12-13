extends Control

## EU5-Inspired 8-Bloc Mexico Scenario Selection Screen:
## Slim top bar (Back | Random Bloc | Observe | 1 January 1900 | Political/Terrain | EN/ES),
## compact left Bloc Dossier Card with painted header banner, and bottom-center "Play as <Bloc>"
## CTA + 8-emblem quick ribbon leaving > 75% open zoomable Mexico map.

signal back_requested
signal start_campaign_requested(nation_id: int, observe_mode: bool)

const BANNER_TEX: Texture2D = preload("res://assets/brand/keyart/briefing_header_mexico.png")
const EMBLEMS := {
	"bloc_northeast": preload("res://assets/ui/emblems/bloc_northeast.png"),
	"bloc_central_highlands": preload("res://assets/ui/emblems/bloc_central_highlands.png"),
	"bloc_gulf_south": preload("res://assets/ui/emblems/bloc_gulf_south.png"),
	"bloc_north": preload("res://assets/ui/emblems/bloc_north.png"),
	"bloc_west": preload("res://assets/ui/emblems/bloc_west.png"),
	"bloc_bajio": preload("res://assets/ui/emblems/bloc_bajio.png"),
	"bloc_northwest": preload("res://assets/ui/emblems/bloc_northwest.png"),
	"bloc_yucatan": preload("res://assets/ui/emblems/bloc_yucatan.png"),
}

const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_BRASS_HI := Color(0.949, 0.761, 0.420, 1.0)
const COL_TEXT := Color(0.935, 0.925, 0.895, 1.0)
const COL_MUTED := Color(0.665, 0.714, 0.773, 1.0)
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)

var _blocs: Array = []
var _selected_nation: int = 0
var _observe_mode: bool = false
var _back_btn: Button = null
var _random_btn: Button = null
var _observe_btn: Button = null
var _date_lbl: Label = null
var _pol_btn: Button = null
var _ter_btn: Button = null
var _lang_btn: Button = null
var _emblem_rect: TextureRect = null
var _bloc_name_lbl: Label = null
var _capital_lbl: Label = null
var _briefing_lbl: Label = null
var _trait_lbl: Label = null
var _snap_grid: GridContainer = null
var _play_cta_btn: Button = null
var _hint_lbl: Label = null
var _version_lbl: Label = null
var _strip_buttons: Array[Button] = []

func _ready() -> void:
	visible = false
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_build_ui()
	UiStore.selected_location_updated.connect(_on_map_location_picked)
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			_refresh_dossier()
	)

func _make_cta_style(hover: bool) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.56, 0.39, 0.14, 0.98) if hover else Color(0.42, 0.29, 0.10, 0.96)
	sb.border_color = Color(1.0, 0.89, 0.62, 1.0) if hover else COL_BRASS_HI
	sb.set_border_width_all(2)
	sb.set_corner_radius_all(4)
	sb.content_margin_left = 20.0
	sb.content_margin_right = 20.0
	sb.content_margin_top = 8.0
	sb.content_margin_bottom = 8.0
	return sb

func _build_ui() -> void:
	# Slim EU5-inspired top bar (`44 px`).
	var top_bar := PanelContainer.new()
	top_bar.set_anchors_preset(Control.PRESET_TOP_WIDE)
	top_bar.offset_bottom = 44.0
	var top_sb := StyleBoxFlat.new()
	top_sb.bg_color = Color(0.055, 0.075, 0.106, 0.95)
	top_sb.border_color = Color(0.776, 0.631, 0.357, 0.70)
	top_sb.border_width_bottom = 1
	top_sb.content_margin_left = 12.0
	top_sb.content_margin_right = 12.0
	top_sb.content_margin_top = 5.0
	top_sb.content_margin_bottom = 5.0
	top_bar.add_theme_stylebox_override("panel", top_sb)
	add_child(top_bar)

	var top_row := HBoxContainer.new()
	top_row.add_theme_constant_override("separation", 8)
	top_bar.add_child(top_row)

	_back_btn = Button.new()
	_back_btn.custom_minimum_size = Vector2(96.0, 30.0)
	_back_btn.focus_mode = Control.FOCUS_NONE
	_back_btn.pressed.connect(func() -> void: back_requested.emit())
	top_row.add_child(_back_btn)

	_random_btn = Button.new()
	_random_btn.custom_minimum_size = Vector2(124.0, 30.0)
	_random_btn.focus_mode = Control.FOCUS_NONE
	_random_btn.pressed.connect(_pick_random_bloc)
	top_row.add_child(_random_btn)

	_observe_btn = Button.new()
	_observe_btn.custom_minimum_size = Vector2(104.0, 30.0)
	_observe_btn.toggle_mode = true
	_observe_btn.focus_mode = Control.FOCUS_NONE
	_observe_btn.toggled.connect(func(on: bool) -> void:
		_observe_mode = on
		_refresh_cta()
	)
	top_row.add_child(_observe_btn)

	_date_lbl = Label.new()
	_date_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_date_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_date_lbl.add_theme_font_size_override("font_size", 14)
	_date_lbl.add_theme_color_override("font_color", COL_BRASS_HI)
	top_row.add_child(_date_lbl)

	_pol_btn = Button.new()
	_pol_btn.custom_minimum_size = Vector2(100.0, 30.0)
	_pol_btn.focus_mode = Control.FOCUS_NONE
	_pol_btn.pressed.connect(func() -> void: UiStore.set_map_mode(0))
	top_row.add_child(_pol_btn)

	_ter_btn = Button.new()
	_ter_btn.custom_minimum_size = Vector2(100.0, 30.0)
	_ter_btn.focus_mode = Control.FOCUS_NONE
	_ter_btn.pressed.connect(func() -> void: UiStore.set_map_mode(1))
	top_row.add_child(_ter_btn)

	_lang_btn = Button.new()
	_lang_btn.custom_minimum_size = Vector2(54.0, 30.0)
	_lang_btn.focus_mode = Control.FOCUS_NONE
	_lang_btn.pressed.connect(func() -> void: UiStore.toggle_language())
	top_row.add_child(_lang_btn)

	# Compact LEFT Bloc Dossier Card (EU5 Shot 9 proportions — leaves >75% center/right map clear).
	var dossier := PanelContainer.new()
	dossier.set_anchors_preset(Control.PRESET_TOP_LEFT)
	dossier.offset_left = 18.0
	dossier.offset_top = 58.0
	dossier.offset_right = 374.0
	var dsb := StyleBoxFlat.new()
	dsb.bg_color = Color(0.059, 0.075, 0.102, 0.94)
	dsb.border_color = Color(0.776, 0.631, 0.357, 0.80)
	dsb.set_border_width_all(1)
	dsb.set_corner_radius_all(4)
	dsb.set_content_margin_all(0.0)
	dossier.add_theme_stylebox_override("panel", dsb)
	add_child(dossier)

	var dv := VBoxContainer.new()
	dv.add_theme_constant_override("separation", 0)
	dossier.add_child(dv)

	# Painted war-room banner header with bloc emblem & title overlaid cleanly.
	var banner_box := Control.new()
	banner_box.custom_minimum_size = Vector2(354.0, 110.0)
	banner_box.clip_contents = true
	dv.add_child(banner_box)

	var banner_img := TextureRect.new()
	banner_img.texture = BANNER_TEX
	banner_img.set_anchors_preset(Control.PRESET_FULL_RECT)
	banner_img.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	banner_img.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	banner_img.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	banner_box.add_child(banner_img)

	var banner_scrim := ColorRect.new()
	banner_scrim.set_anchors_preset(Control.PRESET_FULL_RECT)
	banner_scrim.color = Color(0.04, 0.055, 0.08, 0.66)
	banner_box.add_child(banner_scrim)

	var hdr_margin := MarginContainer.new()
	hdr_margin.set_anchors_preset(Control.PRESET_FULL_RECT)
	hdr_margin.add_theme_constant_override("margin_left", 14)
	hdr_margin.add_theme_constant_override("margin_right", 14)
	hdr_margin.add_theme_constant_override("margin_top", 14)
	hdr_margin.add_theme_constant_override("margin_bottom", 12)
	banner_box.add_child(hdr_margin)

	var hdr := HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 12)
	hdr_margin.add_child(hdr)

	_emblem_rect = TextureRect.new()
	_emblem_rect.custom_minimum_size = Vector2(72.0, 72.0)
	_emblem_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_emblem_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_emblem_rect.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	hdr.add_child(_emblem_rect)

	var title_box := VBoxContainer.new()
	title_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title_box.alignment = BoxContainer.ALIGNMENT_CENTER
	title_box.add_theme_constant_override("separation", 3)
	hdr.add_child(title_box)

	_bloc_name_lbl = Label.new()
	_bloc_name_lbl.add_theme_font_size_override("font_size", 19)
	_bloc_name_lbl.add_theme_color_override("font_color", COL_TEXT)
	_bloc_name_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	title_box.add_child(_bloc_name_lbl)

	_capital_lbl = Label.new()
	_capital_lbl.add_theme_font_size_override("font_size", 12)
	_capital_lbl.add_theme_color_override("font_color", COL_BRASS_HI)
	title_box.add_child(_capital_lbl)

	var body_pad := MarginContainer.new()
	body_pad.add_theme_constant_override("margin_left", 14)
	body_pad.add_theme_constant_override("margin_right", 14)
	body_pad.add_theme_constant_override("margin_top", 12)
	body_pad.add_theme_constant_override("margin_bottom", 14)
	dv.add_child(body_pad)

	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 10)
	body_pad.add_child(body)

	_briefing_lbl = Label.new()
	_briefing_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_briefing_lbl.add_theme_font_size_override("font_size", 12)
	_briefing_lbl.add_theme_color_override("font_color", Color(0.84, 0.86, 0.90, 1.0))
	body.add_child(_briefing_lbl)

	var trait_card := PanelContainer.new()
	var tsb := StyleBoxFlat.new()
	tsb.bg_color = Color(0.082, 0.130, 0.118, 0.88)
	tsb.border_color = Color(0.239, 0.722, 0.478, 0.60)
	tsb.set_border_width_all(1)
	tsb.set_corner_radius_all(3)
	tsb.set_content_margin_all(8.0)
	trait_card.add_theme_stylebox_override("panel", tsb)
	body.add_child(trait_card)

	_trait_lbl = Label.new()
	_trait_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_trait_lbl.add_theme_font_size_override("font_size", 12)
	_trait_lbl.add_theme_color_override("font_color", COL_POS)
	trait_card.add_child(_trait_lbl)

	_snap_grid = GridContainer.new()
	_snap_grid.columns = 2
	_snap_grid.add_theme_constant_override("h_separation", 12)
	_snap_grid.add_theme_constant_override("v_separation", 6)
	body.add_child(_snap_grid)

	# Bottom-center EU5 CTA + compact 8-emblem quick selector ribbon.
	var bot_center := CenterContainer.new()
	bot_center.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	bot_center.offset_top = -146.0
	bot_center.offset_bottom = -12.0
	bot_center.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(bot_center)

	var bot_stack := VBoxContainer.new()
	bot_stack.alignment = BoxContainer.ALIGNMENT_CENTER
	bot_stack.add_theme_constant_override("separation", 8)
	bot_center.add_child(bot_stack)

	_play_cta_btn = Button.new()
	_play_cta_btn.custom_minimum_size = Vector2(288.0, 44.0)
	_play_cta_btn.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_play_cta_btn.focus_mode = Control.FOCUS_NONE
	_play_cta_btn.add_theme_font_size_override("font_size", 15)
	_play_cta_btn.add_theme_stylebox_override("normal", _make_cta_style(false))
	_play_cta_btn.add_theme_stylebox_override("hover", _make_cta_style(true))
	_play_cta_btn.add_theme_stylebox_override("pressed", _make_cta_style(false))
	_play_cta_btn.add_theme_color_override("font_color", Color(0.99, 0.96, 0.88, 1.0))
	_play_cta_btn.add_theme_color_override("font_hover_color", Color(1.0, 0.98, 0.92, 1.0))
	_play_cta_btn.pressed.connect(func() -> void:
		start_campaign_requested.emit(_selected_nation, _observe_mode)
	)
	bot_stack.add_child(_play_cta_btn)

	var strip_panel := PanelContainer.new()
	strip_panel.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	var ssb := StyleBoxFlat.new()
	ssb.bg_color = Color(0.055, 0.071, 0.098, 0.90)
	ssb.border_color = Color(0.776, 0.631, 0.357, 0.65)
	ssb.set_border_width_all(1)
	ssb.set_corner_radius_all(4)
	ssb.content_margin_left = 8.0
	ssb.content_margin_right = 8.0
	ssb.content_margin_top = 5.0
	ssb.content_margin_bottom = 5.0
	strip_panel.add_theme_stylebox_override("panel", ssb)
	bot_stack.add_child(strip_panel)

	var strip := HBoxContainer.new()
	strip.add_theme_constant_override("separation", 6)
	strip.alignment = BoxContainer.ALIGNMENT_CENTER
	strip_panel.add_child(strip)

	for i in range(8):
		var nid := i
		var btn := Button.new()
		btn.custom_minimum_size = Vector2(52.0, 42.0)
		btn.expand_icon = true
		btn.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
		btn.focus_mode = Control.FOCUS_NONE
		btn.pressed.connect(func() -> void: select_bloc(nid))
		strip.add_child(btn)
		_strip_buttons.append(btn)

	_hint_lbl = Label.new()
	_hint_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_hint_lbl.add_theme_font_size_override("font_size", 11)
	_hint_lbl.add_theme_color_override("font_color", Color(0.82, 0.85, 0.90, 0.85))
	bot_stack.add_child(_hint_lbl)

	# Bottom-right version/checksum plaque (EU5 Shots 4-9).
	var plaque := PanelContainer.new()
	plaque.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
	plaque.offset_left = -244.0
	plaque.offset_top = -54.0
	plaque.offset_right = -16.0
	plaque.offset_bottom = -14.0
	var psb := StyleBoxFlat.new()
	psb.bg_color = Color(0.055, 0.071, 0.098, 0.84)
	psb.border_color = Color(0.776, 0.631, 0.357, 0.50)
	psb.set_border_width_all(1)
	psb.set_corner_radius_all(3)
	psb.content_margin_left = 10.0
	psb.content_margin_right = 10.0
	psb.content_margin_top = 5.0
	psb.content_margin_bottom = 5.0
	plaque.add_theme_stylebox_override("panel", psb)
	add_child(plaque)

	_version_lbl = Label.new()
	_version_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_version_lbl.add_theme_font_size_override("font_size", 11)
	_version_lbl.add_theme_color_override("font_color", COL_MUTED)
	plaque.add_child(_version_lbl)

func open_selection() -> void:
	_blocs = UiStore.get_scenario_blocs()
	_selected_nation = clampi(_selected_nation, 0, maxi(0, _blocs.size() - 1))
	_observe_mode = false
	if _observe_btn != null:
		_observe_btn.set_pressed_no_signal(false)
	UiStore.set_map_mode(0)
	visible = true
	_refresh_dossier()

func select_bloc(nation_id: int) -> void:
	if _blocs.is_empty():
		_blocs = UiStore.get_scenario_blocs()
	_selected_nation = clampi(nation_id, 0, maxi(0, _blocs.size() - 1))
	if _selected_nation < _blocs.size():
		var cap_loc := int(_blocs[_selected_nation].get("capital_loc", -1))
		if cap_loc >= 0:
			UiStore.select_location(cap_loc)
	_refresh_dossier()

func _pick_random_bloc() -> void:
	if _blocs.size() <= 1:
		return
	var next_id := (_selected_nation + 1 + (Time.get_ticks_msec() % (_blocs.size() - 1))) % _blocs.size()
	select_bloc(next_id)

func _on_map_location_picked(info: Dictionary) -> void:
	if not visible or info.is_empty() or bool(info.get("is_foreign", false)):
		return
	var owner := int(info.get("owner_nation", -1))
	if owner >= 0 and owner < _blocs.size() and owner != _selected_nation:
		_selected_nation = owner
		_refresh_dossier()

func _refresh_cta() -> void:
	if _play_cta_btn == null:
		return
	if _observe_mode:
		_play_cta_btn.text = UiStore.tr_key("setup_play_observer")
	elif _selected_nation < _blocs.size():
		var bname := UiStore.tr_key(str(_blocs[_selected_nation].get("key", "bloc_northeast")))
		_play_cta_btn.text = UiStore.tr_key("setup_play_as_fmt").replace("{bloc}", bname)
	else:
		_play_cta_btn.text = UiStore.tr_key("setup_start")

func _refresh_dossier() -> void:
	_back_btn.text = UiStore.tr_key("setup_back")
	_random_btn.text = UiStore.tr_key("setup_random_bloc")
	_observe_btn.text = UiStore.tr_key("setup_observe_btn")
	_date_lbl.text = UiStore.tr_key("setup_date_banner")
	_pol_btn.text = UiStore.tr_key("ui_mode_political")
	_ter_btn.text = UiStore.tr_key("ui_mode_terrain")
	_lang_btn.text = UiStore.tr_key("ui_lang_btn")
	_hint_lbl.text = UiStore.tr_key("setup_zoom_hint")
	var chk := str(UiStore.top_bar_cache.get("checksum", "--------"))
	if chk.length() > 8:
		chk = chk.substr(0, 8)
	_version_lbl.text = "v0.1.0-mvp  ·  BLAKE3 %s" % chk
	_refresh_cta()

	for i in range(mini(_strip_buttons.size(), _blocs.size())):
		var b: Dictionary = _blocs[i]
		var bkey := str(b.get("key", "bloc_northeast"))
		var btn := _strip_buttons[i]
		btn.icon = EMBLEMS.get(bkey, EMBLEMS["bloc_northeast"])
		btn.tooltip_text = "%d · %s" % [i + 1, UiStore.tr_key(bkey)]
		var sb := StyleBoxFlat.new()
		var active := (i == _selected_nation)
		sb.bg_color = Color(0.22, 0.17, 0.09, 0.96) if active else Color(0.08, 0.10, 0.14, 0.90)
		sb.border_color = COL_BRASS_HI if active else Color(0.27, 0.33, 0.42, 0.65)
		sb.set_border_width_all(2 if active else 1)
		sb.set_corner_radius_all(3)
		btn.add_theme_stylebox_override("normal", sb)
		btn.add_theme_stylebox_override("hover", sb)

	if _selected_nation >= _blocs.size():
		return
	var cur: Dictionary = _blocs[_selected_nation]
	var key := str(cur.get("key", "bloc_northeast"))
	_emblem_rect.texture = EMBLEMS.get(key, EMBLEMS["bloc_northeast"])
	_bloc_name_lbl.text = UiStore.tr_key(key)
	var cap_key := str(cur.get("capital_key", "loc_monterrey"))
	_capital_lbl.text = UiStore.tr_key("setup_capital_fmt").replace("{cap}", UiStore.tr_key(cap_key))
	_briefing_lbl.text = UiStore.tr_key("briefing_" + key)
	_trait_lbl.text = "▲ " + UiStore.tr_key(str(cur.get("trait_key", "trait_northeast")))

	for child in _snap_grid.get_children():
		child.queue_free()
	var pop := int(cur.get("population", 0))
	var pop_str := "%.2fM" % (float(pop) / 1_000_000.0) if pop >= 1_000_000 else "%dK" % (pop / 1000)
	var stats := [
		UiStore.tr_key("setup_states_fmt").replace("{n}", str(int(cur.get("state_count", 0)))),
		UiStore.tr_key("setup_pop_fmt").replace("{pop}", pop_str),
		UiStore.tr_key("setup_mil_fmt").replace("{n}", str(int(cur.get("mil_factories", 0)))),
		UiStore.tr_key("setup_money_fmt").replace("{n}", str(int(cur.get("starting_money", 0)))),
	]
	for s in stats:
		var lbl := Label.new()
		lbl.text = s
		lbl.add_theme_font_size_override("font_size", 12)
		lbl.add_theme_color_override("font_color", COL_TEXT)
		_snap_grid.add_child(lbl)

func _unhandled_key_input(event: InputEvent) -> void:
	if not visible or not (event is InputEventKey) or not event.pressed or event.echo:
		return
	if event.keycode >= KEY_1 and event.keycode <= KEY_8:
		select_bloc(event.keycode - KEY_1)
		get_viewport().set_input_as_handled()
	elif event.keycode == KEY_ENTER or event.keycode == KEY_KP_ENTER:
		start_campaign_requested.emit(_selected_nation, _observe_mode)
		get_viewport().set_input_as_handled()
	elif event.keycode == KEY_ESCAPE:
		back_requested.emit()
		get_viewport().set_input_as_handled()
