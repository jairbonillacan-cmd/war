extends Control

## Branded Main Menu over Live 3D Globe (SCREEN_BLUEPRINTS.md §2, BRAND_BIBLE.md, T-22).
## Left 520px obsidian gradient scrim + 360px tactical menu column leaving 74% viewport to live Earth.

signal continue_requested(slot_name: String)
signal new_campaign_requested
signal load_game_requested
signal settings_requested
signal quit_requested

const LOGO_HERO: Texture2D = preload("res://assets/brand/logos/total_horizon_logo_hero.png")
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
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)

var _latest_save_slot: String = ""
var _subtitle_lbl: Label = null
var _continue_btn: Button = null
var _new_btn: Button = null
var _load_btn: Button = null
var _settings_btn: Button = null
var _quit_btn: Button = null
var _lang_btn: Button = null
var _version_lbl: Label = null
var _kuro_lbl: Label = null

func _ready() -> void:
	visible = false
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_build_ui()
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			refresh_menu()
	)
	UiStore.top_bar_updated.connect(func(_d: Dictionary) -> void:
		if visible:
			_update_version_footer()
	)

func _make_brass_cta_style(hover: bool) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = COL_BRASS_HI if hover else COL_BRASS
	sb.border_color = Color(0.98, 0.86, 0.58, 1.0) if hover else COL_BRASS_HI
	sb.set_border_width_all(1)
	sb.set_corner_radius_all(3)
	sb.content_margin_left = 16.0
	sb.content_margin_right = 16.0
	sb.content_margin_top = 8.0
	sb.content_margin_bottom = 8.0
	return sb

func _make_secondary_style(hover: bool) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.133, 0.165, 0.216, 0.94) if hover else Color(0.082, 0.102, 0.133, 0.90)
	sb.border_color = COL_BRASS if hover else Color(0.271, 0.329, 0.420, 0.85)
	sb.set_border_width_all(1)
	sb.set_corner_radius_all(3)
	sb.content_margin_left = 16.0
	sb.content_margin_right = 16.0
	sb.content_margin_top = 8.0
	sb.content_margin_bottom = 8.0
	return sb

func _apply_button_skin(btn: Button, is_primary: bool) -> void:
	btn.custom_minimum_size = Vector2(360.0, 44.0)
	btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	btn.focus_mode = Control.FOCUS_NONE
	btn.add_theme_font_size_override("font_size", 15)
	if is_primary:
		btn.add_theme_stylebox_override("normal", _make_brass_cta_style(false))
		btn.add_theme_stylebox_override("hover", _make_brass_cta_style(true))
		btn.add_theme_stylebox_override("pressed", _make_brass_cta_style(false))
		btn.add_theme_color_override("font_color", COL_VOID)
		btn.add_theme_color_override("font_hover_color", COL_VOID)
		btn.add_theme_color_override("font_pressed_color", COL_VOID)
	else:
		btn.add_theme_stylebox_override("normal", _make_secondary_style(false))
		btn.add_theme_stylebox_override("hover", _make_secondary_style(true))
		btn.add_theme_stylebox_override("pressed", _make_secondary_style(true))
		btn.add_theme_color_override("font_color", COL_TEXT)
		btn.add_theme_color_override("font_hover_color", COL_BRASS_HI)
		btn.add_theme_color_override("font_pressed_color", COL_BRASS)

func _build_ui() -> void:
	# Left 560px obsidian horizontal gradient scrim letting the live 3D Globe shine on the right 74%.
	var grad := Gradient.new()
	grad.offsets = PackedFloat32Array([0.0, 0.65, 1.0])
	grad.colors = PackedColorArray([
		Color(0.051, 0.067, 0.090, 0.96),
		Color(0.051, 0.067, 0.090, 0.78),
		Color(0.051, 0.067, 0.090, 0.0),
	])
	var grad_tex := GradientTexture2D.new()
	grad_tex.gradient = grad
	grad_tex.width = 560
	grad_tex.height = 8
	grad_tex.fill_from = Vector2(0.0, 0.5)
	grad_tex.fill_to = Vector2(1.0, 0.5)

	var scrim := TextureRect.new()
	scrim.texture = grad_tex
	scrim.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	scrim.stretch_mode = TextureRect.STRETCH_SCALE
	scrim.set_anchors_preset(Control.PRESET_LEFT_WIDE)
	scrim.offset_right = 560.0
	scrim.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(scrim)

	# Centered left menu column (`360px` wide, `64px` from left).
	var col_wrap := CenterContainer.new()
	col_wrap.set_anchors_preset(Control.PRESET_LEFT_WIDE)
	col_wrap.offset_left = 64.0
	col_wrap.offset_right = 444.0
	col_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(col_wrap)

	var col := VBoxContainer.new()
	col.custom_minimum_size = Vector2(360.0, 0.0)
	col.add_theme_constant_override("separation", 10)
	col_wrap.add_child(col)

	var hero := TextureRect.new()
	hero.texture = LOGO_HERO
	hero.custom_minimum_size = Vector2(360.0, 152.0)
	hero.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	hero.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	col.add_child(hero)

	_subtitle_lbl = Label.new()
	_subtitle_lbl.add_theme_font_size_override("font_size", 12)
	_subtitle_lbl.add_theme_color_override("font_color", COL_BRASS)
	col.add_child(_subtitle_lbl)

	var rule := ColorRect.new()
	rule.custom_minimum_size = Vector2(360.0, 1.0)
	rule.color = Color(0.851, 0.608, 0.220, 0.55)
	col.add_child(rule)

	var sp := Control.new()
	sp.custom_minimum_size = Vector2(0.0, 8.0)
	col.add_child(sp)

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

	_settings_btn = Button.new()
	_settings_btn.pressed.connect(func() -> void: settings_requested.emit())
	col.add_child(_settings_btn)

	_quit_btn = Button.new()
	_quit_btn.pressed.connect(func() -> void: quit_requested.emit())
	col.add_child(_quit_btn)

	# Bottom-left language toggle & version/checksum footer.
	var footer_l := VBoxContainer.new()
	footer_l.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	footer_l.offset_left = 64.0
	footer_l.offset_top = -84.0
	footer_l.offset_right = 440.0
	footer_l.offset_bottom = -20.0
	footer_l.add_theme_constant_override("separation", 6)
	add_child(footer_l)

	_lang_btn = Button.new()
	_lang_btn.custom_minimum_size = Vector2(96.0, 30.0)
	_lang_btn.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_lang_btn.focus_mode = Control.FOCUS_NONE
	_lang_btn.pressed.connect(func() -> void: UiStore.toggle_language())
	footer_l.add_child(_lang_btn)

	_version_lbl = Label.new()
	_version_lbl.add_theme_font_size_override("font_size", 11)
	_version_lbl.add_theme_color_override("font_color", COL_MUTED)
	footer_l.add_child(_version_lbl)

	# Bottom-right Kuro Engine badge.
	var footer_r := HBoxContainer.new()
	footer_r.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
	footer_r.offset_left = -280.0
	footer_r.offset_top = -62.0
	footer_r.offset_right = -24.0
	footer_r.offset_bottom = -18.0
	footer_r.alignment = BoxContainer.ALIGNMENT_END
	footer_r.add_theme_constant_override("separation", 10)
	add_child(footer_r)

	_kuro_lbl = Label.new()
	_kuro_lbl.add_theme_font_size_override("font_size", 11)
	_kuro_lbl.add_theme_color_override("font_color", COL_MUTED)
	footer_r.add_child(_kuro_lbl)

	var kuro_badge := TextureRect.new()
	kuro_badge.texture = LOGO_KURO
	kuro_badge.custom_minimum_size = Vector2(118.0, 38.0)
	kuro_badge.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	kuro_badge.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	footer_r.add_child(kuro_badge)

func open_menu() -> void:
	visible = true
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
		_continue_btn.text = "%s  ·  %s (%s)" % [UiStore.tr_key("menu_continue"), bname, sdate]
		_apply_button_skin(_continue_btn, true)
		_apply_button_skin(_new_btn, false)
	else:
		_latest_save_slot = ""
		_continue_btn.visible = false
		_apply_button_skin(_new_btn, true)

	_new_btn.text = UiStore.tr_key("menu_new_campaign")
	_load_btn.text = UiStore.tr_key("menu_load_game")
	_load_btn.disabled = not has_save
	_settings_btn.text = UiStore.tr_key("menu_settings")
	_quit_btn.text = UiStore.tr_key("menu_quit")
	_apply_button_skin(_load_btn, false)
	_apply_button_skin(_settings_btn, false)
	_apply_button_skin(_quit_btn, false)

	_lang_btn.text = "EN | ES" if UiStore.current_lang == "en" else "ES | EN"
	_kuro_lbl.text = UiStore.tr_key("menu_powered_by")
	_update_version_footer()

func _update_version_footer() -> void:
	if _version_lbl == null:
		return
	var chk := str(UiStore.top_bar_cache.get("checksum", "--------"))
	if chk.length() > 8:
		chk = chk.substr(0, 8)
	_version_lbl.text = "v0.1.0-mvp-mexico  ·  BLAKE3 %s" % chk
