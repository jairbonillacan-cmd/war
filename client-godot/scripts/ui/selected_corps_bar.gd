extends PanelContainer

## Compact interactive Selected Corps & Assisted Frontline Posture Bar (T-15, UI_DESIGN_SYSTEM.md).
## Docked top-center below TopBar (y = 52 px) ONLY when >= 1 Corps is selected; zero map click-through.

const COL_BG := Color(0.082, 0.102, 0.133, 0.94)
const COL_BRASS := Color(0.851, 0.608, 0.220, 0.96)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_SUP_OPT := Color(0.231, 0.557, 0.769, 1.0)
const COL_SUP_OK := Color(0.239, 0.722, 0.478, 1.0)
const COL_SUP_WARN := Color(0.878, 0.639, 0.212, 1.0)
const COL_SUP_CRIT := Color(0.922, 0.424, 0.388, 1.0)

var _title_lbl: Label = null
var _supply_lbl: Label = null
var _btn_manual: Button = null
var _btn_defend: Button = null
var _btn_attack: Button = null
var _btn_halt: Button = null

func _ready() -> void:
	visible = false
	mouse_filter = Control.MOUSE_FILTER_STOP
	mouse_force_pass_scroll_events = false

	var st := StyleBoxFlat.new()
	st.bg_color = COL_BG
	st.set_border_width_all(1)
	st.border_color = COL_BRASS
	st.set_corner_radius_all(4)
	st.content_margin_left = 12.0
	st.content_margin_right = 12.0
	st.content_margin_top = 5.0
	st.content_margin_bottom = 5.0
	add_theme_stylebox_override("panel", st)

	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	add_child(row)

	_title_lbl = Label.new()
	_title_lbl.add_theme_font_size_override("font_size", 13)
	_title_lbl.add_theme_color_override("font_color", COL_TEXT)
	row.add_child(_title_lbl)

	_supply_lbl = Label.new()
	_supply_lbl.theme_type_variation = &"TelemetryLabel"
	_supply_lbl.add_theme_font_size_override("font_size", 12)
	row.add_child(_supply_lbl)

	var sep := VSeparator.new()
	row.add_child(sep)

	_btn_manual = _make_order_btn(0)
	_btn_defend = _make_order_btn(1)
	_btn_attack = _make_order_btn(2)
	row.add_child(_btn_manual)
	row.add_child(_btn_defend)
	row.add_child(_btn_attack)

	_btn_halt = Button.new()
	_btn_halt.custom_minimum_size = Vector2(54.0, 24.0)
	_btn_halt.add_theme_font_size_override("font_size", 12)
	_btn_halt.pressed.connect(_on_halt_pressed)
	row.add_child(_btn_halt)

	UiStore.corps_updated.connect(_on_corps_updated)
	UiStore.language_changed.connect(_on_language_changed)
	_refresh()

func _make_order_btn(order_idx: int) -> Button:
	var btn := Button.new()
	btn.toggle_mode = true
	btn.custom_minimum_size = Vector2(68.0, 24.0)
	btn.add_theme_font_size_override("font_size", 12)
	btn.pressed.connect(func() -> void:
		for cid in UiStore.selected_corps_cache:
			UiStore.set_frontline_order(cid, order_idx)
	)
	return btn

func _on_halt_pressed() -> void:
	for cid in UiStore.selected_corps_cache:
		UiStore.halt_corps(cid)

func _on_corps_updated(_corps: Array, _selected: PackedInt32Array, _ver: int) -> void:
	_refresh()

func _on_language_changed(_lang: String) -> void:
	_refresh()

func _supply_color(sup_bp: int) -> Color:
	if sup_bp >= 9200:
		return COL_SUP_OPT
	if sup_bp >= 7500:
		return COL_SUP_OK
	if sup_bp >= 5000:
		return COL_SUP_WARN
	return COL_SUP_CRIT

func _refresh() -> void:
	var sel := UiStore.selected_corps_cache
	if sel.is_empty():
		visible = false
		return

	_btn_manual.text = UiStore.tr_key("ui_frontline_manual")
	_btn_defend.text = UiStore.tr_key("ui_frontline_defend")
	_btn_attack.text = UiStore.tr_key("ui_frontline_attack")
	_btn_halt.text = UiStore.tr_key("ui_corps_halt")

	var first_corps: Dictionary = {}
	for raw in UiStore.corps_cache:
		if raw is Dictionary and int((raw as Dictionary).get("corps_id", -1)) == sel[0]:
			first_corps = raw as Dictionary
			break

	if sel.size() == 1 and not first_corps.is_empty():
		var title := UiStore.tr_key("ui_corps_title_fmt") \
			.replace("{ord}", str(int(first_corps.get("ordinal", 1)))) \
			.replace("{bloc}", UiStore.tr_key(str(first_corps.get("owner_key", ""))))
		var brigs := UiStore.tr_key("ui_corps_brigades_fmt") \
			.replace("{inf}", str(int(first_corps.get("infantry", 0)))) \
			.replace("{art}", str(int(first_corps.get("artillery", 0)))) \
			.replace("{arm}", str(int(first_corps.get("armor", 0))))
		var status := UiStore.tr_key("ui_corps_marching").replace("{pct}", str(int(round(float(first_corps.get("move_progress", 0.0)) * 100.0)))) if bool(first_corps.get("is_moving", false)) \
			else UiStore.tr_key("ui_corps_entrenched").replace("{pct}", str(int(first_corps.get("entrench_bp", 0)) / 100))
		_title_lbl.text = "%s · %s · %s" % [title, brigs, status]
		var sup_bp: int = int(first_corps.get("supply_bp", 10000))
		_supply_lbl.text = UiStore.tr_key("ui_corps_supply_fmt").replace("{pct}", str(sup_bp / 100))
		_supply_lbl.add_theme_color_override("font_color", _supply_color(sup_bp))
		_supply_lbl.visible = true
	else:
		_title_lbl.text = UiStore.tr_key("ui_corps_selected_count").replace("{count}", str(sel.size()))
		_supply_lbl.visible = false

	var active_order: int = int(first_corps.get("frontline_order", 0)) if not first_corps.is_empty() else 0
	_btn_manual.set_pressed_no_signal(active_order == 0)
	_btn_defend.set_pressed_no_signal(active_order == 1)
	_btn_attack.set_pressed_no_signal(active_order == 2)

	visible = true
	reset_size()
	var vp := get_viewport_rect().size
	position = Vector2((vp.x - size.x) * 0.5, 52.0)
