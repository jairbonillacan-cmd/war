extends ColorRect

## Tier 2 — Presidential Decision Event Modal (NEWS_AND_EVENTS_SYSTEM.md §3, T-20).
## Uses Brand Kit OrnateModal (640 px), Category icon, Chain 1/2 badge, Era Art Plate,
## and full-width Option cards with color-coded effect chips visible BEFORE clicking.

const PLATE_ERA1: Texture2D = preload("res://assets/brand/news/news_era1_1915_earthquake.png")
const PLATE_ERA2: Texture2D = preload("res://assets/brand/news/news_era2_1968_prototype_weapon.png")
const PLATE_ERA3: Texture2D = preload("res://assets/brand/news/news_era3_2030_governors_pact.png")
const PLATE_ERA4: Texture2D = preload("res://assets/brand/news/news_era4_2095_frontier_horizon.png")

const CAT_ICONS: Array[Texture2D] = [
	preload("res://assets/brand/icons/icon_country_laws.png"),
	preload("res://assets/brand/icons/icon_alert_war.png"),
	preload("res://assets/brand/icons/icon_civ_factory.png"),
	preload("res://assets/brand/icons/icon_infrastructure_rail.png"),
	preload("res://assets/brand/icons/icon_alert_encirclement.png"),
	preload("res://assets/brand/icons/icon_diplo_peace.png"),
	preload("res://assets/brand/icons/icon_tech_frontier.png"),
	preload("res://assets/brand/icons/icon_alert_capital_capture.png"),
]

const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)
const COL_POS_BG := Color(0.082, 0.180, 0.141, 0.95)
const COL_NEG := Color(0.922, 0.424, 0.388, 1.0)
const COL_NEG_BG := Color(0.200, 0.090, 0.098, 0.95)
const COL_NEU := Color(0.306, 0.604, 0.839, 1.0)
const COL_NEU_BG := Color(0.078, 0.149, 0.220, 0.95)

var _event_idx: int = -1
var _was_running: bool = false
var _cat_icon: TextureRect = null
var _cat_lbl: Label = null
var _chain_lbl: Label = null
var _queue_lbl: Label = null
var _plate: TextureRect = null
var _title_lbl: Label = null
var _meta_lbl: Label = null
var _desc_lbl: Label = null
var _opts_box: VBoxContainer = null

func _ready() -> void:
	visible = false
	color = Color(0.02, 0.03, 0.05, 0.58)
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build_ui()
	UiStore.events_updated.connect(func(_e: Dictionary, _v: int) -> void: _refresh())
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			_refresh()
	)
	_refresh()

func _plate_for_era(era_id: int) -> Texture2D:
	if era_id <= 1:
		return PLATE_ERA1
	elif era_id == 2:
		return PLATE_ERA2
	elif era_id == 3:
		return PLATE_ERA3
	return PLATE_ERA4

func _build_ui() -> void:
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)

	var modal := PanelContainer.new()
	modal.theme_type_variation = &"OrnateModal"
	modal.custom_minimum_size = Vector2(640.0, 480.0)
	center.add_child(modal)

	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", 8)
	modal.add_child(root)

	# Title band: Category icon + label + Chain badge + Queue badge
	var hdr := HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 8)
	root.add_child(hdr)
	_cat_icon = TextureRect.new()
	_cat_icon.custom_minimum_size = Vector2(22.0, 22.0)
	_cat_icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_cat_icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	hdr.add_child(_cat_icon)

	_cat_lbl = Label.new()
	_cat_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_cat_lbl.add_theme_font_size_override("font_size", 12)
	_cat_lbl.add_theme_color_override("font_color", COL_BRASS)
	hdr.add_child(_cat_lbl)

	_chain_lbl = Label.new()
	_chain_lbl.visible = false
	_chain_lbl.add_theme_font_size_override("font_size", 11)
	_chain_lbl.add_theme_color_override("font_color", COL_BRASS)
	hdr.add_child(_chain_lbl)

	_queue_lbl = Label.new()
	_queue_lbl.visible = false
	_queue_lbl.add_theme_font_size_override("font_size", 11)
	_queue_lbl.add_theme_color_override("font_color", COL_MUTED)
	hdr.add_child(_queue_lbl)

	# Era art header plate (584 x 180)
	_plate = TextureRect.new()
	_plate.custom_minimum_size = Vector2(584.0, 176.0)
	_plate.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_plate.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	root.add_child(_plate)

	_title_lbl = Label.new()
	_title_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_title_lbl.add_theme_font_size_override("font_size", 20)
	_title_lbl.add_theme_color_override("font_color", COL_TEXT)
	root.add_child(_title_lbl)

	_meta_lbl = Label.new()
	_meta_lbl.add_theme_font_size_override("font_size", 11)
	_meta_lbl.add_theme_color_override("font_color", COL_MUTED)
	root.add_child(_meta_lbl)

	_desc_lbl = Label.new()
	_desc_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_desc_lbl.custom_minimum_size = Vector2(584.0, 64.0)
	_desc_lbl.add_theme_font_size_override("font_size", 13)
	_desc_lbl.add_theme_color_override("font_color", COL_TEXT)
	root.add_child(_desc_lbl)

	root.add_child(HSeparator.new())

	_opts_box = VBoxContainer.new()
	_opts_box.add_theme_constant_override("separation", 8)
	root.add_child(_opts_box)

func _chip_pill(chip: Dictionary) -> PanelContainer:
	var kind: int = int(chip.get("kind", 2))
	var val: int = int(chip.get("value", 0))
	var fmt_key := str(chip.get("fmt_key", ""))
	var st_key := str(chip.get("state_key", ""))
	var sign_str := ("%+d" % val) if fmt_key != "chip_chain_delay" else str(val)
	var body := UiStore.tr_key(fmt_key).format({
		"val": sign_str,
		"state": UiStore.tr_key(st_key) if not st_key.is_empty() else "",
	})
	var glyph := "▲ " if kind == 0 else ("▼ " if kind == 1 else "◆ ")
	var fg := COL_POS if kind == 0 else (COL_NEG if kind == 1 else COL_NEU)
	var bg := COL_POS_BG if kind == 0 else (COL_NEG_BG if kind == 1 else COL_NEU_BG)

	var pill := PanelContainer.new()
	var st := StyleBoxFlat.new()
	st.bg_color = bg
	st.border_width_left = 1
	st.border_width_top = 1
	st.border_width_right = 1
	st.border_width_bottom = 1
	st.border_color = Color(fg.r, fg.g, fg.b, 0.65)
	st.corner_radius_top_left = 3
	st.corner_radius_top_right = 3
	st.corner_radius_bottom_left = 3
	st.corner_radius_bottom_right = 3
	st.content_margin_left = 7.0
	st.content_margin_right = 7.0
	st.content_margin_top = 2.0
	st.content_margin_bottom = 2.0
	pill.add_theme_stylebox_override("panel", st)

	var lbl := Label.new()
	lbl.text = glyph + body
	lbl.add_theme_font_size_override("font_size", 11)
	lbl.add_theme_color_override("font_color", fg)
	pill.add_child(lbl)
	return pill

func _refresh() -> void:
	var pe: Dictionary = UiStore.events_cache.get("pending_event", {})
	if pe.is_empty():
		if visible:
			visible = false
			_event_idx = -1
			if _was_running and UiStore.events_cache.get("pending_news", {}).is_empty():
				UiStore.set_paused(false)
			_was_running = false
		return

	if not visible:
		_was_running = not bool(UiStore.top_bar_cache.get("paused", true))
		if _was_running:
			UiStore.set_paused(true)
	visible = true
	_event_idx = int(pe.get("event_idx", -1))

	var cat: int = clampi(int(pe.get("category", 0)), 0, CAT_ICONS.size() - 1)
	_cat_icon.texture = CAT_ICONS[cat]
	_cat_lbl.text = UiStore.tr_key(str(pe.get("category_key", "evt_cat_political")))

	var step: int = int(pe.get("chain_step", 0))
	var total: int = int(pe.get("chain_total", 0))
	_chain_lbl.visible = (step > 0 and total > 1)
	if _chain_lbl.visible:
		_chain_lbl.text = "[ %s ]" % UiStore.tr_key("evt_chain_fmt").format({"step": str(step), "total": str(total)})

	var q_rem: int = int(pe.get("queue_remaining", 0))
	_queue_lbl.visible = (q_rem > 0)
	_queue_lbl.text = "+%d" % q_rem

	_plate.texture = _plate_for_era(int(pe.get("era_id", 0)))
	_title_lbl.text = UiStore.tr_key(str(pe.get("title_key", "")))
	var st_key := str(pe.get("focus_state_key", ""))
	var date_txt := str(UiStore.top_bar_cache.get("date", "1900-01-01"))
	_meta_lbl.text = ("%s  ·  %s" % [UiStore.tr_key(st_key), date_txt]) if not st_key.is_empty() else date_txt
	_desc_lbl.text = UiStore.tr_key(str(pe.get("desc_key", "")))

	for ch in _opts_box.get_children():
		ch.queue_free()

	var options: Array = pe.get("options", [])
	for opt in options:
		if not (opt is Dictionary):
			continue
		var oidx: int = int(opt.get("index", 0))
		var card := PanelContainer.new()
		var st := StyleBoxFlat.new()
		st.bg_color = Color(0.110, 0.137, 0.184, 0.96)
		st.border_width_left = 1
		st.border_width_top = 1
		st.border_width_right = 1
		st.border_width_bottom = 1
		st.border_color = Color(0.32, 0.39, 0.50, 0.90)
		st.corner_radius_top_left = 3
		st.corner_radius_top_right = 3
		st.corner_radius_bottom_left = 3
		st.corner_radius_bottom_right = 3
		st.content_margin_left = 10.0
		st.content_margin_right = 10.0
		st.content_margin_top = 7.0
		st.content_margin_bottom = 7.0
		card.add_theme_stylebox_override("panel", st)
		_opts_box.add_child(card)

		var ov := VBoxContainer.new()
		ov.add_theme_constant_override("separation", 5)
		card.add_child(ov)

		var btn := Button.new()
		btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		btn.text = "[%d]  %s" % [oidx + 1, UiStore.tr_key(str(opt.get("label_key", "")))]
		btn.custom_minimum_size = Vector2(0.0, 30.0)
		var cap_eidx: int = _event_idx
		var cap_oidx: int = oidx
		btn.pressed.connect(func() -> void: UiStore.choose_event_option(cap_eidx, cap_oidx))
		ov.add_child(btn)

		var chips: Array = opt.get("chips", [])
		if not chips.is_empty():
			var flow := HFlowContainer.new()
			flow.add_theme_constant_override("h_separation", 6)
			flow.add_theme_constant_override("v_separation", 4)
			ov.add_child(flow)
			for c in chips:
				if c is Dictionary:
					flow.add_child(_chip_pill(c))
