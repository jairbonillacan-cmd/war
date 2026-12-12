extends ColorRect

## Branded Boot Splash Sequence (BRAND_BIBLE.md, T-22):
## Sequences Devand Studios -> Kuro Engine -> Total Horizon Hero Logo, skippable on click/key.

signal splash_finished

const LOGO_DEVAND: Texture2D = preload("res://assets/brand/logos/devand_studio_logo.png")
const LOGO_KURO: Texture2D = preload("res://assets/brand/logos/kuro_engine_badge.png")
const LOGO_HERO: Texture2D = preload("res://assets/brand/logos/total_horizon_logo_hero.png")

const COL_BG := Color(0.051, 0.067, 0.090, 1.0)
const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 0.85)

const STAGE_DURATIONS: Array[float] = [1.05, 1.05, 1.25]

var _stage_idx: int = 0
var _elapsed: float = 0.0
var _auto_advance: bool = true
var _logo_rect: TextureRect = null
var _tag_lbl: Label = null
var _hint_lbl: Label = null
var _accent_line: ColorRect = null

func _ready() -> void:
	visible = false
	color = COL_BG
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build_ui()
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			_apply_stage(_stage_idx)
	)

func _build_ui() -> void:
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)

	var vbox := VBoxContainer.new()
	vbox.alignment = BoxContainer.ALIGNMENT_CENTER
	vbox.add_theme_constant_override("separation", 18)
	center.add_child(vbox)

	_logo_rect = TextureRect.new()
	_logo_rect.custom_minimum_size = Vector2(520.0, 220.0)
	_logo_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_logo_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	vbox.add_child(_logo_rect)

	_accent_line = ColorRect.new()
	_accent_line.custom_minimum_size = Vector2(220.0, 2.0)
	_accent_line.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_accent_line.color = COL_BRASS
	vbox.add_child(_accent_line)

	_tag_lbl = Label.new()
	_tag_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_tag_lbl.add_theme_font_size_override("font_size", 15)
	_tag_lbl.add_theme_color_override("font_color", COL_BRASS)
	vbox.add_child(_tag_lbl)

	_hint_lbl = Label.new()
	_hint_lbl.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	_hint_lbl.offset_top = -44.0
	_hint_lbl.offset_bottom = -16.0
	_hint_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_hint_lbl.add_theme_font_size_override("font_size", 12)
	_hint_lbl.add_theme_color_override("font_color", COL_MUTED)
	add_child(_hint_lbl)

func start_sequence() -> void:
	_auto_advance = true
	_stage_idx = 0
	_elapsed = 0.0
	visible = true
	_apply_stage(0)

## Deterministic helper for live Vulkan release captures (`0=Devand, 1=Kuro, 2=Total Horizon`).
func show_stage_static(idx: int) -> void:
	_auto_advance = false
	_stage_idx = clampi(idx, 0, 2)
	_elapsed = 0.5
	visible = true
	_apply_stage(_stage_idx)
	_logo_rect.modulate.a = 1.0
	_tag_lbl.modulate.a = 1.0
	_accent_line.modulate.a = 1.0

func _apply_stage(idx: int) -> void:
	if _logo_rect == null:
		return
	match idx:
		0:
			_logo_rect.texture = LOGO_DEVAND
			_logo_rect.custom_minimum_size = Vector2(400.0, 180.0)
			_tag_lbl.text = UiStore.tr_key("splash_devand_tag")
		1:
			_logo_rect.texture = LOGO_KURO
			_logo_rect.custom_minimum_size = Vector2(440.0, 190.0)
			_tag_lbl.text = UiStore.tr_key("splash_kuro_tag")
		_:
			_logo_rect.texture = LOGO_HERO
			_logo_rect.custom_minimum_size = Vector2(600.0, 230.0)
			_tag_lbl.text = UiStore.tr_key("menu_subtitle")
	_hint_lbl.text = UiStore.tr_key("splash_skip_hint")

func _process(delta: float) -> void:
	if not visible or not _auto_advance:
		return
	_elapsed += delta
	var dur: float = STAGE_DURATIONS[_stage_idx]
	var fade_in := clampf(_elapsed / 0.25, 0.0, 1.0)
	var fade_out := clampf((dur - _elapsed) / 0.22, 0.0, 1.0)
	var alpha := 1.0 if UiStore.reduced_motion else minf(fade_in, fade_out)
	_logo_rect.modulate.a = alpha
	_tag_lbl.modulate.a = alpha
	_accent_line.modulate.a = alpha
	if _elapsed >= dur:
		_stage_idx += 1
		_elapsed = 0.0
		if _stage_idx >= STAGE_DURATIONS.size():
			_finish()
		else:
			_apply_stage(_stage_idx)

func _finish() -> void:
	visible = false
	splash_finished.emit()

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
