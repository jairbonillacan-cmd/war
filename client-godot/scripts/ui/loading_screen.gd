extends Control

## EU5-Style Painted Historical Loading Screen:
## Full-bleed Mexican campaign oil painting, top ornate historical quote scroll (EN/ES),
## top-right version plaque, and bottom brass progress bar. Instant click/key skip.

signal loading_finished

const LOADING_MURAL: Texture2D = preload("res://assets/brand/keyart/loading_mexico_campaign.png")
const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_BRASS_HI := Color(0.949, 0.761, 0.420, 1.0)
const COL_TEXT := Color(0.945, 0.925, 0.875, 1.0)
const COL_MUTED := Color(0.75, 0.78, 0.82, 0.90)
const LOAD_DURATION: float = 0.75
const QUOTE_COUNT: int = 5

var _elapsed: float = 0.0
var _auto_advance: bool = true
var _quote_idx: int = 0
var _quote_lbl: Label = null
var _author_lbl: Label = null
var _progress_bar: ProgressBar = null
var _progress_lbl: Label = null
var _version_lbl: Label = null

func _ready() -> void:
	visible = false
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build_ui()
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			_apply_quote(_quote_idx)
	)

func _build_ui() -> void:
	var bg := TextureRect.new()
	bg.texture = LOADING_MURAL
	bg.set_anchors_preset(Control.PRESET_FULL_RECT)
	bg.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	bg.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	bg.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(bg)

	# Subtle bottom readability band for progress bar.
	var bot_grad := Gradient.new()
	bot_grad.offsets = PackedFloat32Array([0.0, 1.0])
	bot_grad.colors = PackedColorArray([Color(0.03, 0.04, 0.06, 0.0), Color(0.03, 0.04, 0.06, 0.82)])
	var bot_tex := GradientTexture2D.new()
	bot_tex.gradient = bot_grad
	bot_tex.width = 8
	bot_tex.height = 160
	bot_tex.fill_from = Vector2(0.5, 0.0)
	bot_tex.fill_to = Vector2(0.5, 1.0)
	var bot_scrim := TextureRect.new()
	bot_scrim.texture = bot_tex
	bot_scrim.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	bot_scrim.offset_top = -160.0
	bot_scrim.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	bot_scrim.stretch_mode = TextureRect.STRETCH_SCALE
	bot_scrim.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(bot_scrim)

	# Top-center EU5-style Historical Quote Scroll.
	var scroll_wrap := CenterContainer.new()
	scroll_wrap.set_anchors_preset(Control.PRESET_TOP_WIDE)
	scroll_wrap.offset_top = 24.0
	scroll_wrap.offset_bottom = 132.0
	scroll_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(scroll_wrap)

	var scroll_panel := PanelContainer.new()
	scroll_panel.custom_minimum_size = Vector2(780.0, 0.0)
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.075, 0.086, 0.110, 0.92)
	sb.border_color = COL_BRASS
	sb.border_width_left = 4
	sb.border_width_right = 4
	sb.border_width_top = 1
	sb.border_width_bottom = 1
	sb.set_corner_radius_all(3)
	sb.content_margin_left = 28.0
	sb.content_margin_right = 28.0
	sb.content_margin_top = 14.0
	sb.content_margin_bottom = 14.0
	scroll_panel.add_theme_stylebox_override("panel", sb)
	scroll_wrap.add_child(scroll_panel)

	var sv := VBoxContainer.new()
	sv.add_theme_constant_override("separation", 6)
	scroll_panel.add_child(sv)

	_quote_lbl = Label.new()
	_quote_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_quote_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_quote_lbl.add_theme_font_size_override("font_size", 15)
	_quote_lbl.add_theme_color_override("font_color", COL_TEXT)
	sv.add_child(_quote_lbl)

	_author_lbl = Label.new()
	_author_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_author_lbl.add_theme_font_size_override("font_size", 12)
	_author_lbl.add_theme_color_override("font_color", COL_BRASS_HI)
	sv.add_child(_author_lbl)

	# Top-right compact version plaque.
	var plaque := PanelContainer.new()
	plaque.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	plaque.offset_left = -260.0
	plaque.offset_top = 20.0
	plaque.offset_right = -20.0
	plaque.offset_bottom = 66.0
	var psb := StyleBoxFlat.new()
	psb.bg_color = Color(0.055, 0.071, 0.098, 0.84)
	psb.border_color = Color(0.776, 0.631, 0.357, 0.55)
	psb.set_border_width_all(1)
	psb.set_corner_radius_all(3)
	psb.content_margin_left = 10.0
	psb.content_margin_right = 10.0
	psb.content_margin_top = 6.0
	psb.content_margin_bottom = 6.0
	plaque.add_theme_stylebox_override("panel", psb)
	add_child(plaque)

	_version_lbl = Label.new()
	_version_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_version_lbl.add_theme_font_size_override("font_size", 11)
	_version_lbl.add_theme_color_override("font_color", COL_MUTED)
	plaque.add_child(_version_lbl)

	# Bottom-wide brass-framed progress bar.
	var bar_box := Control.new()
	bar_box.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	bar_box.offset_left = 96.0
	bar_box.offset_right = -96.0
	bar_box.offset_top = -66.0
	bar_box.offset_bottom = -28.0
	add_child(bar_box)

	_progress_bar = ProgressBar.new()
	_progress_bar.set_anchors_preset(Control.PRESET_FULL_RECT)
	_progress_bar.min_value = 0.0
	_progress_bar.max_value = 100.0
	_progress_bar.show_percentage = false
	var bg_sb := StyleBoxFlat.new()
	bg_sb.bg_color = Color(0.06, 0.075, 0.105, 0.92)
	bg_sb.border_color = COL_BRASS
	bg_sb.set_border_width_all(1)
	bg_sb.set_corner_radius_all(3)
	var fill_sb := StyleBoxFlat.new()
	fill_sb.bg_color = Color(0.68, 0.48, 0.16, 0.96)
	fill_sb.set_corner_radius_all(2)
	_progress_bar.add_theme_stylebox_override("background", bg_sb)
	_progress_bar.add_theme_stylebox_override("fill", fill_sb)
	bar_box.add_child(_progress_bar)

	_progress_lbl = Label.new()
	_progress_lbl.set_anchors_preset(Control.PRESET_FULL_RECT)
	_progress_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_progress_lbl.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_progress_lbl.add_theme_font_size_override("font_size", 13)
	_progress_lbl.add_theme_color_override("font_color", COL_TEXT)
	bar_box.add_child(_progress_lbl)

func start_loading() -> void:
	_auto_advance = true
	_elapsed = 0.0
	_quote_idx = (_quote_idx + 1) % QUOTE_COUNT
	visible = true
	_apply_quote(_quote_idx)
	_set_progress(0.0)

## Deterministic helper for live Vulkan release captures.
func show_static(quote_idx: int = 0, pct: float = 68.0) -> void:
	_auto_advance = false
	_quote_idx = posmod(quote_idx, QUOTE_COUNT)
	visible = true
	_apply_quote(_quote_idx)
	_set_progress(pct)

func _apply_quote(idx: int) -> void:
	if _quote_lbl == null:
		return
	_quote_lbl.text = "\"%s\"" % UiStore.tr_key("loading_quote_%d" % idx)
	_author_lbl.text = "— %s" % UiStore.tr_key("loading_author_%d" % idx)
	var chk := str(UiStore.top_bar_cache.get("checksum", "--------"))
	if chk.length() > 8:
		chk = chk.substr(0, 8)
	_version_lbl.text = "Total Horizon v0.1.0  ·  %s" % chk

func _set_progress(pct: float) -> void:
	var clamped := clampf(pct, 0.0, 100.0)
	if _progress_bar != null:
		_progress_bar.value = clamped
	if _progress_lbl != null:
		_progress_lbl.text = UiStore.tr_key("loading_label_fmt").replace("{pct}", str(int(round(clamped))))

func _process(delta: float) -> void:
	if not visible or not _auto_advance:
		return
	_elapsed += delta
	var frac := clampf(_elapsed / LOAD_DURATION, 0.0, 1.0)
	_set_progress(frac * 100.0)
	if _elapsed >= LOAD_DURATION:
		_finish()

func _finish() -> void:
	visible = false
	loading_finished.emit()

func _gui_input(event: InputEvent) -> void:
	if not visible:
		return
	if event is InputEventMouseButton and event.pressed:
		_finish()
		accept_event()

func _input(event: InputEvent) -> void:
	if not visible:
		return
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode != KEY_F1:
			_finish()
			get_viewport().set_input_as_handled()
