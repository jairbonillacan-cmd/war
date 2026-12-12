extends ColorRect

## Tier 1 — Breaking News Dispatch Modal ("The Horizon Dispatch" / "El Horizonte", T-20).
## Strictly follows docs/brand/NEWS_AND_EVENTS_SYSTEM.md §2 with Era I-IV styling & art plates.

const PLATE_ERA1: Texture2D = preload("res://assets/brand/news/news_era1_1915_earthquake.png")
const PLATE_ERA2: Texture2D = preload("res://assets/brand/news/news_era2_1968_prototype_weapon.png")
const PLATE_ERA3: Texture2D = preload("res://assets/brand/news/news_era3_2030_governors_pact.png")
const PLATE_ERA4: Texture2D = preload("res://assets/brand/news/news_era4_2095_frontier_horizon.png")

var _was_running: bool = false
var _panel: PanelContainer = null
var _masthead_lbl: Label = null
var _edition_lbl: Label = null
var _headline_lbl: Label = null
var _plate: TextureRect = null
var _body_lbl: Label = null
var _seal_lbl: Label = null
var _flavor_btn: Button = null

func _ready() -> void:
	visible = false
	color = Color(0.02, 0.03, 0.05, 0.56)
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build_ui()
	UiStore.events_updated.connect(func(_e: Dictionary, _v: int) -> void: _refresh())
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			_refresh()
	)
	_refresh()

func _build_ui() -> void:
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)

	_panel = PanelContainer.new()
	_panel.custom_minimum_size = Vector2(860.0, 480.0)
	center.add_child(_panel)

	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", 10)
	_panel.add_child(root)

	var mast := HBoxContainer.new()
	root.add_child(mast)
	_masthead_lbl = Label.new()
	_masthead_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_masthead_lbl.add_theme_font_size_override("font_size", 22)
	mast.add_child(_masthead_lbl)
	_edition_lbl = Label.new()
	_edition_lbl.add_theme_font_size_override("font_size", 12)
	mast.add_child(_edition_lbl)

	root.add_child(HSeparator.new())

	_headline_lbl = Label.new()
	_headline_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_headline_lbl.add_theme_font_size_override("font_size", 24)
	root.add_child(_headline_lbl)

	var mid := HBoxContainer.new()
	mid.add_theme_constant_override("separation", 16)
	mid.size_flags_vertical = Control.SIZE_EXPAND_FILL
	root.add_child(mid)

	_plate = TextureRect.new()
	_plate.custom_minimum_size = Vector2(460.0, 260.0)
	_plate.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_plate.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	mid.add_child(_plate)

	var right_col := VBoxContainer.new()
	right_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right_col.add_theme_constant_override("separation", 12)
	mid.add_child(right_col)

	_body_lbl = Label.new()
	_body_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_body_lbl.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_body_lbl.add_theme_font_size_override("font_size", 14)
	right_col.add_child(_body_lbl)

	_seal_lbl = Label.new()
	_seal_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_seal_lbl.add_theme_font_size_override("font_size", 12)
	right_col.add_child(_seal_lbl)

	root.add_child(HSeparator.new())

	var ftr := HBoxContainer.new()
	ftr.alignment = BoxContainer.ALIGNMENT_END
	root.add_child(ftr)
	_flavor_btn = Button.new()
	_flavor_btn.custom_minimum_size = Vector2(220.0, 34.0)
	_flavor_btn.pressed.connect(func() -> void: UiStore.dismiss_news())
	ftr.add_child(_flavor_btn)

func _apply_era_theme(era_id: int) -> void:
	var st := StyleBoxFlat.new()
	st.border_width_left = 2
	st.border_width_top = 2
	st.border_width_right = 2
	st.border_width_bottom = 2
	st.content_margin_left = 22.0
	st.content_margin_right = 22.0
	st.content_margin_top = 18.0
	st.content_margin_bottom = 18.0

	var ink: Color
	var accent: Color
	if era_id <= 1:
		# Era I (1900-1945): Archival newsprint paper & crimson wax seal
		st.bg_color = Color(0.918, 0.886, 0.816, 0.98)
		st.border_color = Color(0.361, 0.322, 0.263, 1.0)
		ink = Color(0.106, 0.098, 0.090, 1.0)
		accent = Color(0.494, 0.231, 0.169, 1.0)
		_plate.texture = PLATE_ERA1
		_masthead_lbl.text = UiStore.tr_key("news_masthead_era1")
		_seal_lbl.text = "[ %s ]" % UiStore.tr_key("news_seal_era1")
	elif era_id == 2:
		# Era II (1946-1991): Cold War cable wire stock & classified red stamp
		st.bg_color = Color(0.875, 0.859, 0.816, 0.98)
		st.border_color = Color(0.28, 0.30, 0.33, 1.0)
		ink = Color(0.094, 0.110, 0.125, 1.0)
		accent = Color(0.722, 0.231, 0.200, 1.0)
		_plate.texture = PLATE_ERA2
		_masthead_lbl.text = UiStore.tr_key("news_masthead_era2")
		_seal_lbl.text = "[ %s ]" % UiStore.tr_key("news_seal_era2")
	elif era_id == 3:
		# Era III (1992-2025): Obsidian slate & brass live wire
		st.bg_color = Color(0.082, 0.102, 0.133, 0.97)
		st.border_color = Color(0.851, 0.608, 0.220, 1.0)
		ink = Color(0.902, 0.929, 0.961, 1.0)
		accent = Color(0.851, 0.608, 0.220, 1.0)
		_plate.texture = PLATE_ERA3
		_masthead_lbl.text = UiStore.tr_key("news_masthead_era3")
		_seal_lbl.text = "▶ %s" % UiStore.tr_key("news_seal_era3")
	else:
		# Era IV (2026-2100+): Frontier obsidian & platinum orbital relay
		st.bg_color = Color(0.059, 0.082, 0.118, 0.97)
		st.border_color = Color(0.875, 0.812, 0.651, 1.0)
		ink = Color(0.933, 0.957, 0.980, 1.0)
		accent = Color(0.875, 0.812, 0.651, 1.0)
		_plate.texture = PLATE_ERA4
		_masthead_lbl.text = UiStore.tr_key("news_masthead_era4")
		_seal_lbl.text = "◈ %s" % UiStore.tr_key("news_seal_era4")

	_panel.add_theme_stylebox_override("panel", st)
	_masthead_lbl.add_theme_color_override("font_color", ink)
	_edition_lbl.add_theme_color_override("font_color", accent)
	_headline_lbl.add_theme_color_override("font_color", ink)
	_body_lbl.add_theme_color_override("font_color", ink)
	_seal_lbl.add_theme_color_override("font_color", accent)

func _refresh() -> void:
	# Tier 2 Decision Event strictly outranks Tier 1 Breaking News (NEWS_AND_EVENTS_SYSTEM.md §1).
	var pe: Dictionary = UiStore.events_cache.get("pending_event", {})
	var pn: Dictionary = UiStore.events_cache.get("pending_news", {})
	if pn.is_empty() or not pe.is_empty():
		if visible:
			visible = false
			if _was_running and pe.is_empty():
				UiStore.set_paused(false)
			_was_running = false
		return

	if not visible:
		_was_running = not bool(UiStore.top_bar_cache.get("paused", true))
		if _was_running:
			UiStore.set_paused(true)
	visible = true

	var era_id: int = int(pn.get("era_id", 0))
	_apply_era_theme(era_id)
	var q_rem: int = int(pn.get("queue_remaining", 0))
	var q_sfx := ("  (+%d)" % q_rem) if q_rem > 0 else ""
	_edition_lbl.text = "%s%s" % [str(pn.get("date_text", "")), q_sfx]
	_headline_lbl.text = UiStore.tr_key(str(pn.get("headline_key", "")))
	_body_lbl.text = UiStore.tr_key(str(pn.get("body_key", "")))
	var flav := UiStore.tr_key(str(pn.get("flavor_key", "")))
	_flavor_btn.text = flav if not flav.is_empty() else UiStore.tr_key("news_close_btn")

func _unhandled_key_input(event: InputEvent) -> void:
	if not visible or not (event is InputEventKey):
		return
	var ke := event as InputEventKey
	if ke.pressed and not ke.echo and (ke.keycode == KEY_ESCAPE or ke.keycode == KEY_ENTER):
		UiStore.dismiss_news()
		get_viewport().set_input_as_handled()
