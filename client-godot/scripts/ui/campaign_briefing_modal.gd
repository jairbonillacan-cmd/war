extends ColorRect

## EU5-Inspired Campaign Start Historical Briefing Modal:
## Opens once on New Campaign entry with painted Mexican war-room header, player bloc emblem,
## concise 1900 Fragmented Mexico context, 3 MVP objectives, and "Don't show again" toggle.

signal briefing_closed

const HEADER_TEX: Texture2D = preload("res://assets/brand/keyart/briefing_header_mexico.png")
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
const COL_TEXT := Color(0.935, 0.925, 0.895, 1.0)
const COL_MUTED := Color(0.72, 0.76, 0.82, 1.0)

var suppress_future: bool = false
var _bloc_key: String = "bloc_northeast"
var _emblem_rect: TextureRect = null
var _title_lbl: Label = null
var _bloc_lbl: Label = null
var _context_lbl: Label = null
var _goals_hdr: Label = null
var _goal_lbls: Array[Label] = []
var _dont_show_chk: CheckBox = null
var _begin_btn: Button = null

func _ready() -> void:
	visible = false
	color = Color(0.025, 0.035, 0.055, 0.68)
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build_ui()
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			_refresh_l10n()
	)

func _build_ui() -> void:
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)

	var card := PanelContainer.new()
	card.custom_minimum_size = Vector2(620.0, 0.0)
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.062, 0.078, 0.108, 0.97)
	sb.border_color = COL_BRASS
	sb.set_border_width_all(2)
	sb.set_corner_radius_all(4)
	sb.set_content_margin_all(0.0)
	card.add_theme_stylebox_override("panel", sb)
	center.add_child(card)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 0)
	card.add_child(vbox)

	# Painted war-room illustration header.
	var hdr := Control.new()
	hdr.custom_minimum_size = Vector2(616.0, 178.0)
	hdr.clip_contents = true
	vbox.add_child(hdr)

	var img := TextureRect.new()
	img.texture = HEADER_TEX
	img.set_anchors_preset(Control.PRESET_FULL_RECT)
	img.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	img.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	img.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	hdr.add_child(img)

	var grad := Gradient.new()
	grad.offsets = PackedFloat32Array([0.0, 0.55, 1.0])
	grad.colors = PackedColorArray([Color(0.04, 0.05, 0.08, 0.25), Color(0.04, 0.05, 0.08, 0.58), Color(0.062, 0.078, 0.108, 0.98)])
	var gtex := GradientTexture2D.new()
	gtex.gradient = grad
	gtex.width = 8
	gtex.height = 178
	gtex.fill_from = Vector2(0.5, 0.0)
	gtex.fill_to = Vector2(0.5, 1.0)
	var scrim := TextureRect.new()
	scrim.texture = gtex
	scrim.set_anchors_preset(Control.PRESET_FULL_RECT)
	scrim.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	scrim.stretch_mode = TextureRect.STRETCH_SCALE
	hdr.add_child(scrim)

	var hdr_row := HBoxContainer.new()
	hdr_row.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	hdr_row.offset_left = 20.0
	hdr_row.offset_right = -20.0
	hdr_row.offset_top = -84.0
	hdr_row.offset_bottom = -12.0
	hdr_row.add_theme_constant_override("separation", 14)
	hdr.add_child(hdr_row)

	_emblem_rect = TextureRect.new()
	_emblem_rect.custom_minimum_size = Vector2(68.0, 68.0)
	_emblem_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_emblem_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_emblem_rect.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	hdr_row.add_child(_emblem_rect)

	var htitles := VBoxContainer.new()
	htitles.alignment = BoxContainer.ALIGNMENT_CENTER
	htitles.add_theme_constant_override("separation", 2)
	hdr_row.add_child(htitles)

	_title_lbl = Label.new()
	_title_lbl.add_theme_font_size_override("font_size", 12)
	_title_lbl.add_theme_color_override("font_color", COL_BRASS_HI)
	htitles.add_child(_title_lbl)

	_bloc_lbl = Label.new()
	_bloc_lbl.add_theme_font_size_override("font_size", 22)
	_bloc_lbl.add_theme_color_override("font_color", COL_TEXT)
	htitles.add_child(_bloc_lbl)

	# Body content.
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 24)
	pad.add_theme_constant_override("margin_right", 24)
	pad.add_theme_constant_override("margin_top", 16)
	pad.add_theme_constant_override("margin_bottom", 20)
	vbox.add_child(pad)

	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 12)
	pad.add_child(body)

	_context_lbl = Label.new()
	_context_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_context_lbl.add_theme_font_size_override("font_size", 13)
	_context_lbl.add_theme_color_override("font_color", Color(0.86, 0.88, 0.92, 1.0))
	body.add_child(_context_lbl)

	body.add_child(HSeparator.new())

	_goals_hdr = Label.new()
	_goals_hdr.add_theme_font_size_override("font_size", 11)
	_goals_hdr.add_theme_color_override("font_color", COL_BRASS_HI)
	body.add_child(_goals_hdr)

	for _i in range(3):
		var gl := Label.new()
		gl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		gl.add_theme_font_size_override("font_size", 13)
		gl.add_theme_color_override("font_color", COL_TEXT)
		body.add_child(gl)
		_goal_lbls.append(gl)

	var foot := HBoxContainer.new()
	foot.add_theme_constant_override("separation", 12)
	body.add_child(foot)

	_dont_show_chk = CheckBox.new()
	_dont_show_chk.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_dont_show_chk.focus_mode = Control.FOCUS_NONE
	_dont_show_chk.toggled.connect(func(on: bool) -> void: suppress_future = on)
	foot.add_child(_dont_show_chk)

	_begin_btn = Button.new()
	_begin_btn.custom_minimum_size = Vector2(196.0, 40.0)
	_begin_btn.focus_mode = Control.FOCUS_NONE
	_begin_btn.add_theme_font_size_override("font_size", 14)
	var cta_n := StyleBoxFlat.new()
	cta_n.bg_color = Color(0.46, 0.31, 0.11, 0.96)
	cta_n.border_color = COL_BRASS_HI
	cta_n.set_border_width_all(2)
	cta_n.set_corner_radius_all(3)
	var cta_h := cta_n.duplicate() as StyleBoxFlat
	cta_h.bg_color = Color(0.58, 0.40, 0.14, 0.98)
	_begin_btn.add_theme_stylebox_override("normal", cta_n)
	_begin_btn.add_theme_stylebox_override("hover", cta_h)
	_begin_btn.add_theme_stylebox_override("pressed", cta_n)
	_begin_btn.add_theme_color_override("font_color", Color(0.99, 0.96, 0.88, 1.0))
	_begin_btn.pressed.connect(close_briefing)
	foot.add_child(_begin_btn)

func open_briefing(bloc_key: String = "") -> void:
	if not bloc_key.is_empty():
		_bloc_key = bloc_key
	else:
		_bloc_key = str(UiStore.top_bar_cache.get("player_bloc_key", "bloc_northeast"))
	_dont_show_chk.set_pressed_no_signal(suppress_future)
	visible = true
	_refresh_l10n()

func close_briefing() -> void:
	visible = false
	briefing_closed.emit()

func _refresh_l10n() -> void:
	_emblem_rect.texture = EMBLEMS.get(_bloc_key, EMBLEMS["bloc_northeast"])
	_title_lbl.text = UiStore.tr_key("briefing_title")
	_bloc_lbl.text = UiStore.tr_key(_bloc_key)
	_context_lbl.text = UiStore.tr_key("briefing_context")
	_goals_hdr.text = UiStore.tr_key("briefing_goals_hdr")
	for i in range(_goal_lbls.size()):
		_goal_lbls[i].text = "◆  " + UiStore.tr_key("briefing_goal_%d" % (i + 1))
	_dont_show_chk.text = UiStore.tr_key("briefing_dont_show")
	_begin_btn.text = UiStore.tr_key("briefing_begin_cta")

func _unhandled_key_input(event: InputEvent) -> void:
	if not visible or not (event is InputEventKey) or not event.pressed or event.echo:
		return
	if event.keycode == KEY_ESCAPE or event.keycode == KEY_ENTER or event.keycode == KEY_KP_ENTER:
		close_briefing()
		get_viewport().set_input_as_handled()
