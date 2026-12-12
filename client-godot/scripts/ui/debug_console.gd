extends PanelContainer

@onready var output_label: RichTextLabel = %OutputLog
@onready var cmd_input: LineEdit = %CommandInput
@onready var close_btn: Button = %CloseBtn
@onready var run_btn: Button = %RunBtn

var _local_lines: Array[String] = []
var _engine_lines: PackedStringArray = PackedStringArray()
var _history: Array[String] = []
var _history_idx: int = -1
var _dirty: bool = false
var _redraw_count: int = 0

func _ready() -> void:
	visible = false
	close_btn.focus_mode = Control.FOCUS_NONE
	run_btn.focus_mode = Control.FOCUS_NONE
	close_btn.tooltip_text = UiStore.tr_key("ui_close")

	cmd_input.text_submitted.connect(_on_command_submitted)
	run_btn.pressed.connect(func(): _on_command_submitted(cmd_input.text))
	close_btn.pressed.connect(func(): visible = false)
	visibility_changed.connect(_on_visibility_changed)

	UiStore.console_updated.connect(_on_console_updated)
	UiStore.language_changed.connect(func(_lang: String): close_btn.tooltip_text = UiStore.tr_key("ui_close"))
	UiStore.set_console_visible(false)

	if not UiStore.console_lines_cache.is_empty():
		_engine_lines = UiStore.console_lines_cache
		_dirty = true

func toggle_console() -> void:
	visible = not visible
	if visible:
		cmd_input.grab_focus()
		cmd_input.caret_column = cmd_input.text.length()

func get_redraw_count() -> int:
	return _redraw_count

func _on_visibility_changed() -> void:
	UiStore.set_console_visible(visible)
	if visible and _dirty:
		_dirty = false
		_redraw()

func _input(event: InputEvent) -> void:
	if not visible:
		return
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_ESCAPE:
			visible = false
			get_viewport().set_input_as_handled()
			return
		if not cmd_input.has_focus():
			return
		if event.keycode == KEY_UP and not _history.is_empty():
			_history_idx = clampi(_history_idx - 1, 0, _history.size() - 1)
			cmd_input.text = _history[_history_idx]
			cmd_input.caret_column = cmd_input.text.length()
			get_viewport().set_input_as_handled()
		elif event.keycode == KEY_DOWN and not _history.is_empty():
			_history_idx = clampi(_history_idx + 1, 0, _history.size())
			cmd_input.text = "" if _history_idx >= _history.size() else _history[_history_idx]
			cmd_input.caret_column = cmd_input.text.length()
			get_viewport().set_input_as_handled()

func _on_command_submitted(raw_text: String) -> void:
	var trimmed := raw_text.strip_edges()
	cmd_input.clear()
	if trimmed.is_empty():
		return
	_history.append(trimmed)
	_history_idx = _history.size()

	if trimmed.to_lower() == "clear":
		_local_lines.clear()
		_redraw()
		return

	_local_lines.append("> " + trimmed)
	var reply := UiStore.exec_debug_command(trimmed)
	if not reply.is_empty():
		_local_lines.append(reply)
	if _local_lines.size() > 64:
		_local_lines = _local_lines.slice(_local_lines.size() - 64)
	_redraw()

func _on_console_updated(lines: PackedStringArray) -> void:
	_engine_lines = lines
	if not visible:
		_dirty = true
		return
	_dirty = false
	_redraw()

func _redraw() -> void:
	_redraw_count += 1
	var combined := PackedStringArray()
	for l in _engine_lines:
		combined.append(l)
	if not _local_lines.is_empty():
		combined.append("--- Local ---")
		for l in _local_lines:
			combined.append(l)
	var next_text := "\n".join(combined)
	if output_label.text != next_text:
		output_label.text = next_text
	output_label.scroll_to_line(max(0, output_label.get_line_count() - 1))
