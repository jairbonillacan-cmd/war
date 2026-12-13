extends Control

## Commercial Obsidian Brass HUD Controller (Stage C / ADR-011).
## Zero simulation logic: reacts strictly to `UiStore` signals and map `globe_factor`.

signal toggle_console_requested
signal pause_menu_requested

const TEX_PAUSE: Texture2D = preload("res://assets/ui/icons/pause.png")
const TEX_PLAY: Texture2D = preload("res://assets/ui/icons/play.png")
const EMBLEM_MAP: Dictionary = {
	"bloc_northeast": preload("res://assets/ui/emblems/bloc_northeast.png"),
	"bloc_central_highlands": preload("res://assets/ui/emblems/bloc_central_highlands.png"),
	"bloc_gulf_south": preload("res://assets/ui/emblems/bloc_gulf_south.png"),
	"bloc_north": preload("res://assets/ui/emblems/bloc_north.png"),
	"bloc_west": preload("res://assets/ui/emblems/bloc_west.png"),
	"bloc_bajio": preload("res://assets/ui/emblems/bloc_bajio.png"),
	"bloc_northwest": preload("res://assets/ui/emblems/bloc_northwest.png"),
	"bloc_yucatan": preload("res://assets/ui/emblems/bloc_yucatan.png"),
	"world_diplomatic": preload("res://assets/ui/emblems/world_diplomatic.png"),
}

const COMPASS_MAX_ALPHA: float = 0.42

@onready var top_bar_panel: PanelContainer = %TopBarPanel
@onready var player_emblem: TextureRect = %PlayerEmblem
@onready var brand_label: Label = %BrandLabel
@onready var date_label: Label = %DateLabel
@onready var money_pill: PanelContainer = %MoneyPill
@onready var material_pill: PanelContainer = %MaterialPill
@onready var manpower_pill: PanelContainer = %ManpowerPill
@onready var stability_pill: PanelContainer = %StabilityPill
@onready var pp_pill: PanelContainer = %PpPill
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
@onready var compass_rose: TextureRect = %CompassRose
@onready var controls_hint_label: Label = %ControlsHintLabel
@onready var kuro_tooltip: PanelContainer = %KuroTooltip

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
var _warmup_frames: int = 0
var _ema_fps: float = 0.0
var _win_dt: float = 0.0
var _win_frames: int = 0
var _rolling_fps: float = 0.0
var _perf_initialized: bool = false
var _last_checksum: String = "--------"
var _observe_mode: bool = false
var _active_tooltip_key: String = ""
var _last_emblem_key: String = ""
var _menu_btn: Button = null
var _save_toast: PanelContainer = null
var _save_toast_lbl: Label = null
var _save_toast_timer: float = 0.0
var _pause_banner: PanelContainer = null
var _pause_banner_lbl: Label = null
var _pause_banner_hint: Label = null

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
	# Hide developer debug button during normal gameplay (F1 hotkey still works anytime).
	debug_btn.visible = UiStore.debug_ids_enabled or DisplayServer.get_name() == "headless"
	lang_btn.pressed.connect(func(): UiStore.toggle_language())
	debug_btn.pressed.connect(func(): toggle_console_requested.emit())
	_setup_menu_btn_and_save_toast()

	_wire_rich_tooltip(money_pill, "money")
	_wire_rich_tooltip(material_pill, "material")
	_wire_rich_tooltip(manpower_pill, "manpower")
	_wire_rich_tooltip(stability_pill, "stability")
	_wire_rich_tooltip(pp_pill, "political_power")
	_wire_rich_tooltip(map_mode_buttons[0], "mode_political")
	_wire_rich_tooltip(map_mode_buttons[1], "mode_terrain")
	_wire_rich_tooltip(map_mode_buttons[2], "mode_supply")

	UiStore.top_bar_updated.connect(_on_top_bar_updated)
	UiStore.language_changed.connect(_on_language_changed)
	UiStore.debug_ids_toggled.connect(func(_enabled: bool):
		_refresh_checksum_label()
		if debug_btn != null:
			debug_btn.visible = UiStore.debug_ids_enabled or DisplayServer.get_name() == "headless"
	)
	UiStore.save_notice_updated.connect(_show_save_toast)
	UiStore.settings_changed.connect(_refresh_perf_label)

	set_globe_factor(0.0)
	_apply_static_l10n()
	if not UiStore.top_bar_cache.is_empty():
		_on_top_bar_updated(UiStore.top_bar_cache)

func _wire_rich_tooltip(ctrl: Control, key: String) -> void:
	ctrl.mouse_entered.connect(func(): _on_tooltip_hover(key))
	ctrl.mouse_exited.connect(func(): _on_tooltip_exit(key))

func _on_tooltip_hover(key: String) -> void:
	if kuro_tooltip == null or kuro_tooltip.call("is_pinned_audit"):
		return
	_active_tooltip_key = key
	var vp := get_viewport()
	var pos := vp.get_mouse_position() if vp != null else Vector2(120.0, 64.0)
	_display_tooltip_for_key(key, pos, false)

func _on_tooltip_exit(key: String) -> void:
	if kuro_tooltip == null or kuro_tooltip.call("is_pinned_audit"):
		return
	if _active_tooltip_key == key:
		_active_tooltip_key = ""
		kuro_tooltip.call("hide_tooltip")

func _is_topbar_tooltip_key(key: String) -> bool:
	return key in ["money", "material", "manpower", "stability", "political_power"]

func _topbar_clearance_y() -> float:
	if top_bar_panel == null:
		return 56.0
	return top_bar_panel.get_global_rect().end.y + 6.0

## Public helper for deterministic Stage C visual audit captures (empty key hides tooltip).
func show_audit_tooltip(key: String) -> void:
	if kuro_tooltip == null:
		return
	if key.is_empty():
		_active_tooltip_key = ""
		kuro_tooltip.call("hide_tooltip")
		return
	_active_tooltip_key = key
	var ctrl := _control_for_tooltip_key(key)
	var anchor := Vector2(220.0, _topbar_clearance_y() - 6.0)
	if ctrl != null:
		var rect := ctrl.get_global_rect()
		var base_y := maxf(rect.end.y, top_bar_panel.get_global_rect().end.y) if _is_topbar_tooltip_key(key) else rect.end.y
		anchor = Vector2(rect.position.x, base_y)
	_display_tooltip_for_key(key, anchor, true)

func _control_for_tooltip_key(key: String) -> Control:
	match key:
		"money": return money_pill
		"material": return material_pill
		"manpower": return manpower_pill
		"stability": return stability_pill
		"political_power": return pp_pill
		"mode_political": return map_mode_buttons[0]
		"mode_terrain": return map_mode_buttons[1]
		"mode_supply": return map_mode_buttons[2]
		_: return null

func _display_tooltip_for_key(key: String, anchor: Vector2, pinned: bool) -> void:
	var data := UiStore.top_bar_cache
	var title := ""
	var body := ""
	var highlight := ""
	var hl_hex := "#4CAF7A"
	match key:
		"money":
			title = UiStore.tr_key("tt_money_title")
			body = UiStore.tr_key("tt_money_body")
			highlight = "%s: %s" % [UiStore.tr_key("ui_money"), _format_thousands(int(data.get("money", 0)))]
		"material":
			title = UiStore.tr_key("tt_material_title")
			body = UiStore.tr_key("tt_material_body")
			highlight = "%s: %s" % [UiStore.tr_key("ui_material"), _format_thousands(int(data.get("material", 0)))]
		"manpower":
			title = UiStore.tr_key("tt_manpower_title")
			body = UiStore.tr_key("tt_manpower_body")
			highlight = "%s: %s" % [UiStore.tr_key("ui_manpower"), _format_thousands(int(data.get("manpower", 0)))]
		"stability":
			var stab := int(data.get("stability", 0))
			title = UiStore.tr_key("tt_stability_title")
			body = UiStore.tr_key("tt_stability_body")
			highlight = "%s: %d%%" % [UiStore.tr_key("ui_stability"), stab]
			hl_hex = "#4CAF7A" if stab >= 70 else ("#E0A444" if stab >= 40 else "#D9524A")
		"political_power":
			title = UiStore.tr_key("tt_pp_title")
			body = UiStore.tr_key("tt_pp_body")
			highlight = "%s: %d" % [UiStore.tr_key("ui_pp"), int(data.get("political_power", 0))]
			hl_hex = "#E0A444"
		"mode_political":
			title = UiStore.tr_key("ui_mode_political")
			body = UiStore.tr_key("tt_mode_political")
		"mode_terrain":
			title = UiStore.tr_key("ui_mode_terrain")
			body = UiStore.tr_key("tt_mode_terrain")
		"mode_supply":
			title = UiStore.tr_key("ui_mode_supply")
			body = UiStore.tr_key("tt_mode_supply")
		_:
			return
	var offset := Vector2(0.0, 6.0) if pinned else Vector2(14.0, 18.0)
	var min_top_y := _topbar_clearance_y() if _is_topbar_tooltip_key(key) else 0.0
	kuro_tooltip.call("show_rich", title, body, anchor, highlight, hl_hex, pinned, offset, min_top_y)

## Syncs F1 Debug button pressed highlight with DebugConsole visibility (VC-07).
func set_console_open(is_open: bool) -> void:
	if debug_btn != null:
		debug_btn.set_pressed_no_signal(is_open)

## Fades archival 2D Compass Rose gently in as map uncurls to flat mode (`globe_factor -> 0.0`).
func set_globe_factor(gf: float) -> void:
	if compass_rose == null:
		return
	var flat_w := 1.0 - smoothstep(0.15, 0.72, clampf(gf, 0.0, 1.0))
	var alpha := flat_w * COMPASS_MAX_ALPHA
	compass_rose.visible = alpha > 0.01
	compass_rose.modulate = Color(1.0, 1.0, 1.0, alpha)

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

func _on_language_changed(_lang: String) -> void:
	_apply_static_l10n()
	if not _active_tooltip_key.is_empty() and kuro_tooltip != null and kuro_tooltip.visible:
		if kuro_tooltip.call("is_pinned_audit"):
			show_audit_tooltip(_active_tooltip_key)
		else:
			_on_tooltip_hover(_active_tooltip_key)

func _setup_menu_btn_and_save_toast() -> void:
	if debug_btn != null and debug_btn.get_parent() != null:
		_menu_btn = Button.new()
		_menu_btn.name = "MenuBtn"
		_menu_btn.focus_mode = Control.FOCUS_NONE
		_menu_btn.custom_minimum_size = Vector2(58.0, 26.0)
		_menu_btn.pressed.connect(func() -> void: pause_menu_requested.emit())
		debug_btn.get_parent().add_child(_menu_btn)

	_save_toast = PanelContainer.new()
	_save_toast.visible = false
	_save_toast.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_save_toast.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_save_toast.offset_left = -260.0
	_save_toast.offset_top = 56.0
	_save_toast.offset_right = -16.0
	_save_toast.offset_bottom = 88.0
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.082, 0.145, 0.118, 0.94)
	sb.border_color = Color(0.239, 0.722, 0.478, 0.90)
	sb.set_border_width_all(1)
	sb.set_corner_radius_all(3)
	sb.set_content_margin_all(6.0)
	_save_toast.add_theme_stylebox_override("panel", sb)
	add_child(_save_toast)

	_save_toast_lbl = Label.new()
	_save_toast_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_save_toast_lbl.add_theme_font_size_override("font_size", 12)
	_save_toast_lbl.add_theme_color_override("font_color", Color(0.239, 0.722, 0.478, 1.0))
	_save_toast.add_child(_save_toast_lbl)

	# EU5-inspired top-center GAME PAUSED ribbon directly beneath TopBarPanel.
	var pause_wrap := CenterContainer.new()
	pause_wrap.set_anchors_preset(Control.PRESET_TOP_WIDE)
	pause_wrap.offset_top = 50.0
	pause_wrap.offset_bottom = 86.0
	pause_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(pause_wrap)

	_pause_banner = PanelContainer.new()
	_pause_banner.name = "PauseBanner"
	_pause_banner.visible = false
	_pause_banner.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var psb := StyleBoxFlat.new()
	psb.bg_color = Color(0.255, 0.086, 0.106, 0.92)
	psb.border_color = Color(0.851, 0.608, 0.220, 0.90)
	psb.border_width_left = 2
	psb.border_width_right = 2
	psb.border_width_bottom = 1
	psb.border_width_top = 1
	psb.set_corner_radius_all(3)
	psb.content_margin_left = 22.0
	psb.content_margin_right = 22.0
	psb.content_margin_top = 4.0
	psb.content_margin_bottom = 4.0
	_pause_banner.add_theme_stylebox_override("panel", psb)
	pause_wrap.add_child(_pause_banner)

	var prow := HBoxContainer.new()
	prow.mouse_filter = Control.MOUSE_FILTER_IGNORE
	prow.add_theme_constant_override("separation", 12)
	_pause_banner.add_child(prow)

	_pause_banner_lbl = Label.new()
	_pause_banner_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_pause_banner_lbl.add_theme_font_size_override("font_size", 13)
	_pause_banner_lbl.add_theme_color_override("font_color", Color(0.99, 0.94, 0.86, 1.0))
	prow.add_child(_pause_banner_lbl)

	_pause_banner_hint = Label.new()
	_pause_banner_hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_pause_banner_hint.add_theme_font_size_override("font_size", 11)
	_pause_banner_hint.add_theme_color_override("font_color", Color(0.92, 0.78, 0.52, 0.90))
	prow.add_child(_pause_banner_hint)

func _show_save_toast(notice: String) -> void:
	if _save_toast == null or _save_toast_lbl == null or notice.is_empty():
		return
	_save_toast_lbl.text = notice
	_save_toast.visible = true
	_save_toast_timer = 3.2

func _apply_static_l10n() -> void:
	_set_text(brand_label, UiStore.tr_key("ui_title"))
	_set_text(observe_badge, UiStore.tr_key("ui_observe"))
	_set_btn_text(lang_btn, UiStore.tr_key("ui_lang_btn"))
	_set_btn_text(debug_btn, UiStore.tr_key("ui_debug"))
	if _menu_btn != null:
		_set_btn_text(_menu_btn, UiStore.tr_key("hud_menu_btn"))
	if _pause_banner_lbl != null:
		_set_text(_pause_banner_lbl, UiStore.tr_key("hud_game_paused"))
	if _pause_banner_hint != null:
		_set_text(_pause_banner_hint, UiStore.tr_key("hud_game_paused_hint"))
	_set_btn_text(map_mode_buttons[0], UiStore.tr_key("ui_mode_political"))
	_set_btn_text(map_mode_buttons[1], UiStore.tr_key("ui_mode_terrain"))
	_set_btn_text(map_mode_buttons[2], UiStore.tr_key("ui_mode_supply"))
	_set_text(controls_hint_label, UiStore.tr_key("ui_controls_hint"))
	_refresh_perf_label()
	_refresh_checksum_label()

func _process(delta: float) -> void:
	if _save_toast != null and _save_toast.visible:
		_save_toast_timer -= delta
		if _save_toast_timer <= 0.0:
			_save_toast.visible = false
	# Discard boot warmup & shader/load spike frames so live FPS never cliff-drops to 2 (VC-01).
	if _warmup_frames < 3:
		_warmup_frames += 1
		return
	if delta > 0.0001 and delta <= 0.25:
		var inst_fps := clampf(1.0 / delta, 1.0, 999.0)
		_ema_fps = inst_fps if _ema_fps <= 0.0 else lerpf(_ema_fps, inst_fps, 0.15)
		_win_dt += delta
		_win_frames += 1
		if _win_dt >= 0.5:
			_rolling_fps = clampf(float(_win_frames) / _win_dt, 1.0, 999.0)
			_win_dt = 0.0
			_win_frames = 0
	var now_ms := Time.get_ticks_msec()
	if not _perf_initialized or now_ms - _last_fps_update_ms >= 200:
		_perf_initialized = true
		_last_fps_update_ms = now_ms
		_refresh_perf_label()

func _refresh_perf_label() -> void:
	perf_label.visible = UiStore.show_perf_telemetry
	if not UiStore.show_perf_telemetry:
		return
	var raw_fps := _rolling_fps if _rolling_fps > 0.0 else _ema_fps
	var display_fps := int(round(raw_fps))
	_set_text(perf_label, "%s %d | %s %d us" % [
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
		_set_text(checksum_label, "%s %s" % [UiStore.tr_key("ui_chk"), short_chk])
		checksum_label.tooltip_text = "%s: %s" % [UiStore.tr_key("ui_chk"), _last_checksum]

func _on_top_bar_updated(data: Dictionary) -> void:
	if data.is_empty():
		return
	var faction_key := str(data.get("player_bloc_key", data.get("player_faction_key", "bloc_northeast")))
	if faction_key != _last_emblem_key:
		_last_emblem_key = faction_key
		player_emblem.texture = EMBLEM_MAP.get(faction_key, EMBLEM_MAP["bloc_northeast"])

	_set_text(date_label, str(data.get("date", "1900-01-01")))
	_set_text(money_label, _format_thousands(int(data.get("money", 0))))
	_set_text(material_label, _format_thousands(int(data.get("material", 0))))
	_set_text(manpower_label, _format_thousands(int(data.get("manpower", 0))))
	var stab := int(data.get("stability", 0))
	_set_text(stability_label, "%d%%" % stab)
	var stab_col := Color(0.298, 0.686, 0.478, 1.0) if stab >= 70 else (
		Color(0.878, 0.643, 0.267, 1.0) if stab >= 40 else Color(0.851, 0.322, 0.290, 1.0)
	)
	stability_label.add_theme_color_override("font_color", stab_col)
	_set_text(pp_label, str(int(data.get("political_power", 0))))

	var is_paused: bool = bool(data.get("paused", true))
	var spd: int = int(data.get("speed", 0))
	_clock_group.allow_unpress = true
	pause_btn.set_pressed_no_signal(is_paused)
	for idx in range(speed_buttons.size()):
		speed_buttons[idx].set_pressed_no_signal((not is_paused) and (spd == idx + 1))
	_clock_group.allow_unpress = false
	var target_icon := TEX_PLAY if is_paused else TEX_PAUSE
	if pause_btn.icon != target_icon:
		pause_btn.icon = target_icon
	if _pause_banner != null:
		_pause_banner.visible = is_paused

	var active_mode: int = clampi(int(data.get("map_mode", 0)), 0, map_mode_buttons.size() - 1)
	_map_mode_group.allow_unpress = true
	for mode_idx in range(map_mode_buttons.size()):
		map_mode_buttons[mode_idx].set_pressed_no_signal(mode_idx == active_mode)
	_map_mode_group.allow_unpress = false

	_observe_mode = bool(data.get("observe_mode", false))
	observe_badge.visible = _observe_mode
	_last_tick_us = int(data.get("last_tick_us", 0))
	_last_checksum = str(data.get("checksum", "--------"))
	_refresh_checksum_label()
