extends ColorRect

## Simple Peace Treaty Modal using Brand Kit OrnateModal (SCREEN_BLUEPRINTS.md §6.3, T-19).
## Displays Warscore (0-100%), enemy capitals held, checkable occupied States, Demand Annexation & White Peace.

const ICON_PEACE: Texture2D = preload("res://assets/brand/icons/icon_diplo_peace.png")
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
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)
const COL_DANGER := Color(0.922, 0.424, 0.388, 1.0)

var _defender_id: int = -1
var _selected_states: Dictionary = {}
var _title_lbl: Label = null
var _enemy_lbl: Label = null
var _enemy_emblem: TextureRect = null
var _ws_lbl: Label = null
var _ws_bar: ProgressBar = null
var _cap_lbl: Label = null
var _states_box: VBoxContainer = null
var _annex_btn: Button = null
var _white_btn: Button = null

func _ready() -> void:
	visible = false
	color = Color(0.02, 0.03, 0.05, 0.62)
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build_ui()
	UiStore.peace_modal_requested.connect(open_for_defender)
	UiStore.diplomacy_updated.connect(func(_d: Dictionary, _v: int) -> void:
		if visible:
			_refresh()
	)
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			_refresh()
	)

func _build_ui() -> void:
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)

	var modal := PanelContainer.new()
	modal.theme_type_variation = &"OrnateModal"
	modal.custom_minimum_size = Vector2(500.0, 360.0)
	center.add_child(modal)

	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", 10)
	modal.add_child(root)

	var hdr := HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 8)
	root.add_child(hdr)
	var icon_r := TextureRect.new()
	icon_r.texture = ICON_PEACE
	icon_r.custom_minimum_size = Vector2(24.0, 24.0)
	icon_r.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon_r.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	hdr.add_child(icon_r)
	_title_lbl = Label.new()
	_title_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_title_lbl.add_theme_font_size_override("font_size", 16)
	_title_lbl.add_theme_color_override("font_color", COL_BRASS)
	hdr.add_child(_title_lbl)
	var close_btn := Button.new()
	close_btn.text = "×"
	close_btn.custom_minimum_size = Vector2(28.0, 28.0)
	close_btn.pressed.connect(close_modal)
	hdr.add_child(close_btn)

	root.add_child(HSeparator.new())

	var enemy_row := HBoxContainer.new()
	enemy_row.add_theme_constant_override("separation", 10)
	root.add_child(enemy_row)
	_enemy_emblem = TextureRect.new()
	_enemy_emblem.custom_minimum_size = Vector2(36.0, 36.0)
	_enemy_emblem.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_enemy_emblem.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	enemy_row.add_child(_enemy_emblem)
	var ec := VBoxContainer.new()
	ec.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	enemy_row.add_child(ec)
	_enemy_lbl = Label.new()
	_enemy_lbl.add_theme_font_size_override("font_size", 15)
	_enemy_lbl.add_theme_color_override("font_color", COL_TEXT)
	ec.add_child(_enemy_lbl)
	_ws_lbl = Label.new()
	_ws_lbl.add_theme_font_size_override("font_size", 12)
	_ws_lbl.add_theme_color_override("font_color", COL_MUTED)
	ec.add_child(_ws_lbl)

	_ws_bar = ProgressBar.new()
	_ws_bar.min_value = 0.0
	_ws_bar.max_value = 100.0
	_ws_bar.show_percentage = false
	_ws_bar.custom_minimum_size = Vector2(0.0, 10.0)
	root.add_child(_ws_bar)

	_cap_lbl = Label.new()
	_cap_lbl.add_theme_font_size_override("font_size", 11)
	_cap_lbl.add_theme_color_override("font_color", COL_POS)
	_cap_lbl.visible = false
	root.add_child(_cap_lbl)

	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size = Vector2(0.0, 140.0)
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	root.add_child(scroll)
	_states_box = VBoxContainer.new()
	_states_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_states_box.add_theme_constant_override("separation", 6)
	scroll.add_child(_states_box)

	var btns := HBoxContainer.new()
	btns.add_theme_constant_override("separation", 10)
	root.add_child(btns)
	_annex_btn = Button.new()
	_annex_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_annex_btn.custom_minimum_size = Vector2(0.0, 34.0)
	_annex_btn.pressed.connect(_on_demand_annex)
	btns.add_child(_annex_btn)
	_white_btn = Button.new()
	_white_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_white_btn.custom_minimum_size = Vector2(0.0, 34.0)
	_white_btn.pressed.connect(_on_white_peace)
	btns.add_child(_white_btn)

func open_for_defender(defender_id: int) -> void:
	_defender_id = defender_id
	_selected_states.clear()
	visible = true
	_refresh()

func close_modal() -> void:
	visible = false
	_defender_id = -1
	_selected_states.clear()

func _find_bloc_entry() -> Dictionary:
	var blocs: Array = UiStore.diplomacy_cache.get("blocs", [])
	for item in blocs:
		if item is Dictionary and int(item.get("nation_id", -1)) == _defender_id:
			return item
	return {}

func _refresh() -> void:
	var bloc := _find_bloc_entry()
	if bloc.is_empty() or not bool(bloc.get("at_war", false)):
		close_modal()
		return

	_title_lbl.text = UiStore.tr_key("ui_peace_title")
	var bkey := str(bloc.get("bloc_key", ""))
	_enemy_lbl.text = UiStore.tr_key(bkey)
	if EMBLEMS.has(bkey):
		_enemy_emblem.texture = EMBLEMS[bkey]

	var ws_bp: int = int(bloc.get("warscore_bp", 0))
	var ws_pct: int = ws_bp / 100
	var held: int = int(bloc.get("enemy_capitals_held", 0))
	var total: int = int(bloc.get("enemy_capitals_total", 0))
	var can_cap: bool = bool(bloc.get("can_capitulate", false))
	_ws_lbl.text = UiStore.tr_key("ui_peace_warscore_fmt").format({
		"ws": str(ws_pct),
		"held": str(held),
		"total": str(total),
	})
	_ws_bar.value = float(ws_pct)
	_cap_lbl.visible = can_cap
	_cap_lbl.text = UiStore.tr_key("ui_peace_capitulate_ready")

	for child in _states_box.get_children():
		child.queue_free()

	var occupied: Array = bloc.get("occupied_states", [])
	if occupied.is_empty():
		var empty_lbl := Label.new()
		empty_lbl.text = UiStore.tr_key("ui_peace_no_occupied")
		empty_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		empty_lbl.add_theme_color_override("font_color", COL_MUTED)
		_states_box.add_child(empty_lbl)
	else:
		if _selected_states.is_empty():
			for st in occupied:
				if st is Dictionary:
					_selected_states[int(st.get("state_id", -1))] = true
		for st in occupied:
			if not (st is Dictionary):
				continue
			var sid: int = int(st.get("state_id", -1))
			var skey := str(st.get("state_key", ""))
			var cost_pct: int = int(st.get("warscore_cost_bp", 0)) / 100
			var row := HBoxContainer.new()
			_states_box.add_child(row)
			var cb := CheckBox.new()
			cb.text = UiStore.tr_key(skey)
			cb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			cb.button_pressed = bool(_selected_states.get(sid, false))
			var cap_sid := sid
			cb.toggled.connect(func(on: bool) -> void:
				_selected_states[cap_sid] = on
				_update_buttons(ws_bp, can_cap, occupied)
			)
			row.add_child(cb)
			var cost_lbl := Label.new()
			cost_lbl.text = UiStore.tr_key("ui_peace_cost_fmt").format({"cost": str(cost_pct)})
			cost_lbl.add_theme_color_override("font_color", COL_BRASS)
			row.add_child(cost_lbl)

	_annex_btn.text = UiStore.tr_key("ui_peace_annex_btn")
	_white_btn.text = UiStore.tr_key("ui_peace_white_btn")
	_update_buttons(ws_bp, can_cap, occupied)

func _update_buttons(ws_bp: int, can_cap: bool, occupied: Array) -> void:
	var cost_sum: int = 0
	var count: int = 0
	for st in occupied:
		if st is Dictionary:
			var sid: int = int(st.get("state_id", -1))
			if bool(_selected_states.get(sid, false)):
				count += 1
				cost_sum += int(st.get("warscore_cost_bp", 0))
	_annex_btn.disabled = (count == 0) or (not can_cap and cost_sum > ws_bp)

func _on_demand_annex() -> void:
	var ids := PackedInt32Array()
	for sid_var in _selected_states.keys():
		if bool(_selected_states[sid_var]):
			ids.append(int(sid_var))
	if ids.size() > 0:
		UiStore.offer_peace(_defender_id, ids)
		close_modal()

func _on_white_peace() -> void:
	UiStore.offer_peace(_defender_id, PackedInt32Array())
	close_modal()
