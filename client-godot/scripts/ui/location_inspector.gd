extends PanelContainer

## Bottom-left State/Location & Foreign Nation Inspector (T-12 / Stage A / ADR-011).
## Redraws strictly on `UiStore.selected_location_updated` / `language_changed` — zero per-frame work.

@onready var loc_name_label: Label = %LocationNameLabel
@onready var close_btn: Button = %CloseBtn
@onready var state_name_label: Label = %StateNameLabel
@onready var status_badge: Label = %StatusBadge
@onready var owner_swatch: ColorRect = %OwnerSwatch
@onready var owner_label: Label = %OwnerLabel
@onready var trait_label: Label = %TraitLabel
@onready var terrain_label: Label = %TerrainLabel
@onready var control_row: HBoxContainer = %ControlRow
@onready var control_label: Label = %ControlLabel
@onready var control_bar: ProgressBar = %ControlBar
@onready var supply_row: HBoxContainer = %SupplyRow
@onready var supply_label: Label = %SupplyLabel
@onready var supply_bar: ProgressBar = %SupplyBar
@onready var debug_ids_label: Label = %DebugIdsLabel

var _last_info: Dictionary = {}
var _fill_control_high: StyleBoxFlat = null
var _fill_supply_high: StyleBoxFlat = null
var _fill_mid: StyleBoxFlat = null
var _fill_low: StyleBoxFlat = null

func _ready() -> void:
	visible = false
	_fill_control_high = _make_bar_fill(Color(0.28, 0.68, 0.90, 0.96))
	_fill_supply_high = _make_bar_fill(Color(0.24, 0.76, 0.46, 0.96))
	_fill_mid = _make_bar_fill(Color(0.88, 0.66, 0.22, 0.96))
	_fill_low = _make_bar_fill(Color(0.84, 0.30, 0.26, 0.96))

	close_btn.focus_mode = Control.FOCUS_NONE
	close_btn.tooltip_text = UiStore.tr_key("ui_close")
	close_btn.pressed.connect(func(): UiStore.select_location(-1))
	for lbl in [loc_name_label, state_name_label, owner_label, terrain_label, debug_ids_label]:
		lbl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	UiStore.selected_location_updated.connect(_on_selected_location_updated)
	UiStore.language_changed.connect(_on_language_changed)
	UiStore.debug_ids_toggled.connect(func(_enabled: bool): _render(_last_info))

	if not UiStore.selected_location_cache.is_empty():
		_on_selected_location_updated(UiStore.selected_location_cache)

func _make_bar_fill(col: Color) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = col
	sb.set_corner_radius_all(2)
	return sb

func _set_label_text(lbl: Label, next_text: String) -> void:
	if lbl.text != next_text:
		lbl.text = next_text

func _on_language_changed(_lang: String) -> void:
	close_btn.tooltip_text = UiStore.tr_key("ui_close")
	_render(_last_info)

func _on_selected_location_updated(info: Dictionary) -> void:
	_last_info = info
	_render(info)

func _render(info: Dictionary) -> void:
	if info.is_empty():
		visible = false
		return

	visible = true
	var is_foreign: bool = bool(info.get("is_foreign", false))
	var loc_name := UiStore.tr_key(str(info.get("location_key", "")))
	_set_label_text(loc_name_label, loc_name)
	loc_name_label.tooltip_text = loc_name

	owner_swatch.color = Color(
		float(info.get("owner_color_r", 128)) / 255.0,
		float(info.get("owner_color_g", 128)) / 255.0,
		float(info.get("owner_color_b", 128)) / 255.0,
		1.0
	)

	var def_pct: int = int(info.get("defense_bonus_bp", 0)) / 100
	var def_sign := "+" if def_pct > 0 else ""
	_set_label_text(terrain_label, "%s: %s  |  %s: %s%d%%" % [
		UiStore.tr_key("ui_inspector_terrain"),
		UiStore.tr_key(str(info.get("terrain_key", ""))),
		UiStore.tr_key("ui_inspector_defense"),
		def_sign,
		def_pct,
	])

	if is_foreign:
		var continent_key := str(info.get("continent_key", ""))
		_set_label_text(state_name_label, "%s: %s" % [
			UiStore.tr_key("ui_continent"),
			UiStore.tr_key(continent_key),
		])
		var iso_a3 := str(info.get("iso_a3", "")).strip_edges().to_upper()
		status_badge.visible = not iso_a3.is_empty()
		if status_badge.visible:
			_set_label_text(status_badge, iso_a3)
			status_badge.add_theme_color_override("font_color", Color(0.74, 0.87, 0.98, 1.0))

		_set_label_text(owner_label, UiStore.tr_key("ui_foreign_nation"))
		_set_label_text(trait_label, UiStore.tr_key("ui_diplomatic_tier_simple"))
		trait_label.add_theme_color_override("font_color", Color(0.68, 0.78, 0.88, 1.0))

		control_row.visible = false
		supply_row.visible = false
	else:
		_set_label_text(state_name_label, "%s: %s" % [
			UiStore.tr_key("ui_inspector_state"),
			UiStore.tr_key(str(info.get("state_key", ""))),
		])
		var is_impassable: bool = bool(info.get("impassable", false))
		var is_capital: bool = bool(info.get("is_state_capital", false))
		if is_impassable:
			status_badge.visible = true
			_set_label_text(status_badge, UiStore.tr_key("ui_badge_impassable"))
			status_badge.add_theme_color_override("font_color", Color(0.88, 0.42, 0.36, 1.0))
		elif is_capital:
			status_badge.visible = true
			_set_label_text(status_badge, UiStore.tr_key("ui_badge_capital"))
			status_badge.add_theme_color_override("font_color", Color(0.95, 0.76, 0.28, 1.0))
		else:
			status_badge.visible = false

		_set_label_text(owner_label, "%s: %s" % [
			UiStore.tr_key("ui_inspector_owner"),
			UiStore.tr_key(str(info.get("owner_key", ""))),
		])
		_set_label_text(trait_label, "%s: %s" % [
			UiStore.tr_key("ui_inspector_trait"),
			UiStore.tr_key(str(info.get("owner_trait_key", ""))),
		])
		trait_label.add_theme_color_override("font_color", Color(0.68, 0.86, 0.74, 1.0))

		control_row.visible = true
		supply_row.visible = true

		var control_pct: int = clampi(int(info.get("control_bp", 0)) / 100, 0, 100)
		_set_label_text(control_label, "%s: %d%%" % [UiStore.tr_key("ui_inspector_control"), control_pct])
		control_bar.value = float(control_pct)
		control_bar.add_theme_stylebox_override(
			"fill",
			_fill_control_high if control_pct >= 70 else (_fill_mid if control_pct >= 35 else _fill_low)
		)

		var supply_pct: int = clampi(int(info.get("supply_bp", 0)) / 100, 0, 100)
		_set_label_text(supply_label, "%s: %d%%" % [UiStore.tr_key("ui_inspector_supply"), supply_pct])
		supply_bar.value = float(supply_pct)
		supply_bar.add_theme_stylebox_override(
			"fill",
			_fill_supply_high if supply_pct >= 70 else (_fill_mid if supply_pct >= 35 else _fill_low)
		)

	debug_ids_label.visible = UiStore.debug_ids_enabled
	if UiStore.debug_ids_enabled:
		if is_foreign:
			_set_label_text(debug_ids_label, "loc_id=%d | iso=%s | terrain_id=%d" % [
				int(info.get("location_id", -1)),
				str(info.get("iso_a3", "")),
				int(info.get("terrain_id", -1)),
			])
		else:
			_set_label_text(debug_ids_label, "loc_id=%d | state_id=%d | nation_id=%d | terrain_id=%d" % [
				int(info.get("location_id", -1)),
				int(info.get("state_id", -1)),
				int(info.get("owner_nation", -1)),
				int(info.get("terrain_id", -1)),
			])
	# Synchronous width-first bottom-anchor fit eliminates 1-frame flash & autowrap collapse (G-B11).
	_fit_bottom_anchor()

func _fit_bottom_anchor() -> void:
	if not visible:
		return
	var target_w := 360.0
	offset_left = 16.0
	offset_right = 16.0 + target_w
	size.x = target_w
	var min_sz := get_combined_minimum_size()
	target_w = maxf(target_w, min_sz.x)
	offset_right = 16.0 + target_w
	offset_bottom = -42.0
	offset_top = -42.0 - min_sz.y
	size = Vector2(target_w, min_sz.y)
