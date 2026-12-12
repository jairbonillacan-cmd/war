extends Control

signal toggle_console_requested

@onready var date_label: Label = %DateLabel
@onready var money_label: Label = %MoneyLabel
@onready var material_label: Label = %MaterialLabel
@onready var manpower_label: Label = %ManpowerLabel
@onready var stability_label: Label = %StabilityLabel
@onready var pp_label: Label = %PpLabel
@onready var observe_badge: Label = %ObserveBadge
@onready var perf_label: Label = %PerfLabel
@onready var checksum_label: Label = %ChecksumLabel
@onready var pause_btn: Button = %PauseBtn
@onready var speed_buttons: Array[Button] = [
	%Speed1Btn,
	%Speed2Btn,
	%Speed3Btn,
	%Speed4Btn,
	%Speed5Btn,
]

var _last_fps_update_ms: int = 0
var _last_tick_us: int = 0

func _ready() -> void:
	pause_btn.pressed.connect(func(): UiStore.toggle_pause())
	for idx in range(speed_buttons.size()):
		var spd := idx + 1
		speed_buttons[idx].pressed.connect(func(): UiStore.set_speed(spd))
	%DebugBtn.pressed.connect(func(): toggle_console_requested.emit())

	UiStore.top_bar_updated.connect(_on_top_bar_updated)
	if not UiStore.top_bar_cache.is_empty():
		_on_top_bar_updated(UiStore.top_bar_cache)

func _process(_delta: float) -> void:
	var now_ms := Time.get_ticks_msec()
	if now_ms - _last_fps_update_ms >= 200:
		_last_fps_update_ms = now_ms
		var fps := Engine.get_frames_per_second()
		perf_label.text = "FPS: %d  |  Tick: %d us" % [fps, _last_tick_us]

func _on_top_bar_updated(data: Dictionary) -> void:
	if data.is_empty():
		return
	date_label.text = str(data.get("date", "1900-01-01"))
	money_label.text = "Dinero: %d" % int(data.get("money", 0))
	material_label.text = "Material: %d" % int(data.get("material", 0))
	manpower_label.text = "Manpower: %d" % int(data.get("manpower", 0))
	stability_label.text = "Estabilidad: %d%%" % int(data.get("stability", 0))
	pp_label.text = "PP: %d" % int(data.get("political_power", 0))

	var is_paused: bool = bool(data.get("paused", true))
	var spd: int = int(data.get("speed", 0))
	pause_btn.button_pressed = is_paused
	for idx in range(speed_buttons.size()):
		speed_buttons[idx].button_pressed = (not is_paused) and (spd == idx + 1)

	observe_badge.visible = bool(data.get("observe_mode", false))
	_last_tick_us = int(data.get("last_tick_us", 0))
	checksum_label.text = "CHK: %s" % str(data.get("checksum", "--------"))
