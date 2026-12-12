extends VBoxContainer

## Tab 1 — Country & Laws Drawer (Q) strictly matching SCREEN_BLUEPRINTS.md §6.1.
## Shows Regional Bloc emblem & monthly net economy, 3 One-Click Laws (50 PP),
## 4-Building Construction Queue, and Owned States list (Control < 100% pinned top).

const ICON_LAWS: Texture2D = preload("res://assets/brand/icons/icon_country_laws.png")
const ICON_CIV: Texture2D = preload("res://assets/brand/icons/icon_civ_factory.png")
const ICON_MIL: Texture2D = preload("res://assets/brand/icons/icon_mil_factory.png")
const ICON_INFRA: Texture2D = preload("res://assets/brand/icons/icon_infrastructure_rail.png")
const ICON_FORT: Texture2D = preload("res://assets/brand/icons/icon_fortification.png")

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

const COL_ELEV := Color(0.106, 0.133, 0.176, 0.96)
const COL_BORDER := Color(0.270, 0.330, 0.420, 0.90)
const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)
const COL_WARN := Color(0.898, 0.663, 0.231, 1.0)
const COL_TROUGH := Color(0.048, 0.062, 0.088, 0.98)

var _country: Dictionary = {}
var _target_state_id: int = 0

var _emblem: TextureRect = null
var _bloc_lbl: Label = null
var _trait_lbl: Label = null
var _net_lbl: Label = null
var _laws_hdr: Label = null
var _law_cat_lbls: Array[Label] = []
var _law_btns: Array = [] # 3 x 3
var _bld_hdr: Label = null
var _bld_btns: Array[Button] = []
var _queue_box: VBoxContainer = null
var _states_hdr: Label = null
var _states_box: VBoxContainer = null

func _ready() -> void:
	add_theme_constant_override("separation", 8)
	_build_ui()
	UiStore.country_updated.connect(_on_country_updated)
	UiStore.language_changed.connect(_on_language_changed)
	if not UiStore.country_cache.is_empty():
		_country = UiStore.country_cache
	_refresh()

func _card_style() -> StyleBoxFlat:
	var st := StyleBoxFlat.new()
	st.bg_color = COL_ELEV
	st.set_border_width_all(1)
	st.border_color = COL_BORDER
	st.set_corner_radius_all(4)
	st.content_margin_left = 10.0
	st.content_margin_right = 10.0
	st.content_margin_top = 8.0
	st.content_margin_bottom = 8.0
	return st

func _build_ui() -> void:
	# 1. Bloc Identity & Monthly Economy Summary Card
	var h_card := PanelContainer.new()
	h_card.add_theme_stylebox_override("panel", _card_style())
	add_child(h_card)
	var h_row := HBoxContainer.new()
	h_row.add_theme_constant_override("separation", 10)
	h_card.add_child(h_row)
	_emblem = TextureRect.new()
	_emblem.custom_minimum_size = Vector2(44.0, 44.0)
	_emblem.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_emblem.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	h_row.add_child(_emblem)
	var h_col := VBoxContainer.new()
	h_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	h_col.add_theme_constant_override("separation", 2)
	h_row.add_child(h_col)
	_bloc_lbl = Label.new()
	_bloc_lbl.add_theme_font_size_override("font_size", 14)
	_bloc_lbl.add_theme_color_override("font_color", COL_TEXT)
	h_col.add_child(_bloc_lbl)
	_trait_lbl = Label.new()
	_trait_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_trait_lbl.add_theme_font_size_override("font_size", 11)
	_trait_lbl.add_theme_color_override("font_color", COL_BRASS)
	h_col.add_child(_trait_lbl)
	_net_lbl = Label.new()
	_net_lbl.theme_type_variation = &"TelemetryLabel"
	_net_lbl.add_theme_font_size_override("font_size", 11)
	_net_lbl.add_theme_color_override("font_color", COL_POS)
	h_col.add_child(_net_lbl)

	# 2. National Laws Card (3 categories x 3 tiers, 50 PP each)
	var l_card := PanelContainer.new()
	l_card.add_theme_stylebox_override("panel", _card_style())
	add_child(l_card)
	var l_box := VBoxContainer.new()
	l_box.add_theme_constant_override("separation", 5)
	l_card.add_child(l_box)
	var l_hdr_row := HBoxContainer.new()
	l_hdr_row.add_theme_constant_override("separation", 6)
	l_box.add_child(l_hdr_row)
	var l_ico := TextureRect.new()
	l_ico.texture = ICON_LAWS
	l_ico.custom_minimum_size = Vector2(16.0, 16.0)
	l_ico.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	l_ico.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	l_hdr_row.add_child(l_ico)
	_laws_hdr = Label.new()
	_laws_hdr.add_theme_font_size_override("font_size", 11)
	_laws_hdr.add_theme_color_override("font_color", COL_BRASS)
	l_hdr_row.add_child(_laws_hdr)

	for cat in range(3):
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 4)
		l_box.add_child(row)
		var clbl := Label.new()
		clbl.custom_minimum_size = Vector2(78.0, 0.0)
		clbl.add_theme_font_size_override("font_size", 11)
		clbl.add_theme_color_override("font_color", COL_MUTED)
		row.add_child(clbl)
		_law_cat_lbls.append(clbl)

		var row_btns: Array[Button] = []
		for tier in range(3):
			var btn := Button.new()
			btn.toggle_mode = true
			btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			btn.custom_minimum_size = Vector2(0.0, 24.0)
			btn.add_theme_font_size_override("font_size", 11)
			var c_idx := cat
			var t_idx := tier
			btn.pressed.connect(func() -> void: UiStore.set_law(c_idx, t_idx))
			row.add_child(btn)
			row_btns.append(btn)
		_law_btns.append(row_btns)

	# 3. Construction Queue Card (4 Buildings)
	var b_card := PanelContainer.new()
	b_card.add_theme_stylebox_override("panel", _card_style())
	add_child(b_card)
	var b_box := VBoxContainer.new()
	b_box.add_theme_constant_override("separation", 6)
	b_card.add_child(b_box)
	_bld_hdr = Label.new()
	_bld_hdr.add_theme_font_size_override("font_size", 11)
	_bld_hdr.add_theme_color_override("font_color", COL_BRASS)
	b_box.add_child(_bld_hdr)

	var b_grid := GridContainer.new()
	b_grid.columns = 2
	b_grid.add_theme_constant_override("h_separation", 6)
	b_grid.add_theme_constant_override("v_separation", 5)
	b_box.add_child(b_grid)
	var b_icons := [ICON_CIV, ICON_MIL, ICON_INFRA, ICON_FORT]
	for i in range(4):
		var btn := Button.new()
		btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		btn.custom_minimum_size = Vector2(0.0, 28.0)
		btn.icon = b_icons[i]
		btn.expand_icon = true
		btn.add_theme_font_size_override("font_size", 11)
		var b_idx := i
		btn.pressed.connect(func() -> void: UiStore.queue_building(_target_state_id, b_idx))
		b_grid.add_child(btn)
		_bld_btns.append(btn)

	_queue_box = VBoxContainer.new()
	_queue_box.add_theme_constant_override("separation", 4)
	b_box.add_child(_queue_box)

	# 4. Owned States & Territorial Control Card
	var s_card := PanelContainer.new()
	s_card.size_flags_vertical = Control.SIZE_EXPAND_FILL
	s_card.add_theme_stylebox_override("panel", _card_style())
	add_child(s_card)
	var s_box := VBoxContainer.new()
	s_box.add_theme_constant_override("separation", 5)
	s_card.add_child(s_box)
	_states_hdr = Label.new()
	_states_hdr.add_theme_font_size_override("font_size", 11)
	_states_hdr.add_theme_color_override("font_color", COL_BRASS)
	s_box.add_child(_states_hdr)

	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	s_box.add_child(scroll)
	_states_box = VBoxContainer.new()
	_states_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_states_box.add_theme_constant_override("separation", 4)
	scroll.add_child(_states_box)

func _on_country_updated(data: Dictionary, _ver: int) -> void:
	_country = data
	if visible:
		_refresh()

func _on_language_changed(_lang: String) -> void:
	_refresh()

func _refresh() -> void:
	var bloc_key: String = str(_country.get("bloc_key", "bloc_northeast"))
	_emblem.texture = EMBLEMS.get(bloc_key, EMBLEMS["bloc_northeast"])
	_bloc_lbl.text = UiStore.tr_key(bloc_key)
	_trait_lbl.text = UiStore.tr_key(str(_country.get("trait_key", "trait_northeast")))
	_net_lbl.text = UiStore.tr_key("ui_country_monthly_fmt") \
		.replace("{money}", str(int(_country.get("monthly_money_net", 0)))) \
		.replace("{mat}", str(int(_country.get("monthly_material_net", 0)))) \
		.replace("{mp}", str(int(_country.get("monthly_manpower_net", 0))))

	_laws_hdr.text = UiStore.tr_key("ui_country_laws_title")
	var cat_keys := ["ui_law_taxes", "ui_law_conscription", "ui_law_economy"]
	var tier_keys := [
		["ui_law_tax_0", "ui_law_tax_1", "ui_law_tax_2"],
		["ui_law_con_0", "ui_law_con_1", "ui_law_con_2"],
		["ui_law_econ_0", "ui_law_econ_1", "ui_law_econ_2"],
	]
	var active_tiers := [
		int(_country.get("tax_law", 1)),
		int(_country.get("conscription_law", 1)),
		int(_country.get("economy_law", 1)),
	]
	for cat in range(3):
		_law_cat_lbls[cat].text = UiStore.tr_key(cat_keys[cat])
		var row_btns: Array[Button] = _law_btns[cat]
		for tier in range(3):
			row_btns[tier].text = UiStore.tr_key(tier_keys[cat][tier])
			row_btns[tier].set_pressed_no_signal(tier == active_tiers[cat])

	_bld_hdr.text = UiStore.tr_key("ui_country_queue_title")
	var bkeys := ["ui_bld_civ", "ui_bld_mil", "ui_bld_infra", "ui_bld_fort"]
	for i in range(4):
		_bld_btns[i].text = UiStore.tr_key(bkeys[i])

	for ch in _queue_box.get_children():
		ch.queue_free()
	var queue: Array = _country.get("queue", [])
	if queue.is_empty():
		var empty_lbl := Label.new()
		empty_lbl.text = UiStore.tr_key("ui_country_queue_empty")
		empty_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		empty_lbl.add_theme_font_size_override("font_size", 11)
		empty_lbl.add_theme_color_override("font_color", COL_MUTED)
		_queue_box.add_child(empty_lbl)
	else:
		for raw_q in queue:
			if not (raw_q is Dictionary):
				continue
			var q: Dictionary = raw_q
			var qrow := VBoxContainer.new()
			qrow.add_theme_constant_override("separation", 2)
			_queue_box.add_child(qrow)
			var top := HBoxContainer.new()
			qrow.add_child(top)
			var qlbl := Label.new()
			qlbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			var b_idx: int = clampi(int(q.get("building", 0)), 0, 3)
			qlbl.text = "%s · %s" % [UiStore.tr_key(str(q.get("state_key", ""))), UiStore.tr_key(bkeys[b_idx])]
			qlbl.add_theme_font_size_override("font_size", 11)
			qlbl.add_theme_color_override("font_color", COL_TEXT)
			top.add_child(qlbl)
			var d_lbl := Label.new()
			d_lbl.theme_type_variation = &"TelemetryLabel"
			d_lbl.text = "%d%% · %dd" % [int(q.get("progress_bp", 0)) / 100, int(q.get("days_remaining", 0))]
			d_lbl.add_theme_font_size_override("font_size", 11)
			d_lbl.add_theme_color_override("font_color", COL_POS)
			top.add_child(d_lbl)
			var bar := ProgressBar.new()
			bar.custom_minimum_size = Vector2(0.0, 4.0)
			bar.max_value = 100.0
			bar.value = float(int(q.get("progress_bp", 0))) / 100.0
			bar.show_percentage = false
			var bg := StyleBoxFlat.new()
			bg.bg_color = COL_TROUGH
			var fill := StyleBoxFlat.new()
			fill.bg_color = COL_POS
			bar.add_theme_stylebox_override("background", bg)
			bar.add_theme_stylebox_override("fill", fill)
			qrow.add_child(bar)

	_states_hdr.text = UiStore.tr_key("ui_country_control_title")
	for ch in _states_box.get_children():
		ch.queue_free()
	var states: Array = _country.get("states", [])
	if not states.is_empty():
		var valid_target := false
		for raw_s in states:
			if raw_s is Dictionary and int((raw_s as Dictionary).get("state_id", -1)) == _target_state_id:
				valid_target = true
				break
		if not valid_target and states[0] is Dictionary:
			_target_state_id = int((states[0] as Dictionary).get("state_id", 0))

	for raw_s in states:
		if not (raw_s is Dictionary):
			continue
		var s: Dictionary = raw_s
		var sid: int = int(s.get("state_id", 0))
		var is_sel: bool = (sid == _target_state_id)
		var btn := Button.new()
		btn.toggle_mode = true
		btn.button_pressed = is_sel
		btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		btn.custom_minimum_size = Vector2(0.0, 30.0)
		var ctrl_pct: int = int(s.get("control_bp", 10000)) / 100
		btn.text = "%s  ·  %d%%  ·  C:%d M:%d R:%d F:%d" % [
			UiStore.tr_key(str(s.get("state_key", ""))),
			ctrl_pct,
			int(s.get("civ_factories", 0)),
			int(s.get("mil_factories", 0)),
			int(s.get("infra_level", 0)),
			int(s.get("capital_fort_level", 0)),
		]
		btn.add_theme_font_size_override("font_size", 11)
		btn.add_theme_color_override("font_color", COL_WARN if ctrl_pct < 100 else COL_TEXT)
		btn.pressed.connect(func() -> void:
			_target_state_id = sid
			_refresh()
		)
		_states_box.add_child(btn)
