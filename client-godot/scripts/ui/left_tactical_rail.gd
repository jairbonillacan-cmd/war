extends Control

## Left 4-Tab Tactical Icon Rail (56 px, Q/W/E/R) + Single Primary Left-Panel Drawer (420 px max).
## Enforces ADR-011 (>= 65% map viewport visible, <= 3 clicks, max 1 left drawer open at a time)
## and matches docs/brand/SCREEN_BLUEPRINTS.md §6.

const CountryPanelScript = preload("res://scripts/ui/country_panel.gd")
const WeaponsTechScript = preload("res://scripts/ui/weapons_tech_panel.gd")
const DiplomacyPanelScript = preload("res://scripts/ui/diplomacy_panel.gd")
const ArmyPanelScript = preload("res://scripts/ui/army_panel.gd")

const ICON_COUNTRY: Texture2D = preload("res://assets/brand/icons/icon_country_laws.png")
const ICON_WEAPONS: Texture2D = preload("res://assets/brand/icons/icon_mil_factory.png")
const ICON_DIPLO: Texture2D = preload("res://assets/brand/icons/icon_diplo_peace.png")
const ICON_ARMY: Texture2D = preload("res://assets/brand/icons/icon_infantry.png")

const RAIL_WIDTH: float = 56.0
const DRAWER_WIDTH: float = 420.0
const TOP_BAR_H: float = 44.0

const COL_BG := Color(0.082, 0.102, 0.133, 0.95)
const COL_BORDER := Color(0.220, 0.270, 0.340, 0.92)
const COL_BRASS := Color(0.851, 0.608, 0.220, 0.96)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)

const TAB_KEYS := ["ui_tab_country", "ui_tab_weapons_tech", "ui_tab_diplomacy", "ui_tab_army"]

@export var camera_path: NodePath

var _cam: Camera3D = null
var _active_tab: int = -1
var _rail_btns: Array[Button] = []
var _drawer: PanelContainer = null
var _drawer_title: Label = null
var _tab_views: Array[Control] = []
var _country_view: Control = null
var _weapons_tech_view: Control = null
var _diplomacy_view: Control = null
var _army_view: Control = null

func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	if not camera_path.is_empty():
		_cam = get_node_or_null(camera_path) as Camera3D
	_build_rail()
	_build_drawer()
	UiStore.language_changed.connect(_on_language_changed)
	_refresh_labels()

func _build_rail() -> void:
	var rail := PanelContainer.new()
	rail.anchor_top = 0.0
	rail.anchor_bottom = 1.0
	rail.offset_left = 0.0
	rail.offset_top = TOP_BAR_H
	rail.offset_right = RAIL_WIDTH
	rail.offset_bottom = 0.0
	rail.mouse_filter = Control.MOUSE_FILTER_STOP
	rail.mouse_force_pass_scroll_events = false
	var st := StyleBoxFlat.new()
	st.bg_color = COL_BG
	st.border_width_right = 1
	st.border_color = COL_BORDER
	st.content_margin_left = 6.0
	st.content_margin_right = 6.0
	st.content_margin_top = 10.0
	st.content_margin_bottom = 10.0
	rail.add_theme_stylebox_override("panel", st)
	add_child(rail)

	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 8)
	rail.add_child(col)

	var icons := [ICON_COUNTRY, ICON_WEAPONS, ICON_DIPLO, ICON_ARMY]
	for i in range(4):
		var btn := Button.new()
		btn.toggle_mode = true
		btn.custom_minimum_size = Vector2(44.0, 44.0)
		btn.icon = icons[i]
		btn.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
		btn.expand_icon = true
		var idx := i
		btn.pressed.connect(func() -> void: toggle_tab(idx))
		col.add_child(btn)
		_rail_btns.append(btn)

func _build_drawer() -> void:
	_drawer = PanelContainer.new()
	_drawer.visible = false
	_drawer.anchor_top = 0.0
	_drawer.anchor_bottom = 1.0
	_drawer.offset_left = RAIL_WIDTH
	_drawer.offset_top = TOP_BAR_H
	_drawer.offset_right = RAIL_WIDTH + DRAWER_WIDTH
	_drawer.offset_bottom = -28.0
	_drawer.mouse_filter = Control.MOUSE_FILTER_STOP
	_drawer.mouse_force_pass_scroll_events = false

	var st := StyleBoxFlat.new()
	st.bg_color = COL_BG
	st.border_width_right = 1
	st.border_width_bottom = 1
	st.border_color = COL_BRASS
	st.content_margin_left = 12.0
	st.content_margin_right = 12.0
	st.content_margin_top = 10.0
	st.content_margin_bottom = 10.0
	_drawer.add_theme_stylebox_override("panel", st)
	add_child(_drawer)

	var root_box := VBoxContainer.new()
	root_box.add_theme_constant_override("separation", 8)
	_drawer.add_child(root_box)

	var hdr := HBoxContainer.new()
	root_box.add_child(hdr)
	_drawer_title = Label.new()
	_drawer_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_drawer_title.add_theme_font_size_override("font_size", 15)
	_drawer_title.add_theme_color_override("font_color", COL_BRASS)
	hdr.add_child(_drawer_title)

	var close_btn := Button.new()
	close_btn.text = "×"
	close_btn.custom_minimum_size = Vector2(26.0, 26.0)
	close_btn.pressed.connect(close_drawer)
	hdr.add_child(close_btn)

	root_box.add_child(HSeparator.new())

	# Tab 0 (Country & Laws — T-18)
	_country_view = CountryPanelScript.new()
	_country_view.visible = false
	_country_view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	root_box.add_child(_country_view)

	# Tab 1 (Weapons & Tech — T-16 / T-17)
	_weapons_tech_view = WeaponsTechScript.new()
	_weapons_tech_view.visible = false
	_weapons_tech_view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	root_box.add_child(_weapons_tech_view)

	# Tab 2 (Diplomacy & Market — T-19)
	_diplomacy_view = DiplomacyPanelScript.new()
	_diplomacy_view.visible = false
	_diplomacy_view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	root_box.add_child(_diplomacy_view)

	# Tab 3 (Army — T-17)
	_army_view = ArmyPanelScript.new()
	_army_view.set("camera_ref", _cam)
	_army_view.visible = false
	_army_view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	root_box.add_child(_army_view)

	_tab_views = [_country_view, _weapons_tech_view, _diplomacy_view, _army_view]

func toggle_tab(tab_idx: int) -> void:
	if _active_tab == tab_idx:
		close_drawer()
	else:
		open_tab(tab_idx)

func open_tab(tab_idx: int) -> void:
	_active_tab = clampi(tab_idx, 0, 3)
	for i in range(4):
		_rail_btns[i].set_pressed_no_signal(i == _active_tab)
		_tab_views[i].visible = (i == _active_tab)
	_drawer.visible = true
	_refresh_labels()
	if _active_tab == 0 and _country_view.has_method("_refresh"):
		_country_view.call("_refresh")
	elif _active_tab == 1 and _weapons_tech_view.has_method("_refresh"):
		_weapons_tech_view.call("_refresh")
	elif _active_tab == 2 and _diplomacy_view.has_method("_refresh"):
		_diplomacy_view.call("_refresh")
	elif _active_tab == 3 and _army_view.has_method("_refresh"):
		_army_view.call("_refresh")
	UiStore.set_drawer_open(true)

func close_drawer() -> void:
	_active_tab = -1
	for i in range(4):
		_rail_btns[i].set_pressed_no_signal(false)
		_tab_views[i].visible = false
	_drawer.visible = false
	UiStore.set_drawer_open(false)

func get_weapons_tech_view() -> Control:
	return _weapons_tech_view

func get_diplomacy_view() -> Control:
	return _diplomacy_view

func _on_language_changed(_lang: String) -> void:
	_refresh_labels()

func _refresh_labels() -> void:
	for i in range(4):
		_rail_btns[i].tooltip_text = UiStore.tr_key(TAB_KEYS[i])
	if _active_tab >= 0:
		_drawer_title.text = UiStore.tr_key(TAB_KEYS[_active_tab]).to_upper()

func _unhandled_key_input(event: InputEvent) -> void:
	if not (event is InputEventKey):
		return
	var ke := event as InputEventKey
	if not ke.pressed or ke.echo or ke.ctrl_pressed or ke.alt_pressed:
		return
	# Never steal keys while user types in a LineEdit (Weapon Designer model name / F1 Console).
	var focused := get_viewport().gui_get_focus_owner()
	if focused is LineEdit or focused is TextEdit:
		return
	match ke.keycode:
		KEY_Q, KEY_F2:
			toggle_tab(0)
			get_viewport().set_input_as_handled()
		KEY_T, KEY_F3:
			toggle_tab(1)
			get_viewport().set_input_as_handled()
		KEY_E, KEY_F4:
			toggle_tab(2)
			get_viewport().set_input_as_handled()
		KEY_R, KEY_F5:
			toggle_tab(3)
			get_viewport().set_input_as_handled()
		KEY_ESCAPE:
			if _active_tab >= 0:
				close_drawer()
				get_viewport().set_input_as_handled()
