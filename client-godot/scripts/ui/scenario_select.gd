extends Control

## 8-Bloc Scenario Selection Screen (SCREEN_BLUEPRINTS.md §3, T-22).
## Live interactive Mexico map occupies left ~70%; right 440px Bloc Dossier Card updates on
## map click or bottom 8-emblem quick strip (`1-8` shortcuts). Zero hardcoded bloc data.

signal back_requested
signal start_campaign_requested(nation_id: int, observe_mode: bool)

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
const COL_VOID := Color(0.051, 0.067, 0.090, 1.0)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)

var _blocs: Array = []
var _selected_nation: int = 0
var _back_btn: Button = null
var _title_lbl: Label = null
var _pol_btn: Button = null
var _ter_btn: Button = null
var _emblem_rect: TextureRect = null
var _bloc_name_lbl: Label = null
var _capital_lbl: Label = null
var _trait_hdr: Label = null
var _trait_lbl: Label = null
var _snap_hdr: Label = null
var _snap_grid: GridContainer = null
var _rules_hdr: Label = null
var _obs_check: CheckBox = null
var _start_btn: Button = null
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

func _make_brass_style(hover: bool) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = COL_BRASS_HI if hover else COL_BRASS
	sb.border_color = Color(0.98, 0.86, 0.58, 1.0) if hover else COL_BRASS_HI
	sb.set_border_width_all(1)
	sb.set_corner_radius_all(3)
	sb.content_margin_left = 14.0
	sb.content_margin_right = 14.0
	sb.content_margin_top = 10.0
	sb.content_margin_bottom = 10.0
	return sb

func _build_ui() -> void:
	# Top header bar (`48 px`).
	var top_bar := PanelContainer.new()
	top_bar.set_anchors_preset(Control.PRESET_TOP_WIDE)
	top_bar.offset_bottom = 48.0
	add_child(top_bar)

	var top_row := HBoxContainer.new()
	top_row.add_theme_constant_override("separation", 12)
	top_bar.add_child(top_row)

	_back_btn = Button.new()
	_back_btn.custom_minimum_size = Vector2(108.0, 32.0)
	_back_btn.focus_mode = Control.FOCUS_NONE
	_back_btn.pressed.connect(func() -> void: back_requested.emit())
	top_row.add_child(_back_btn)

	_title_lbl = Label.new()
	_title_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_title_lbl.add_theme_font_size_override("font_size", 15)
	_title_lbl.add_theme_color_override("font_color", COL_BRASS)
	top_row.add_child(_title_lbl)

	_pol_btn = Button.new()
	_pol_btn.custom_minimum_size = Vector2(106.0, 30.0)
	_pol_btn.focus_mode = Control.FOCUS_NONE
	_pol_btn.pressed.connect(func() -> void: UiStore.set_map_mode(0))
	top_row.add_child(_pol_btn)

	_ter_btn = Button.new()
	_ter_btn.custom_minimum_size = Vector2(106.0, 30.0)
	_ter_btn.focus_mode = Control.FOCUS_NONE
	_ter_btn.pressed.connect(func() -> void: UiStore.set_map_mode(1))
	top_row.add_child(_ter_btn)

	# Right Bloc Dossier Card (`440 px` wide, docked right below top bar).
	var dossier := PanelContainer.new()
	dossier.set_anchors_preset(Control.PRESET_RIGHT_WIDE)
	dossier.offset_left = -456.0
	dossier.offset_top = 62.0
	dossier.offset_right = -16.0
	dossier.offset_bottom = -20.0
	add_child(dossier)

	var dv := VBoxContainer.new()
	dv.add_theme_constant_override("separation", 12)
	dossier.add_child(dv)

	var hdr := HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 14)
	dv.add_child(hdr)

	_emblem_rect = TextureRect.new()
	_emblem_rect.custom_minimum_size = Vector2(88.0, 88.0)
	_emblem_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_emblem_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	hdr.add_child(_emblem_rect)

	var title_box := VBoxContainer.new()
	title_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title_box.alignment = BoxContainer.ALIGNMENT_CENTER
	title_box.add_theme_constant_override("separation", 4)
	hdr.add_child(title_box)

	_bloc_name_lbl = Label.new()
	_bloc_name_lbl.add_theme_font_size_override("font_size", 20)
	_bloc_name_lbl.add_theme_color_override("font_color", COL_TEXT)
	_bloc_name_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	title_box.add_child(_bloc_name_lbl)

	_capital_lbl = Label.new()
	_capital_lbl.add_theme_font_size_override("font_size", 13)
	_capital_lbl.add_theme_color_override("font_color", COL_BRASS)
	title_box.add_child(_capital_lbl)

	dv.add_child(HSeparator.new())

	_trait_hdr = Label.new()
	_trait_hdr.add_theme_font_size_override("font_size", 11)
	_trait_hdr.add_theme_color_override("font_color", COL_MUTED)
	dv.add_child(_trait_hdr)

	var trait_card := PanelContainer.new()
	var tsb := StyleBoxFlat.new()
	tsb.bg_color = Color(0.082, 0.125, 0.118, 0.85)
	tsb.border_color = Color(0.239, 0.722, 0.478, 0.65)
	tsb.set_border_width_all(1)
	tsb.set_corner_radius_all(3)
	tsb.set_content_margin_all(10.0)
	trait_card.add_theme_stylebox_override("panel", tsb)
	dv.add_child(trait_card)

	_trait_lbl = Label.new()
	_trait_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_trait_lbl.add_theme_font_size_override("font_size", 13)
	_trait_lbl.add_theme_color_override("font_color", COL_POS)
	trait_card.add_child(_trait_lbl)

	_snap_hdr = Label.new()
	_snap_hdr.add_theme_font_size_override("font_size", 11)
	_snap_hdr.add_theme_color_override("font_color", COL_MUTED)
	dv.add_child(_snap_hdr)

	_snap_grid = GridContainer.new()
	_snap_grid.columns = 2
	_snap_grid.add_theme_constant_override("h_separation", 12)
	_snap_grid.add_theme_constant_override("v_separation", 6)
	dv.add_child(_snap_grid)

	dv.add_child(HSeparator.new())

	_rules_hdr = Label.new()
	_rules_hdr.add_theme_font_size_override("font_size", 11)
	_rules_hdr.add_theme_color_override("font_color", COL_MUTED)
	dv.add_child(_rules_hdr)

	_obs_check = CheckBox.new()
	_obs_check.focus_mode = Control.FOCUS_NONE
	_obs_check.toggled.connect(func(_on: bool) -> void: _refresh_start_cta())
	dv.add_child(_obs_check)

	var spacer := Control.new()
	spacer.size_flags_vertical = Control.SIZE_EXPAND_FILL
	dv.add_child(spacer)

	_start_btn = Button.new()
	_start_btn.custom_minimum_size = Vector2(0.0, 46.0)
	_start_btn.focus_mode = Control.FOCUS_NONE
	_start_btn.add_theme_font_size_override("font_size", 15)
	_start_btn.add_theme_stylebox_override("normal", _make_brass_style(false))
	_start_btn.add_theme_stylebox_override("hover", _make_brass_style(true))
	_start_btn.add_theme_stylebox_override("pressed", _make_brass_style(false))
	_start_btn.add_theme_color_override("font_color", COL_VOID)
	_start_btn.add_theme_color_override("font_hover_color", COL_VOID)
	_start_btn.add_theme_color_override("font_pressed_color", COL_VOID)
	_start_btn.pressed.connect(func() -> void:
		start_campaign_requested.emit(_selected_nation, _obs_check.button_pressed)
	)
	dv.add_child(_start_btn)

	# Bottom-left 8-Bloc Quick Strip (`[1]..[8]`).
	var strip_panel := PanelContainer.new()
	strip_panel.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	strip_panel.offset_left = 20.0
	strip_panel.offset_top = -88.0
	strip_panel.offset_right = 660.0
	strip_panel.offset_bottom = -20.0
	add_child(strip_panel)

	var strip := HBoxContainer.new()
	strip.add_theme_constant_override("separation", 8)
	strip.alignment = BoxContainer.ALIGNMENT_CENTER
	strip_panel.add_child(strip)

	for i in range(8):
		var nid := i
		var btn := Button.new()
		btn.custom_minimum_size = Vector2(68.0, 52.0)
		btn.expand_icon = true
		btn.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
		btn.focus_mode = Control.FOCUS_NONE
		btn.pressed.connect(func() -> void: select_bloc(nid))
		strip.add_child(btn)
		_strip_buttons.append(btn)

func open_selection() -> void:
	_blocs = UiStore.get_scenario_blocs()
	_selected_nation = clampi(_selected_nation, 0, maxi(0, _blocs.size() - 1))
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

func _on_map_location_picked(info: Dictionary) -> void:
	if not visible or info.is_empty() or bool(info.get("is_foreign", false)):
		return
	var owner := int(info.get("owner_nation", -1))
	if owner >= 0 and owner < _blocs.size() and owner != _selected_nation:
		_selected_nation = owner
		_refresh_dossier()

func _refresh_start_cta() -> void:
	if _start_btn == null:
		return
	_start_btn.text = UiStore.tr_key("setup_start_observer" if _obs_check.button_pressed else "setup_start")

func _refresh_dossier() -> void:
	_back_btn.text = UiStore.tr_key("setup_back")
	_title_lbl.text = UiStore.tr_key("setup_scenario_title")
	_pol_btn.text = UiStore.tr_key("ui_mode_political")
	_ter_btn.text = UiStore.tr_key("ui_mode_terrain")
	_trait_hdr.text = UiStore.tr_key("setup_trait_header")
	_snap_hdr.text = UiStore.tr_key("setup_snapshot_header")
	_rules_hdr.text = UiStore.tr_key("setup_rules_header")
	_obs_check.text = UiStore.tr_key("setup_observer")
	_refresh_start_cta()

	for i in range(mini(_strip_buttons.size(), _blocs.size())):
		var b: Dictionary = _blocs[i]
		var bkey := str(b.get("key", "bloc_northeast"))
		var btn := _strip_buttons[i]
		btn.icon = EMBLEMS.get(bkey, EMBLEMS["bloc_northeast"])
		btn.tooltip_text = "%d · %s" % [i + 1, UiStore.tr_key(bkey)]
		var sb := StyleBoxFlat.new()
		var active := (i == _selected_nation)
		sb.bg_color = Color(0.18, 0.15, 0.09, 0.95) if active else Color(0.09, 0.11, 0.15, 0.90)
		sb.border_color = COL_BRASS_HI if active else Color(0.27, 0.33, 0.42, 0.7)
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
	_trait_lbl.text = "▲ " + UiStore.tr_key(str(cur.get("trait_key", "trait_northeast")))

	for child in _snap_grid.get_children():
		child.queue_free()
	var pop := int(cur.get("population", 0))
	var pop_str := "%.2fM" % (float(pop) / 1_000_000.0) if pop >= 1_000_000 else "%dK" % (pop / 1000)
	var stats := [
		UiStore.tr_key("setup_states_fmt").replace("{n}", str(int(cur.get("state_count", 0)))),
		UiStore.tr_key("setup_locs_fmt").replace("{n}", str(int(cur.get("location_count", 0)))),
		UiStore.tr_key("setup_pop_fmt").replace("{pop}", pop_str),
		UiStore.tr_key("setup_mil_fmt").replace("{n}", str(int(cur.get("mil_factories", 0)))),
		UiStore.tr_key("setup_money_fmt").replace("{n}", str(int(cur.get("starting_money", 0)))),
	]
	for s in stats:
		var lbl := Label.new()
		lbl.text = s
		lbl.add_theme_font_size_override("font_size", 13)
		lbl.add_theme_color_override("font_color", COL_TEXT)
		_snap_grid.add_child(lbl)

func _unhandled_key_input(event: InputEvent) -> void:
	if not visible or not (event is InputEventKey) or not event.pressed or event.echo:
		return
	if event.keycode >= KEY_1 and event.keycode <= KEY_8:
		select_bloc(event.keycode - KEY_1)
		get_viewport().set_input_as_handled()
	elif event.keycode == KEY_ENTER or event.keycode == KEY_KP_ENTER:
		start_campaign_requested.emit(_selected_nation, _obs_check.button_pressed)
		get_viewport().set_input_as_handled()
	elif event.keycode == KEY_ESCAPE:
		back_requested.emit()
		get_viewport().set_input_as_handled()
