extends Control

## Tier 3 — Collapsible Bottom Live News Ticker & [L] History Drawer (NEWS_AND_EVENTS_SYSTEM.md §4).
## Non-blocking, click-to-pan to event focus location, stays clear of bottom-right Map Mode Bar.

const COL_BG := Color(0.067, 0.086, 0.118, 0.90)
const COL_BORDER := Color(0.270, 0.330, 0.420, 0.85)
const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)

@export var camera_path: NodePath

var _cam: Camera3D = null
var _log_open: bool = false
var _latest_loc: int = -1
var _headline_btn: Button = null
var _log_btn: Button = null
var _log_panel: PanelContainer = null
var _log_box: VBoxContainer = null
var _bar_panel: PanelContainer = null

func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	if not camera_path.is_empty():
		_cam = get_node_or_null(camera_path) as Camera3D
	_build_ui()
	UiStore.events_updated.connect(func(_e: Dictionary, _v: int) -> void: _refresh())
	UiStore.language_changed.connect(func(_l: String) -> void: _refresh())
	UiStore.drawer_state_changed.connect(_on_drawer_state_changed)
	_refresh()

func _on_drawer_state_changed(is_open: bool) -> void:
	var left_x := 488.0 if is_open else 68.0
	if _bar_panel != null:
		_bar_panel.offset_left = left_x
		_bar_panel.offset_right = left_x + 612.0
	if _log_panel != null:
		_log_panel.offset_left = left_x
		_log_panel.offset_right = left_x + 612.0

func _bar_style() -> StyleBoxFlat:
	var st := StyleBoxFlat.new()
	st.bg_color = COL_BG
	st.border_width_left = 1
	st.border_width_top = 1
	st.border_width_right = 1
	st.border_color = COL_BORDER
	st.corner_radius_top_left = 3
	st.corner_radius_top_right = 3
	st.content_margin_left = 10.0
	st.content_margin_right = 8.0
	st.content_margin_top = 3.0
	st.content_margin_bottom = 3.0
	return st

func _build_ui() -> void:
	var bar := PanelContainer.new()
	_bar_panel = bar
	bar.anchor_left = 0.0
	bar.anchor_right = 0.0
	bar.anchor_top = 1.0
	bar.anchor_bottom = 1.0
	bar.offset_left = 68.0
	bar.offset_top = -58.0
	bar.offset_right = 680.0
	bar.offset_bottom = -30.0
	bar.mouse_filter = Control.MOUSE_FILTER_STOP
	bar.add_theme_stylebox_override("panel", _bar_style())
	add_child(bar)

	var hbox := HBoxContainer.new()
	hbox.add_theme_constant_override("separation", 8)
	bar.add_child(hbox)

	var dot := Label.new()
	dot.text = "●"
	dot.add_theme_font_size_override("font_size", 10)
	dot.add_theme_color_override("font_color", COL_BRASS)
	hbox.add_child(dot)

	_headline_btn = Button.new()
	_headline_btn.flat = true
	_headline_btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	_headline_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_headline_btn.clip_text = true
	_headline_btn.add_theme_font_size_override("font_size", 12)
	_headline_btn.add_theme_color_override("font_color", COL_TEXT)
	_headline_btn.pressed.connect(func() -> void: _pan_to(_latest_loc))
	hbox.add_child(_headline_btn)

	_log_btn = Button.new()
	_log_btn.toggle_mode = true
	_log_btn.custom_minimum_size = Vector2(78.0, 22.0)
	_log_btn.add_theme_font_size_override("font_size", 11)
	_log_btn.pressed.connect(func() -> void: _toggle_log())
	hbox.add_child(_log_btn)

	_log_panel = PanelContainer.new()
	_log_panel.visible = false
	_log_panel.anchor_top = 1.0
	_log_panel.anchor_bottom = 1.0
	_log_panel.offset_left = 68.0
	_log_panel.offset_top = -238.0
	_log_panel.offset_right = 680.0
	_log_panel.offset_bottom = -62.0
	_log_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_log_panel.add_theme_stylebox_override("panel", _bar_style())
	add_child(_log_panel)

	var scroll := ScrollContainer.new()
	_log_panel.add_child(scroll)
	_log_box = VBoxContainer.new()
	_log_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_log_box.add_theme_constant_override("separation", 4)
	scroll.add_child(_log_box)

func _toggle_log() -> void:
	_log_open = not _log_open
	_log_panel.visible = _log_open
	_log_btn.set_pressed_no_signal(_log_open)

func _pan_to(loc_id: int) -> void:
	if loc_id < 0:
		return
	UiStore.select_location(loc_id)
	if _cam != null and _cam.has_method("pan_to_location"):
		_cam.call("pan_to_location", loc_id)

func _refresh() -> void:
	_log_btn.text = UiStore.tr_key("ticker_log_btn")
	var ticker: Array = UiStore.events_cache.get("ticker", [])
	if ticker.is_empty():
		_latest_loc = -1
		_headline_btn.text = UiStore.tr_key("ticker_empty")
		_headline_btn.add_theme_color_override("font_color", COL_MUTED)
		return

	var first: Dictionary = ticker[0]
	_latest_loc = int(first.get("focus_location", -1))
	_headline_btn.text = "[%s]  %s" % [str(first.get("date_text", "")), UiStore.tr_key(str(first.get("headline_key", "")))]
	_headline_btn.add_theme_color_override("font_color", COL_TEXT)

	for ch in _log_box.get_children():
		ch.queue_free()
	for entry in ticker:
		if not (entry is Dictionary):
			continue
		var loc: int = int(entry.get("focus_location", -1))
		var row := Button.new()
		row.flat = true
		row.alignment = HORIZONTAL_ALIGNMENT_LEFT
		row.text = "[%s]  %s" % [str(entry.get("date_text", "")), UiStore.tr_key(str(entry.get("headline_key", "")))]
		row.add_theme_font_size_override("font_size", 11)
		row.pressed.connect(func() -> void: _pan_to(loc))
		_log_box.add_child(row)

func _unhandled_key_input(event: InputEvent) -> void:
	if not (event is InputEventKey):
		return
	var ke := event as InputEventKey
	if not ke.pressed or ke.echo or ke.ctrl_pressed or ke.alt_pressed:
		return
	var focused := get_viewport().gui_get_focus_owner()
	if focused is LineEdit or focused is TextEdit:
		return
	if ke.keycode == KEY_L:
		_toggle_log()
		get_viewport().set_input_as_handled()
