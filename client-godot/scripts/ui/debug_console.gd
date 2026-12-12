extends PanelContainer

@onready var output_label: RichTextLabel = %OutputLog
@onready var cmd_input: LineEdit = %CommandInput

var _local_lines: Array[String] = []
var _engine_lines: PackedStringArray = PackedStringArray()
var _history: Array[String] = []
var _history_idx: int = -1

func _ready() -> void:
	visible = false
	cmd_input.text_submitted.connect(_on_command_submitted)
	%RunBtn.pressed.connect(func(): _on_command_submitted(cmd_input.text))
	%CloseBtn.pressed.connect(func(): visible = false)

	UiStore.console_updated.connect(_on_console_updated)
	if not UiStore.console_lines_cache.is_empty():
		_on_console_updated(UiStore.console_lines_cache)

func toggle_console() -> void:
	visible = not visible
	if visible:
		cmd_input.grab_focus()
		cmd_input.caret_column = cmd_input.text.length()

func _input(event: InputEvent) -> void:
	if not visible or not cmd_input.has_focus():
		return
	if event is InputEventKey and event.pressed and not event.echo:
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
	_redraw()

func _redraw() -> void:
	var combined := PackedStringArray()
	for l in _engine_lines:
		combined.append(l)
	if not _local_lines.is_empty():
		combined.append("--- Local ---")
		for l in _local_lines:
			combined.append(l)
	output_label.text = "\n".join(combined)
	output_label.scroll_to_line(max(0, output_label.get_line_count() - 1))
