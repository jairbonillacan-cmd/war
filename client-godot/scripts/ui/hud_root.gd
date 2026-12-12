extends Control

signal toggle_console_requested

@onready var top_bar_panel: PanelContainer = %TopBarPanel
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

var _clock_group: ButtonGroup = null
var _map_mode_group: ButtonGroup = null
var _last_fps_update_ms: int = 0
var _last_tick_us: int = 0
var _ema_fps: float = 0.0
var _elapsed_s: float = 0.0
var _perf_initialized: bool = false
var _last_checksum: String = "--------"
var _observe_mode: bool = false

func _ready() -> void:
	_clock_group = ButtonGroup.new()
	_clock_group.allow_unpress = false
	pause_btn.focus_mode = Control.FOCUS_NONE
	pause_btn.button_group = _clock_group
	pause_btn.pressed.connect(func(): UiStore.toggle_pause())
	for idx in range(speed_buttons.size()):
		var spd := idx + 1
		speed_buttons[idx].focus_mode = Control.FOCUS_NONE
		speed_buttons[idx].button_group = _clock_group
		speed_buttons[idx].pressed.connect(func(): UiStore.set_speed(spd))

	_map_mode_group = ButtonGroup.new()
	_map_mode_group.allow_unpress = false
	for mode_idx in range(map_mode_buttons.size()):
		var m := mode_idx
		map_mode_buttons[mode_idx].focus_mode = Control.FOCUS_NONE
		map_mode_buttons[mode_idx].button_group = _map_mode_group
		map_mode_buttons[mode_idx].pressed.connect(func(): UiStore.set_map_mode(m))

	lang_btn.focus_mode = Control.FOCUS_NONE
	debug_btn.focus_mode = Control.FOCUS_NONE
	lang_btn.pressed.connect(func(): UiStore.toggle_language())
	debug_btn.pressed.connect(func(): toggle_console_requested.emit())

	UiStore.top_bar_updated.connect(_on_top_bar_updated)
	UiStore.language_changed.connect(func(_lang: String): _apply_static_l10n())
	UiStore.debug_ids_toggled.connect(func(_enabled: bool): _refresh_checksum_label())

	_apply_static_l10n()
	if not UiStore.top_bar_cache.is_empty():
		_on_top_bar_updated(UiStore.top_bar_cache)

func _set_text(lbl: Label, next_text: String) -> void:
	if lbl.text != next_text:
		lbl.text = next_text

func _set_btn_text(btn: Button, next_text: String) -> void:
	if btn.text != next_text:
		btn.text = next_text

func _format_thousands(value: int) -> String:
	var neg := value < 0
	var digits := str(absi(value))
	var out := ""
	var count := 0
	for i in range(digits.length() - 1, -1, -1):
		if count > 0 and count % 3 == 0:
			out = "," + out
		out = digits[i] + out
		count += 1
	return ("-" + out) if neg else out

func _apply_static_l10n() -> void:
	_set_text(brand_label, UiStore.tr_key("ui_title"))
	_set_text(observe_badge, UiStore.tr_key("ui_observe"))
	_set_btn_text(lang_btn, UiStore.tr_key("ui_lang_btn"))
	_set_btn_text(debug_btn, UiStore.tr_key("ui_debug"))
	_set_btn_text(map_mode_buttons[0], UiStore.tr_key("ui_mode_political"))
	_set_btn_text(map_mode_buttons[1], UiStore.tr_key("ui_mode_terrain"))
	_set_btn_text(map_mode_buttons[2], UiStore.tr_key("ui_mode_supply"))
	_set_text(controls_hint_label, UiStore.tr_key("ui_controls_hint"))
	_refresh_perf_label()
	_refresh_checksum_label()

func _process(delta: float) -> void:
	_elapsed_s += maxf(delta, 0.0)
	if delta > 0.0001:
		var inst_fps := clampf(1.0 / delta, 1.0, 999.0)
		_ema_fps = inst_fps if _ema_fps <= 0.0 else lerpf(_ema_fps, inst_fps, 0.15)
	var now_ms := Time.get_ticks_msec()
	if not _perf_initialized or now_ms - _last_fps_update_ms >= 200:
		_perf_initialized = true
		_last_fps_update_ms = now_ms
		_refresh_perf_label()

func _refresh_perf_label() -> void:
	var engine_fps := Engine.get_frames_per_second()
	var display_fps := int(round(engine_fps)) if (_elapsed_s >= 1.1 and engine_fps > 0.0) else int(round(_ema_fps))
	_set_text(perf_label, "%s: %d | %s: %d us" % [
		UiStore.tr_key("ui_fps"),
		display_fps,
		UiStore.tr_key("ui_tick"),
		_last_tick_us,
	])

func _refresh_checksum_label() -> void:
	var show_chk := _observe_mode or UiStore.debug_ids_enabled
	checksum_label.visible = show_chk
	if show_chk:
		var short_chk := _last_checksum.substr(0, 8) if _last_checksum.length() > 8 else _last_checksum
		_set_text(checksum_label, "%s: %s" % [UiStore.tr_key("ui_chk"), short_chk])
		checksum_label.tooltip_text = "%s: %s" % [UiStore.tr_key("ui_chk"), _last_checksum]

func _on_top_bar_updated(data: Dictionary) -> void:
	if data.is_empty():
		return
	_set_text(date_label, str(data.get("date", "1900-01-01")))
	_set_text(money_label, "%s: %s" % [UiStore.tr_key("ui_money"), _format_thousands(int(data.get("money", 0)))])
	_set_text(material_label, "%s: %s" % [UiStore.tr_key("ui_material"), _format_thousands(int(data.get("material", 0)))])
	_set_text(manpower_label, "%s: %s" % [UiStore.tr_key("ui_manpower"), _format_thousands(int(data.get("manpower", 0)))])
	_set_text(stability_label, "%s: %d%%" % [UiStore.tr_key("ui_stability"), int(data.get("stability", 0))])
	_set_text(pp_label, "%s: %d" % [UiStore.tr_key("ui_pp"), int(data.get("political_power", 0))])

	var is_paused: bool = bool(data.get("paused", true))
	var spd: int = int(data.get("speed", 0))
	pause_btn.set_pressed_no_signal(is_paused)
	for idx in range(speed_buttons.size()):
		speed_buttons[idx].set_pressed_no_signal((not is_paused) and (spd == idx + 1))

	var active_mode: int = clampi(int(data.get("map_mode", 0)), 0, map_mode_buttons.size() - 1)
	for mode_idx in range(map_mode_buttons.size()):
		map_mode_buttons[mode_idx].set_pressed_no_signal(mode_idx == active_mode)

	_observe_mode = bool(data.get("observe_mode", false))
	observe_badge.visible = _observe_mode
	_last_tick_us = int(data.get("last_tick_us", 0))
	_last_checksum = str(data.get("checksum", "--------"))
	_refresh_checksum_label()
