extends Control

signal toggle_console_requested

@onready var brand_label: Label = %BrandLabel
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
@onready var lang_btn: Button = %LangBtn
@onready var debug_btn: Button = %DebugBtn
@onready var controls_hint_label: Label = %ControlsHintLabel

@onready var speed_buttons: Array[Button] = [
	%Speed1Btn,
	%Speed2Btn,
	%Speed3Btn,
	%Speed4Btn,
	%Speed5Btn,
]

@onready var map_mode_buttons: Array[Button] = [
	%ModePoliticalBtn,
	%ModeTerrainBtn,
	%ModeSupplyBtn,
]

var _last_fps_update_ms: int = 0
var _last_tick_us: int = 0

func _ready() -> void:
	pause_btn.pressed.connect(func(): UiStore.toggle_pause())
	for idx in range(speed_buttons.size()):
		var spd := idx + 1
		speed_buttons[idx].pressed.connect(func(): UiStore.set_speed(spd))
	for mode_idx in range(map_mode_buttons.size()):
		var m := mode_idx
		map_mode_buttons[mode_idx].pressed.connect(func(): UiStore.set_map_mode(m))

	lang_btn.pressed.connect(func(): UiStore.toggle_language())
	debug_btn.pressed.connect(func(): toggle_console_requested.emit())

	UiStore.top_bar_updated.connect(_on_top_bar_updated)
	UiStore.language_changed.connect(func(_lang: String): _apply_static_l10n())

	_apply_static_l10n()
	if not UiStore.top_bar_cache.is_empty():
		_on_top_bar_updated(UiStore.top_bar_cache)

func _apply_static_l10n() -> void:
	brand_label.text = UiStore.tr_key("ui_title")
	observe_badge.text = UiStore.tr_key("ui_observe")
	lang_btn.text = UiStore.tr_key("ui_lang_btn")
	debug_btn.text = UiStore.tr_key("ui_debug")
	map_mode_buttons[0].text = UiStore.tr_key("ui_mode_political")
	map_mode_buttons[1].text = UiStore.tr_key("ui_mode_terrain")
	map_mode_buttons[2].text = UiStore.tr_key("ui_mode_supply")
	controls_hint_label.text = UiStore.tr_key("ui_controls_hint")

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
	money_label.text = "%s: %d" % [UiStore.tr_key("ui_money"), int(data.get("money", 0))]
	material_label.text = "%s: %d" % [UiStore.tr_key("ui_material"), int(data.get("material", 0))]
	manpower_label.text = "%s: %d" % [UiStore.tr_key("ui_manpower"), int(data.get("manpower", 0))]
	stability_label.text = "%s: %d%%" % [UiStore.tr_key("ui_stability"), int(data.get("stability", 0))]
	pp_label.text = "%s: %d" % [UiStore.tr_key("ui_pp"), int(data.get("political_power", 0))]

	var is_paused: bool = bool(data.get("paused", true))
	var spd: int = int(data.get("speed", 0))
	pause_btn.button_pressed = is_paused
	for idx in range(speed_buttons.size()):
		speed_buttons[idx].button_pressed = (not is_paused) and (spd == idx + 1)

	var active_mode: int = int(data.get("map_mode", 0))
	for mode_idx in range(map_mode_buttons.size()):
		map_mode_buttons[mode_idx].button_pressed = (active_mode == mode_idx)

	observe_badge.visible = bool(data.get("observe_mode", false))
	_last_tick_us = int(data.get("last_tick_us", 0))
	checksum_label.text = "CHK: %s" % str(data.get("checksum", "--------"))
