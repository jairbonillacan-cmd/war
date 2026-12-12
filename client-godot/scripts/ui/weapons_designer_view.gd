extends VBoxContainer

## Reusable 3-Axis Weapon Designer, Military Production Lines & Flat Stockpile View (T-16 / T-17).
## Strictly matches docs/brand/SCREEN_BLUEPRINTS.md §6.2 & design/brand-kit/tokens.json.

const ICON_INFANTRY: Texture2D = preload("res://assets/brand/icons/icon_infantry.png")
const ICON_ARTILLERY: Texture2D = preload("res://assets/brand/icons/icon_artillery.png")
const ICON_ARMOR: Texture2D = preload("res://assets/brand/icons/icon_armor.png")
const ICON_MIL_FAC: Texture2D = preload("res://assets/brand/icons/icon_mil_factory.png")

const COL_ELEV := Color(0.106, 0.133, 0.176, 0.96)
const COL_BORDER := Color(0.270, 0.330, 0.420, 0.90)
const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)
const COL_WARN := Color(0.898, 0.663, 0.231, 1.0)
const COL_TROUGH := Color(0.048, 0.062, 0.088, 0.98)

const FAMILY_KEYS := ["ui_brigade_infantry", "ui_brigade_artillery", "ui_brigade_armor"]

var _active_family: int = 0
var _draft_pts: Array[int] = [2, 2, 2]
var _draft_name: String = ""
var _prod: Dictionary = {}

var _fam_btns: Array[Button] = []
var _hdr_designer: Label = null
var _dp_lbl: Label = null
var _name_edit: LineEdit = null
var _axis_lbls: Array[Label] = []
var _axis_vals: Array[Label] = []
var _stats_lbl: Label = null
var _save_btn: Button = null
var _hdr_prod: Label = null
var _fac_summary_lbl: Label = null
var _lines_box: VBoxContainer = null
var _hdr_stock: Label = null
var _stock_cells: Array[Label] = []

func _ready() -> void:
	add_theme_constant_override("separation", 8)
	_build_ui()
	UiStore.production_updated.connect(_on_production_updated)
	UiStore.language_changed.connect(_on_language_changed)
	if not UiStore.production_cache.is_empty():
		_on_production_updated(UiStore.production_cache, UiStore.last_production_version)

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
	var icons := [ICON_INFANTRY, ICON_ARTILLERY, ICON_ARMOR]

	# 1. Family Segmented Selector (Infantry / Artillery / Armor)
	var fam_row := HBoxContainer.new()
	fam_row.add_theme_constant_override("separation", 6)
	add_child(fam_row)
	for i in range(3):
		var btn := Button.new()
		btn.toggle_mode = true
		btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		btn.custom_minimum_size = Vector2(0.0, 32.0)
		btn.icon = icons[i]
		btn.expand_icon = true
		btn.add_theme_font_size_override("font_size", 12)
		var idx := i
		btn.pressed.connect(func() -> void: _select_family(idx))
		fam_row.add_child(btn)
		_fam_btns.append(btn)

	# 2. 3-Axis Weapon Designer Card
	var d_card := PanelContainer.new()
	d_card.add_theme_stylebox_override("panel", _card_style())
	add_child(d_card)
	var d_box := VBoxContainer.new()
	d_box.add_theme_constant_override("separation", 6)
	d_card.add_child(d_box)

	var top_row := HBoxContainer.new()
	d_box.add_child(top_row)
	_hdr_designer = Label.new()
	_hdr_designer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_hdr_designer.add_theme_font_size_override("font_size", 11)
	_hdr_designer.add_theme_color_override("font_color", COL_BRASS)
	top_row.add_child(_hdr_designer)

	_dp_lbl = Label.new()
	_dp_lbl.theme_type_variation = &"TelemetryLabel"
	_dp_lbl.add_theme_font_size_override("font_size", 12)
	top_row.add_child(_dp_lbl)

	_name_edit = LineEdit.new()
	_name_edit.max_length = 32
	_name_edit.custom_minimum_size = Vector2(0.0, 28.0)
	_name_edit.text_changed.connect(func(t: String) -> void: _draft_name = t)
	d_box.add_child(_name_edit)

	for a in range(3):
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		d_box.add_child(row)
		var lbl := Label.new()
		lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		lbl.add_theme_font_size_override("font_size", 12)
		lbl.add_theme_color_override("font_color", COL_TEXT)
		row.add_child(lbl)
		_axis_lbls.append(lbl)

		var minus := Button.new()
		minus.text = "-"
		minus.custom_minimum_size = Vector2(26.0, 24.0)
		var axis := a
		minus.pressed.connect(func() -> void: _nudge_axis(axis, -1))
		row.add_child(minus)

		var val := Label.new()
		val.theme_type_variation = &"TelemetryLabel"
		val.custom_minimum_size = Vector2(36.0, 24.0)
		val.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		val.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		val.add_theme_font_size_override("font_size", 12)
		row.add_child(val)
		_axis_vals.append(val)

		var plus := Button.new()
		plus.text = "+"
		plus.custom_minimum_size = Vector2(26.0, 24.0)
		plus.pressed.connect(func() -> void: _nudge_axis(axis, 1))
		row.add_child(plus)

	var foot := HBoxContainer.new()
	foot.add_theme_constant_override("separation", 8)
	d_box.add_child(foot)
	_stats_lbl = Label.new()
	_stats_lbl.theme_type_variation = &"TelemetryLabel"
	_stats_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_stats_lbl.add_theme_font_size_override("font_size", 12)
	_stats_lbl.add_theme_color_override("font_color", COL_POS)
	foot.add_child(_stats_lbl)

	_save_btn = Button.new()
	_save_btn.custom_minimum_size = Vector2(108.0, 28.0)
	_save_btn.add_theme_font_size_override("font_size", 12)
	_save_btn.pressed.connect(_on_save_pressed)
	foot.add_child(_save_btn)

	# 3. Military Production Lines Card
	var p_card := PanelContainer.new()
	p_card.add_theme_stylebox_override("panel", _card_style())
	add_child(p_card)
	var p_box := VBoxContainer.new()
	p_box.add_theme_constant_override("separation", 6)
	p_card.add_child(p_box)

	var p_hdr := HBoxContainer.new()
	p_hdr.add_theme_constant_override("separation", 6)
	p_box.add_child(p_hdr)
	var fac_ico := TextureRect.new()
	fac_ico.texture = ICON_MIL_FAC
	fac_ico.custom_minimum_size = Vector2(16.0, 16.0)
	fac_ico.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	fac_ico.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	p_hdr.add_child(fac_ico)
	_hdr_prod = Label.new()
	_hdr_prod.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_hdr_prod.add_theme_font_size_override("font_size", 11)
	_hdr_prod.add_theme_color_override("font_color", COL_BRASS)
	p_hdr.add_child(_hdr_prod)

	_fac_summary_lbl = Label.new()
	_fac_summary_lbl.theme_type_variation = &"TelemetryLabel"
	_fac_summary_lbl.add_theme_font_size_override("font_size", 11)
	_fac_summary_lbl.add_theme_color_override("font_color", COL_MUTED)
	p_box.add_child(_fac_summary_lbl)

	_lines_box = VBoxContainer.new()
	_lines_box.add_theme_constant_override("separation", 6)
	p_box.add_child(_lines_box)

	# 4. Consolidated Flat Stockpile Summary Row (Zero Variant Bloat)
	var s_card := PanelContainer.new()
	s_card.add_theme_stylebox_override("panel", _card_style())
	add_child(s_card)
	var s_box := VBoxContainer.new()
	s_box.add_theme_constant_override("separation", 4)
	s_card.add_child(s_box)
	_hdr_stock = Label.new()
	_hdr_stock.add_theme_font_size_override("font_size", 11)
	_hdr_stock.add_theme_color_override("font_color", COL_BRASS)
	s_box.add_child(_hdr_stock)

	var grid := HBoxContainer.new()
	grid.add_theme_constant_override("separation", 6)
	s_box.add_child(grid)
	for _i in range(3):
		var cell := Label.new()
		cell.theme_type_variation = &"TelemetryLabel"
		cell.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		cell.add_theme_font_size_override("font_size", 11)
		cell.add_theme_color_override("font_color", COL_TEXT)
		grid.add_child(cell)
		_stock_cells.append(cell)

func _select_family(idx: int) -> void:
	_active_family = clampi(idx, 0, 2)
	_load_draft_from_prod()
	_refresh_ui()

func _load_draft_from_prod() -> void:
	var models: Array = _prod.get("models", [])
	if _active_family < models.size() and models[_active_family] is Dictionary:
		var m: Dictionary = models[_active_family]
		_draft_name = str(m.get("name", ""))
		_draft_pts = [
			int(m.get("attack_pts", 2)),
			int(m.get("defense_pts", 2)),
			int(m.get("mass_prod_pts", 2)),
		]

func _nudge_axis(axis: int, delta: int) -> void:
	var cur := _draft_pts[axis]
	var next := clampi(cur + delta, 0, 5)
	var used := _draft_pts[0] + _draft_pts[1] + _draft_pts[2] - cur + next
	if used <= 6:
		_draft_pts[axis] = next
		_refresh_draft_labels()

func _on_save_pressed() -> void:
	var clean := _name_edit.text.strip_edges()
	if clean.is_empty():
		return
	UiStore.design_weapon_model(_active_family, clean, _draft_pts[0], _draft_pts[1], _draft_pts[2])

func _on_production_updated(prod: Dictionary, _ver: int) -> void:
	var first_load := _prod.is_empty()
	_prod = prod
	if first_load or _draft_name.is_empty():
		_load_draft_from_prod()
	_refresh_ui()

func _on_language_changed(_lang: String) -> void:
	_refresh_ui()

func _refresh_draft_labels() -> void:
	var used := _draft_pts[0] + _draft_pts[1] + _draft_pts[2]
	_dp_lbl.text = UiStore.tr_key("ui_designer_dp_fmt").replace("{used}", str(used)).replace("{max}", "6")
	_dp_lbl.add_theme_color_override("font_color", COL_BRASS if used == 6 else COL_TEXT)
	for a in range(3):
		_axis_vals[a].text = "%d / 5" % _draft_pts[a]
	var base_atk_arr: Array[int] = [10, 18, 22]
	var base_def_arr: Array[int] = [12, 6, 18]
	var step_atk_arr: Array[int] = [2, 3, 4]
	var step_def_arr: Array[int] = [2, 2, 3]
	var base_cost_arr: Array[int] = [100, 160, 220]
	var gen_atk_arr: Array[int] = [4, 6, 7]
	var gen_def_arr: Array[int] = [4, 2, 6]
	var gen: int = 0
	var models: Array = _prod.get("models", [])
	if _active_family < models.size() and models[_active_family] is Dictionary:
		gen = int((models[_active_family] as Dictionary).get("generation", 0))
	var atk: int = base_atk_arr[_active_family] + gen * gen_atk_arr[_active_family] + _draft_pts[0] * step_atk_arr[_active_family]
	var df: int = base_def_arr[_active_family] + gen * gen_def_arr[_active_family] + _draft_pts[1] * step_def_arr[_active_family]
	var cost: int = maxi(20, (base_cost_arr[_active_family] * maxi(40, 100 - _draft_pts[2] * 10)) / 100)
	_stats_lbl.text = UiStore.tr_key("ui_designer_stats_fmt") \
		.replace("{atk}", str(atk)).replace("{def}", str(df)).replace("{cost}", str(cost))

func _refresh_ui() -> void:
	for i in range(3):
		_fam_btns[i].text = UiStore.tr_key(FAMILY_KEYS[i])
		_fam_btns[i].set_pressed_no_signal(i == _active_family)

	_hdr_designer.text = UiStore.tr_key("ui_designer_title")
	_axis_lbls[0].text = UiStore.tr_key("ui_designer_attack")
	_axis_lbls[1].text = UiStore.tr_key("ui_designer_defense")
	_axis_lbls[2].text = UiStore.tr_key("ui_designer_mass_prod")
	_save_btn.text = UiStore.tr_key("ui_designer_save")
	if not _name_edit.has_focus():
		_name_edit.text = _draft_name
	_refresh_draft_labels()

	_hdr_prod.text = UiStore.tr_key("ui_prod_title")
	var tot: int = int(_prod.get("total_mil_factories", 0))
	var used_f: int = int(_prod.get("assigned_mil_factories", 0))
	var free_f: int = int(_prod.get("free_mil_factories", 0))
	_fac_summary_lbl.text = UiStore.tr_key("ui_prod_factories_fmt") \
		.replace("{used}", str(used_f)).replace("{total}", str(tot)).replace("{free}", str(free_f))

	for child in _lines_box.get_children():
		child.queue_free()

	var models: Array = _prod.get("models", [])
	var lines: Array = _prod.get("lines", [])
	var icons := [ICON_INFANTRY, ICON_ARTILLERY, ICON_ARMOR]
	for i in range(mini(models.size(), lines.size())):
		var m: Dictionary = models[i]
		var l: Dictionary = lines[i]
		var box := VBoxContainer.new()
		box.add_theme_constant_override("separation", 3)
		_lines_box.add_child(box)

		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		box.add_child(row)

		var ico := TextureRect.new()
		ico.texture = icons[i]
		ico.custom_minimum_size = Vector2(18.0, 18.0)
		ico.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		ico.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		row.add_child(ico)

		var nm := Label.new()
		nm.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		nm.text = str(m.get("name", ""))
		nm.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		nm.add_theme_font_size_override("font_size", 12)
		nm.add_theme_color_override("font_color", COL_TEXT)
		row.add_child(nm)

		var fac_cnt: int = int(l.get("assigned_factories", 0))
		var fam_idx := i
		var b_sub := Button.new()
		b_sub.text = "-"
		b_sub.custom_minimum_size = Vector2(24.0, 22.0)
		b_sub.disabled = fac_cnt <= 0
		b_sub.pressed.connect(func() -> void: UiStore.set_production_factories(fam_idx, fac_cnt - 1))
		row.add_child(b_sub)

		var f_lbl := Label.new()
		f_lbl.theme_type_variation = &"TelemetryLabel"
		f_lbl.custom_minimum_size = Vector2(24.0, 22.0)
		f_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		f_lbl.text = str(fac_cnt)
		f_lbl.add_theme_font_size_override("font_size", 12)
		row.add_child(f_lbl)

		var b_add := Button.new()
		b_add.text = "+"
		b_add.custom_minimum_size = Vector2(24.0, 22.0)
		b_add.disabled = free_f <= 0
		b_add.pressed.connect(func() -> void: UiStore.set_production_factories(fam_idx, fac_cnt + 1))
		row.add_child(b_add)

		var eff_pct: int = int(l.get("efficiency_bp", 4000)) / 100
		var rate: float = float(l.get("daily_output_x100", 0)) / 100.0
		var meta := Label.new()
		meta.theme_type_variation = &"TelemetryLabel"
		meta.text = UiStore.tr_key("ui_prod_eff_fmt").replace("{pct}", str(eff_pct)).replace("{rate}", "%.1f" % rate)
		meta.add_theme_font_size_override("font_size", 11)
		meta.add_theme_color_override("font_color", COL_POS if eff_pct >= 80 else COL_WARN)
		box.add_child(meta)

		var bar := ProgressBar.new()
		bar.custom_minimum_size = Vector2(0.0, 6.0)
		bar.max_value = 100.0
		bar.value = float(eff_pct)
		bar.show_percentage = false
		var bg := StyleBoxFlat.new()
		bg.bg_color = COL_TROUGH
		bg.set_corner_radius_all(2)
		var fill := StyleBoxFlat.new()
		fill.bg_color = COL_POS if eff_pct >= 70 else COL_WARN
		fill.set_corner_radius_all(2)
		bar.add_theme_stylebox_override("background", bg)
		bar.add_theme_stylebox_override("fill", fill)
		box.add_child(bar)

		_stock_cells[i].text = "%s: %d/%d/%d" % [
			UiStore.tr_key(FAMILY_KEYS[i]).left(3).to_upper(),
			int(l.get("stockpile_current", 0)),
			int(l.get("stockpile_prev", 0)),
			int(l.get("stockpile_reserve", 0)),
		]

	_hdr_stock.text = UiStore.tr_key("ui_stockpile_title")
