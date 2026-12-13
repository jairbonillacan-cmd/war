extends Control

## EU5-Inspired Painted Main Menu (BRAND_BIBLE.md):
## Full-bleed painterly Mexican Key Art with subtle Ken Burns drift, ornate left obsidian-and-brass
## menu column, top-right Devand + Kuro Engine crests & version/checksum plaque, zero marketing clutter.

signal continue_requested(slot_name: String)
signal new_campaign_requested
signal load_game_requested
signal settings_requested
signal quit_requested

const KEYART_HERO: Texture2D = preload("res://assets/brand/keyart/main_menu_mexico_hero.png")
const LOGO_HERO: Texture2D = preload("res://assets/brand/logos/total_horizon_logo_hero.png")
const LOGO_DEVAND: Texture2D = preload("res://assets/brand/logos/devand_studio_logo.png")
const LOGO_KURO: Texture2D = preload("res://assets/brand/logos/kuro_engine_badge.png")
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
const COL_TEXT := Color(0.935, 0.925, 0.895, 1.0)
const COL_MUTED := Color(0.675, 0.718, 0.773, 1.0)

var _latest_save_slot: String = ""
var _drift_time: float = 0.0
var _bg_art: TextureRect = null
var _subtitle_lbl: Label = null
var _continue_btn: Button = null
var _new_btn: Button = null
var _load_btn: Button = null
var _settings_btn: Button = null
var _quit_btn: Button = null
var _lang_btn: Button = null
var _version_lbl: Label = null
var _checksum_lbl: Label = null

func _ready() -> void:
	visible = false
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build_ui()
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			refresh_menu()
	)
	UiStore.top_bar_updated.connect(func(_d: Dictionary) -> void:
		if visible:
			_update_version_plaque()
	)

func _make_btn_style(bg: Color, border: Color) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = bg
	sb.border_color = border
	sb.set_border_width_all(1)
	sb.set_corner_radius_all(3)
	sb.content_margin_left = 16.0
	sb.content_margin_right = 16.0
	sb.content_margin_top = 8.0
	sb.content_margin_bottom = 8.0
	return sb

func _skin_button(btn: Button, variant: String) -> void:
	btn.custom_minimum_size = Vector2(316.0, 44.0)
	btn.alignment = HORIZONTAL_ALIGNMENT_CENTER
	btn.focus_mode = Control.FOCUS_NONE
	btn.add_theme_font_size_override("font_size", 15)
	if variant == "gold":
		btn.add_theme_stylebox_override("normal", _make_btn_style(Color(0.46, 0.31, 0.11, 0.96), COL_BRASS_HI))
		btn.add_theme_stylebox_override("hover", _make_btn_style(Color(0.58, 0.40, 0.14, 0.98), Color(1.0, 0.88, 0.60, 1.0)))
		btn.add_theme_stylebox_override("pressed", _make_btn_style(Color(0.38, 0.25, 0.09, 0.98), COL_BRASS))
		btn.add_theme_color_override("font_color", Color(0.99, 0.95, 0.86, 1.0))
		btn.add_theme_color_override("font_hover_color", Color(1.0, 0.98, 0.92, 1.0))
		btn.add_theme_color_override("font_pressed_color", COL_BRASS_HI)
	elif variant == "slate_blue":
		btn.add_theme_stylebox_override("normal", _make_btn_style(Color(0.086, 0.145, 0.235, 0.94), Color(0.31, 0.44, 0.62, 0.85)))
		btn.add_theme_stylebox_override("hover", _make_btn_style(Color(0.118, 0.196, 0.310, 0.96), COL_BRASS))
		btn.add_theme_stylebox_override("pressed", _make_btn_style(Color(0.075, 0.125, 0.205, 0.98), COL_BRASS))
		btn.add_theme_color_override("font_color", COL_TEXT)
		btn.add_theme_color_override("font_hover_color", COL_BRASS_HI)
		btn.add_theme_color_override("font_pressed_color", COL_BRASS)
	elif variant == "crimson":
		btn.add_theme_stylebox_override("normal", _make_btn_style(Color(0.275, 0.086, 0.098, 0.94), Color(0.64, 0.27, 0.27, 0.88)))
		btn.add_theme_stylebox_override("hover", _make_btn_style(Color(0.365, 0.114, 0.129, 0.98), Color(0.88, 0.42, 0.38, 1.0)))
		btn.add_theme_stylebox_override("pressed", _make_btn_style(Color(0.22, 0.07, 0.08, 0.98), Color(0.75, 0.30, 0.30, 1.0)))
		btn.add_theme_color_override("font_color", Color(0.98, 0.90, 0.88, 1.0))
		btn.add_theme_color_override("font_hover_color", Color(1.0, 0.95, 0.92, 1.0))
		btn.add_theme_color_override("font_pressed_color", Color(0.96, 0.78, 0.76, 1.0))
	else:
		btn.add_theme_stylebox_override("normal", _make_btn_style(Color(0.086, 0.106, 0.145, 0.92), Color(0.32, 0.38, 0.48, 0.85)))
		btn.add_theme_stylebox_override("hover", _make_btn_style(Color(0.137, 0.169, 0.227, 0.96), COL_BRASS))
		btn.add_theme_stylebox_override("pressed", _make_btn_style(Color(0.102, 0.129, 0.176, 0.98), COL_BRASS))
		btn.add_theme_color_override("font_color", COL_TEXT)
		btn.add_theme_color_override("font_hover_color", COL_BRASS_HI)
		btn.add_theme_color_override("font_pressed_color", COL_BRASS)

func _build_ui() -> void:
	# Full-bleed painterly Mexican Key Art canvas.
	var bg_clip := Control.new()
	bg_clip.set_anchors_preset(Control.PRESET_FULL_RECT)
	bg_clip.clip_contents = true
	bg_clip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(bg_clip)

	_bg_art = TextureRect.new()
	_bg_art.texture = KEYART_HERO
	_bg_art.set_anchors_preset(Control.PRESET_FULL_RECT)
	_bg_art.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_bg_art.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	_bg_art.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	_bg_art.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bg_clip.add_child(_bg_art)

	# Left subtle obsidian gradient scrim so the menu frame anchors warmly into the painting.
	var grad := Gradient.new()
	grad.offsets = PackedFloat32Array([0.0, 0.55, 1.0])
	grad.colors = PackedColorArray([
		Color(0.035, 0.047, 0.067, 0.78),
		Color(0.035, 0.047, 0.067, 0.34),
		Color(0.035, 0.047, 0.067, 0.0),
	])
	var grad_tex := GradientTexture2D.new()
	grad_tex.gradient = grad
	grad_tex.width = 580
	grad_tex.height = 8
	grad_tex.fill_from = Vector2(0.0, 0.5)
	grad_tex.fill_to = Vector2(1.0, 0.5)

	var scrim := TextureRect.new()
	scrim.texture = grad_tex
	scrim.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	scrim.stretch_mode = TextureRect.STRETCH_SCALE
	scrim.set_anchors_preset(Control.PRESET_LEFT_WIDE)
	scrim.offset_right = 580.0
	scrim.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(scrim)

	# EU5-inspired ornate left vertical slate-and-brass column (`364 px` wide).
	var column_panel := PanelContainer.new()
	column_panel.set_anchors_preset(Control.PRESET_LEFT_WIDE)
	column_panel.offset_left = 44.0
	column_panel.offset_top = 24.0
	column_panel.offset_right = 408.0
	column_panel.offset_bottom = -24.0
	var col_sb := StyleBoxFlat.new()
	col_sb.bg_color = Color(0.055, 0.071, 0.098, 0.92)
	col_sb.border_color = Color(0.776, 0.631, 0.357, 0.85)
	col_sb.set_border_width_all(2)
	col_sb.set_corner_radius_all(4)
	col_sb.content_margin_left = 22.0
	col_sb.content_margin_right = 22.0
	col_sb.content_margin_top = 24.0
	col_sb.content_margin_bottom = 20.0
	column_panel.add_theme_stylebox_override("panel", col_sb)
	add_child(column_panel)

	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 10)
	column_panel.add_child(col)

	var hero := TextureRect.new()
	hero.texture = LOGO_HERO
	hero.custom_minimum_size = Vector2(316.0, 134.0)
	hero.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	hero.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	hero.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	col.add_child(hero)

	_subtitle_lbl = Label.new()
	_subtitle_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_subtitle_lbl.add_theme_font_size_override("font_size", 11)
	_subtitle_lbl.add_theme_color_override("font_color", COL_BRASS_HI)
	col.add_child(_subtitle_lbl)

	var rule := ColorRect.new()
	rule.custom_minimum_size = Vector2(0.0, 1.0)
	rule.color = Color(0.851, 0.608, 0.220, 0.60)
	col.add_child(rule)

	var top_sp := Control.new()
	top_sp.custom_minimum_size = Vector2(0.0, 10.0)
	col.add_child(top_sp)

	_continue_btn = Button.new()
	_continue_btn.expand_icon = true
	_continue_btn.pressed.connect(func() -> void:
		if not _latest_save_slot.is_empty():
			continue_requested.emit(_latest_save_slot)
	)
	col.add_child(_continue_btn)

	_new_btn = Button.new()
	_new_btn.pressed.connect(func() -> void: new_campaign_requested.emit())
	col.add_child(_new_btn)

	_load_btn = Button.new()
	_load_btn.pressed.connect(func() -> void: load_game_requested.emit())
	col.add_child(_load_btn)

	var mid_sp := Control.new()
	mid_sp.size_flags_vertical = Control.SIZE_EXPAND_FILL
	col.add_child(mid_sp)

	var lower_rule := ColorRect.new()
	lower_rule.custom_minimum_size = Vector2(0.0, 1.0)
	lower_rule.color = Color(0.851, 0.608, 0.220, 0.32)
	col.add_child(lower_rule)

	_settings_btn = Button.new()
	_settings_btn.pressed.connect(func() -> void: settings_requested.emit())
	col.add_child(_settings_btn)

	_quit_btn = Button.new()
	_quit_btn.pressed.connect(func() -> void: quit_requested.emit())
	col.add_child(_quit_btn)

	var lang_row := HBoxContainer.new()
	lang_row.alignment = BoxContainer.ALIGNMENT_CENTER
	col.add_child(lang_row)

	_lang_btn = Button.new()
	_lang_btn.custom_minimum_size = Vector2(116.0, 30.0)
	_lang_btn.focus_mode = Control.FOCUS_NONE
	_lang_btn.pressed.connect(func() -> void: UiStore.toggle_language())
	lang_row.add_child(_lang_btn)

	# Top-right EU5-style studio crests + Version/Checksum plaque.
	var tr_stack := VBoxContainer.new()
	tr_stack.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	tr_stack.offset_left = -320.0
	tr_stack.offset_top = 20.0
	tr_stack.offset_right = -24.0
	tr_stack.offset_bottom = 148.0
	tr_stack.add_theme_constant_override("separation", 8)
	tr_stack.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(tr_stack)

	var crests_panel := PanelContainer.new()
	var csb := StyleBoxFlat.new()
	csb.bg_color = Color(0.055, 0.071, 0.098, 0.84)
	csb.border_color = Color(0.776, 0.631, 0.357, 0.55)
	csb.set_border_width_all(1)
	csb.set_corner_radius_all(3)
	csb.content_margin_left = 12.0
	csb.content_margin_right = 12.0
	csb.content_margin_top = 4.0
	csb.content_margin_bottom = 4.0
	crests_panel.add_theme_stylebox_override("panel", csb)
	tr_stack.add_child(crests_panel)

	var crests := HBoxContainer.new()
	crests.alignment = BoxContainer.ALIGNMENT_CENTER
	crests.add_theme_constant_override("separation", 14)
	crests_panel.add_child(crests)

	var kuro_crest := TextureRect.new()
	kuro_crest.texture = LOGO_KURO
	kuro_crest.custom_minimum_size = Vector2(126.0, 44.0)
	kuro_crest.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	kuro_crest.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	kuro_crest.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	crests.add_child(kuro_crest)

	var csep := ColorRect.new()
	csep.custom_minimum_size = Vector2(1.0, 26.0)
	csep.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	csep.color = Color(0.851, 0.608, 0.220, 0.40)
	crests.add_child(csep)

	var devand_crest := TextureRect.new()
	devand_crest.texture = LOGO_DEVAND
	devand_crest.custom_minimum_size = Vector2(126.0, 44.0)
	devand_crest.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	devand_crest.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	devand_crest.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	crests.add_child(devand_crest)

	var plaque := PanelContainer.new()
	var psb := StyleBoxFlat.new()
	psb.bg_color = Color(0.055, 0.071, 0.098, 0.84)
	psb.border_color = Color(0.776, 0.631, 0.357, 0.55)
	psb.set_border_width_all(1)
	psb.set_corner_radius_all(3)
	psb.content_margin_left = 12.0
	psb.content_margin_right = 12.0
	psb.content_margin_top = 6.0
	psb.content_margin_bottom = 6.0
	plaque.add_theme_stylebox_override("panel", psb)
	tr_stack.add_child(plaque)

	var pv := VBoxContainer.new()
	pv.add_theme_constant_override("separation", 2)
	plaque.add_child(pv)

	_version_lbl = Label.new()
	_version_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_version_lbl.add_theme_font_size_override("font_size", 11)
	_version_lbl.add_theme_color_override("font_color", COL_TEXT)
	pv.add_child(_version_lbl)

	_checksum_lbl = Label.new()
	_checksum_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_checksum_lbl.add_theme_font_size_override("font_size", 11)
	_checksum_lbl.add_theme_color_override("font_color", COL_MUTED)
	pv.add_child(_checksum_lbl)

func _process(delta: float) -> void:
	if not visible or _bg_art == null or UiStore.reduced_motion:
		return
	_drift_time += delta
	var s := 1.025 + 0.015 * sin(_drift_time * 0.14)
	_bg_art.pivot_offset = _bg_art.size * 0.5
	_bg_art.scale = Vector2(s, s)

func open_menu() -> void:
	visible = true
	_drift_time = 0.0
	if _bg_art != null:
		_bg_art.scale = Vector2.ONE
	refresh_menu()

func refresh_menu() -> void:
	var saves: Array = UiStore.list_saves()
	var has_save := not saves.is_empty()
	_subtitle_lbl.text = UiStore.tr_key("menu_subtitle")

	if has_save:
		var latest: Dictionary = saves[0]
		_latest_save_slot = str(latest.get("slot_name", "manual"))
		var bkey := str(latest.get("player_bloc_key", "bloc_northeast"))
		var bname := UiStore.tr_key(bkey)
		var sdate := str(latest.get("sim_date", "1900-01-01"))
		_continue_btn.visible = true
		_continue_btn.icon = EMBLEMS.get(bkey, EMBLEMS["bloc_northeast"])
		_continue_btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		_continue_btn.text = "%s  ·  %s (%s)" % [UiStore.tr_key("menu_continue"), bname, sdate]
		_skin_button(_continue_btn, "gold")
		_continue_btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		_skin_button(_new_btn, "default")
	else:
		_latest_save_slot = ""
		_continue_btn.visible = false
		_skin_button(_new_btn, "gold")

	_new_btn.text = UiStore.tr_key("menu_new_campaign")
	_load_btn.text = UiStore.tr_key("menu_load_game")
	_load_btn.disabled = not has_save
	_settings_btn.text = UiStore.tr_key("menu_settings")
	_quit_btn.text = UiStore.tr_key("menu_quit")
	_skin_button(_load_btn, "default")
	_skin_button(_settings_btn, "slate_blue")
	_skin_button(_quit_btn, "crimson")

	_lang_btn.text = "EN | ES" if UiStore.current_lang == "en" else "ES | EN"
	_update_version_plaque()

func _update_version_plaque() -> void:
	if _version_lbl == null or _checksum_lbl == null:
		return
	var chk := str(UiStore.top_bar_cache.get("checksum", "--------"))
	if chk.length() > 8:
		chk = chk.substr(0, 8)
	_version_lbl.text = "Total Horizon  ·  v0.1.0 (Mexico MVP)"
	_checksum_lbl.text = "BLAKE3  %s" % chk
