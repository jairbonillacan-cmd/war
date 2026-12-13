extends ColorRect

## Unified EU5-Style Branded Boot Splash (BRAND_BIBLE.md):
## Pure obsidian lockup featuring Total Horizon crest above paired Devand Studios & Kuro Engine emblems.

signal splash_finished

const LOGO_DEVAND: Texture2D = preload("res://assets/brand/logos/devand_studio_logo.png")
const LOGO_KURO: Texture2D = preload("res://assets/brand/logos/kuro_engine_badge.png")
const LOGO_HERO: Texture2D = preload("res://assets/brand/logos/total_horizon_logo_hero.png")

const COL_BG := Color(0.039, 0.047, 0.063, 1.0)
const COL_BRASS := Color(0.851, 0.608, 0.220, 0.85)
const COL_MUTED := Color(0.651, 0.706, 0.769, 0.72)
const TOTAL_DURATION: float = 2.1

var _elapsed: float = 0.0
var _auto_advance: bool = true
var _lockup_box: VBoxContainer = null
var _hint_lbl: Label = null

func _ready() -> void:
	visible = false
	color = COL_BG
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

	_lockup_box = VBoxContainer.new()
	_lockup_box.alignment = BoxContainer.ALIGNMENT_CENTER
	_lockup_box.add_theme_constant_override("separation", 24)
	center.add_child(_lockup_box)

	var hero := TextureRect.new()
	hero.texture = LOGO_HERO
	hero.custom_minimum_size = Vector2(720.0, 270.0)
	hero.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	hero.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	hero.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	_lockup_box.add_child(hero)

	var divider := ColorRect.new()
	divider.custom_minimum_size = Vector2(300.0, 1.0)
	divider.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	divider.color = COL_BRASS
	_lockup_box.add_child(divider)

	var studios := HBoxContainer.new()
	studios.alignment = BoxContainer.ALIGNMENT_CENTER
	studios.add_theme_constant_override("separation", 36)
	_lockup_box.add_child(studios)

	var devand := TextureRect.new()
	devand.texture = LOGO_DEVAND
	devand.custom_minimum_size = Vector2(260.0, 108.0)
	devand.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	devand.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	devand.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	studios.add_child(devand)

	var vsep := ColorRect.new()
	vsep.custom_minimum_size = Vector2(1.0, 56.0)
	vsep.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	vsep.color = Color(0.851, 0.608, 0.220, 0.45)
	studios.add_child(vsep)

	var kuro := TextureRect.new()
	kuro.texture = LOGO_KURO
	kuro.custom_minimum_size = Vector2(240.0, 96.0)
	kuro.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	kuro.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	kuro.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	studios.add_child(kuro)

	_hint_lbl = Label.new()
	_hint_lbl.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	_hint_lbl.offset_top = -40.0
	_hint_lbl.offset_bottom = -14.0
	_hint_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_hint_lbl.add_theme_font_size_override("font_size", 12)
	_hint_lbl.add_theme_color_override("font_color", COL_MUTED)
	add_child(_hint_lbl)

func _refresh_l10n() -> void:
	if _hint_lbl != null:
		_hint_lbl.text = UiStore.tr_key("splash_skip_hint")

func start_sequence() -> void:
	_auto_advance = true
	_elapsed = 0.0
	visible = true
	_refresh_l10n()
	if _lockup_box != null:
		_lockup_box.modulate.a = 1.0 if UiStore.reduced_motion else 0.0

## Deterministic helper for live Vulkan captures.
func show_stage_static(_idx: int = 2) -> void:
	_auto_advance = false
	_elapsed = 1.0
	visible = true
	_refresh_l10n()
	if _lockup_box != null:
		_lockup_box.modulate.a = 1.0

func _process(delta: float) -> void:
	if not visible or not _auto_advance:
		return
	_elapsed += delta
	var fade_in := clampf(_elapsed / 0.40, 0.0, 1.0)
	var fade_out := clampf((TOTAL_DURATION - _elapsed) / 0.35, 0.0, 1.0)
	if _lockup_box != null:
		_lockup_box.modulate.a = 1.0 if UiStore.reduced_motion else minf(fade_in, fade_out)
	if _elapsed >= TOTAL_DURATION:
		_finish()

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
