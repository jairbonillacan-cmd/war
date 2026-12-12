extends VBoxContainer

## Tab 4 — Army Drawer (R) strictly matching SCREEN_BLUEPRINTS.md §6.4.
## Shows player Corps list with Org/Strength/Supply badges, click-to-pan, Assisted Frontline toggles,
## and an inline 3-5 brigade Recruit Corps composer (<= 3 clicks to deploy at Capital).

const ICON_INFANTRY: Texture2D = preload("res://assets/brand/icons/icon_infantry.png")
const ICON_ARTILLERY: Texture2D = preload("res://assets/brand/icons/icon_artillery.png")
const ICON_ARMOR: Texture2D = preload("res://assets/brand/icons/icon_armor.png")

const COL_ELEV := Color(0.106, 0.133, 0.176, 0.96)
const COL_BORDER := Color(0.270, 0.330, 0.420, 0.90)
const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_ORG := Color(0.306, 0.604, 0.839, 1.0)
const COL_STR := Color(0.239, 0.722, 0.478, 1.0)
const COL_WARN := Color(0.898, 0.663, 0.231, 1.0)
const COL_CRIT := Color(0.922, 0.424, 0.388, 1.0)
const COL_TROUGH := Color(0.048, 0.062, 0.088, 0.98)

var camera_ref: Camera3D = null
var _summary_lbl: Label = null
var _list_box: VBoxContainer = null
var _recruit_title: Label = null
var _recruit_cost: Label = null
var _recruit_btn: Button = null
var _comp_lbls: Array[Label] = []
var _comp_vals: Array[Label] = []
var _draft_brigs: Array[int] = [3, 1, 0]

func _ready() -> void:
	add_theme_constant_override("separation", 8)
	_build_ui()
	UiStore.corps_updated.connect(_on_corps_updated)
	UiStore.language_changed.connect(_on_language_changed)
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
	_summary_lbl = Label.new()
	_summary_lbl.theme_type_variation = &"TelemetryLabel"
	_summary_lbl.add_theme_font_size_override("font_size", 12)
	_summary_lbl.add_theme_color_override("font_color", COL_MUTED)
	add_child(_summary_lbl)

	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size = Vector2(0.0, 290.0)
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	add_child(scroll)

	_list_box = VBoxContainer.new()
	_list_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list_box.add_theme_constant_override("separation", 6)
	scroll.add_child(_list_box)

	# Inline Recruit Corps Composer (3-5 brigades, <= 3 clicks).
	var r_card := PanelContainer.new()
	r_card.add_theme_stylebox_override("panel", _card_style())
	add_child(r_card)
	var r_box := VBoxContainer.new()
	r_box.add_theme_constant_override("separation", 6)
	r_card.add_child(r_box)

	_recruit_title = Label.new()
	_recruit_title.add_theme_font_size_override("font_size", 11)
	_recruit_title.add_theme_color_override("font_color", COL_BRASS)
	r_box.add_child(_recruit_title)

	var icons := [ICON_INFANTRY, ICON_ARTILLERY, ICON_ARMOR]
	for i in range(3):
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		r_box.add_child(row)
		var ico := TextureRect.new()
		ico.texture = icons[i]
		ico.custom_minimum_size = Vector2(18.0, 18.0)
		ico.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		ico.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		row.add_child(ico)

		var lbl := Label.new()
		lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		lbl.add_theme_font_size_override("font_size", 12)
		lbl.add_theme_color_override("font_color", COL_TEXT)
		row.add_child(lbl)
		_comp_lbls.append(lbl)

		var idx := i
		var b_sub := Button.new()
		b_sub.text = "-"
		b_sub.custom_minimum_size = Vector2(24.0, 22.0)
		b_sub.pressed.connect(func() -> void: _nudge_brig(idx, -1))
		row.add_child(b_sub)

		var val := Label.new()
		val.theme_type_variation = &"TelemetryLabel"
		val.custom_minimum_size = Vector2(22.0, 22.0)
		val.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		val.add_theme_font_size_override("font_size", 12)
		row.add_child(val)
		_comp_vals.append(val)

		var b_add := Button.new()
		b_add.text = "+"
		b_add.custom_minimum_size = Vector2(24.0, 22.0)
		b_add.pressed.connect(func() -> void: _nudge_brig(idx, 1))
		row.add_child(b_add)

	var foot := HBoxContainer.new()
	foot.add_theme_constant_override("separation", 6)
	r_box.add_child(foot)
	_recruit_cost = Label.new()
	_recruit_cost.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_recruit_cost.add_theme_font_size_override("font_size", 11)
	_recruit_cost.add_theme_color_override("font_color", COL_MUTED)
	foot.add_child(_recruit_cost)

	_recruit_btn = Button.new()
	_recruit_btn.custom_minimum_size = Vector2(132.0, 28.0)
	_recruit_btn.add_theme_font_size_override("font_size", 12)
	_recruit_btn.pressed.connect(_on_recruit_pressed)
	foot.add_child(_recruit_btn)

func _nudge_brig(idx: int, delta: int) -> void:
	var next := clampi(_draft_brigs[idx] + delta, 0, 5)
	var tot := _draft_brigs[0] + _draft_brigs[1] + _draft_brigs[2] - _draft_brigs[idx] + next
	if tot >= 3 and tot <= 5:
		_draft_brigs[idx] = next
		_refresh_composer()

func _on_recruit_pressed() -> void:
	# Deploy at Monterrey (player Northeast capital LocationId(0)).
	UiStore.recruit_corps(0, _draft_brigs[0], _draft_brigs[1], _draft_brigs[2])

func _on_corps_updated(_corps: Array, _selected: PackedInt32Array, _ver: int) -> void:
	if visible:
		_refresh()

func _on_language_changed(_lang: String) -> void:
	_refresh()

func _refresh_composer() -> void:
	var fkeys := ["ui_brigade_infantry", "ui_brigade_artillery", "ui_brigade_armor"]
	for i in range(3):
		_comp_lbls[i].text = UiStore.tr_key(fkeys[i])
		_comp_vals[i].text = str(_draft_brigs[i])
	_recruit_title.text = UiStore.tr_key("ui_army_recruit_title")
	_recruit_cost.text = UiStore.tr_key("ui_army_recruit_cost")
	_recruit_btn.text = UiStore.tr_key("ui_army_recruit_btn")

func _refresh() -> void:
	_refresh_composer()
	for child in _list_box.get_children():
		child.queue_free()

	var player_corps: Array[Dictionary] = []
	var sum_org := 0
	var sum_sup := 0
	for raw in UiStore.corps_cache:
		if raw is Dictionary and int((raw as Dictionary).get("owner", -1)) == 0:
			var c: Dictionary = raw
			player_corps.append(c)
			sum_org += int(c.get("org_bp", 10000)) / 100
			sum_sup += int(c.get("supply_bp", 10000)) / 100

	var cnt := player_corps.size()
	var avg_org := sum_org / maxi(1, cnt)
	var avg_sup := sum_sup / maxi(1, cnt)
	_summary_lbl.text = UiStore.tr_key("ui_army_summary_fmt") \
		.replace("{count}", str(cnt)).replace("{org}", str(avg_org)).replace("{sup}", str(avg_sup))

	for c in player_corps:
		_list_box.add_child(_build_corps_row(c))

func _build_corps_row(c: Dictionary) -> PanelContainer:
	var cid: int = int(c.get("corps_id", 0))
	var panel := PanelContainer.new()
	panel.add_theme_stylebox_override("panel", _card_style())
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 4)
	panel.add_child(box)

	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 6)
	box.add_child(top)
	var title_btn := Button.new()
	title_btn.flat = true
	title_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title_btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	title_btn.text = UiStore.tr_key("ui_corps_title_fmt") \
		.replace("{ord}", str(int(c.get("ordinal", 1)))) \
		.replace("{bloc}", UiStore.tr_key(str(c.get("owner_key", ""))))
	title_btn.add_theme_font_size_override("font_size", 12)
	var lon: float = float(c.get("lon", -100.3))
	var lat: float = float(c.get("lat", 25.6))
	title_btn.pressed.connect(func() -> void:
		UiStore.select_corps(PackedInt32Array([cid]))
		if camera_ref != null and camera_ref.has_method("set_view_geo_immediate"):
			camera_ref.call("set_view_geo_immediate", lon, lat, 6.2)
	)
	top.add_child(title_btn)

	var sup_pct: int = int(c.get("supply_bp", 10000)) / 100
	var sup_lbl := Label.new()
	sup_lbl.theme_type_variation = &"TelemetryLabel"
	sup_lbl.text = UiStore.tr_key("ui_corps_supply_fmt").replace("{pct}", str(sup_pct))
	sup_lbl.add_theme_font_size_override("font_size", 11)
	sup_lbl.add_theme_color_override("font_color", COL_STR if sup_pct >= 75 else (COL_WARN if sup_pct >= 50 else COL_CRIT))
	top.add_child(sup_lbl)

	var mid := HBoxContainer.new()
	mid.add_theme_constant_override("separation", 6)
	box.add_child(mid)
	var brigs := Label.new()
	brigs.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	brigs.text = UiStore.tr_key("ui_corps_brigades_fmt") \
		.replace("{inf}", str(int(c.get("infantry", 0)))) \
		.replace("{art}", str(int(c.get("artillery", 0)))) \
		.replace("{arm}", str(int(c.get("armor", 0))))
	brigs.add_theme_font_size_override("font_size", 11)
	brigs.add_theme_color_override("font_color", COL_MUTED)
	mid.add_child(brigs)

	var order: int = int(c.get("frontline_order", 0))
	for pair in [[0, "ui_frontline_manual"], [1, "ui_frontline_defend"], [2, "ui_frontline_attack"]]:
		var oidx: int = int(pair[0])
		var obtn := Button.new()
		obtn.toggle_mode = true
		obtn.button_pressed = (order == oidx)
		obtn.text = UiStore.tr_key(str(pair[1])).left(8)
		obtn.custom_minimum_size = Vector2(56.0, 22.0)
		obtn.add_theme_font_size_override("font_size", 10)
		obtn.pressed.connect(func() -> void: UiStore.set_frontline_order(cid, oidx))
		mid.add_child(obtn)

	var bars := HBoxContainer.new()
	bars.add_theme_constant_override("separation", 6)
	box.add_child(bars)
	bars.add_child(_micro_bar(float(int(c.get("org_bp", 10000))) / 100.0, COL_ORG))
	bars.add_child(_micro_bar(float(int(c.get("strength_bp", 10000))) / 100.0, COL_STR))
	return panel

func _micro_bar(val_pct: float, fill_col: Color) -> ProgressBar:
	var bar := ProgressBar.new()
	bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.custom_minimum_size = Vector2(0.0, 5.0)
	bar.max_value = 100.0
	bar.value = val_pct
	bar.show_percentage = false
	var bg := StyleBoxFlat.new()
	bg.bg_color = COL_TROUGH
	var fill := StyleBoxFlat.new()
	fill.bg_color = fill_col
	bar.add_theme_stylebox_override("background", bg)
	bar.add_theme_stylebox_override("fill", fill)
	return bar
