extends PanelContainer

## Bottom-left State/Location Inspector (T-12 / ADR-011).
## Redraws strictly on `UiStore.selected_location_updated` / `language_changed` — zero per-frame work.

@onready var loc_name_label: Label = %LocationNameLabel
@onready var state_name_label: Label = %StateNameLabel
@onready var status_badge: Label = %StatusBadge
@onready var owner_swatch: ColorRect = %OwnerSwatch
@onready var owner_label: Label = %OwnerLabel
@onready var trait_label: Label = %TraitLabel
@onready var terrain_label: Label = %TerrainLabel
@onready var control_label: Label = %ControlLabel
@onready var control_bar: ProgressBar = %ControlBar
@onready var supply_label: Label = %SupplyLabel
@onready var supply_bar: ProgressBar = %SupplyBar
@onready var debug_ids_label: Label = %DebugIdsLabel

var _last_info: Dictionary = {}

func _ready() -> void:
	visible = false
	%CloseBtn.pressed.connect(func(): UiStore.select_location(-1))
	UiStore.selected_location_updated.connect(_on_selected_location_updated)
	UiStore.language_changed.connect(func(_lang: String): _render(_last_info))
	UiStore.debug_ids_toggled.connect(func(_enabled: bool): _render(_last_info))

	if not UiStore.selected_location_cache.is_empty():
		_on_selected_location_updated(UiStore.selected_location_cache)

func _on_selected_location_updated(info: Dictionary) -> void:
	_last_info = info
	_render(info)

func _render(info: Dictionary) -> void:
	if info.is_empty():
		visible = false
		return

	visible = true
	loc_name_label.text = UiStore.tr_key(str(info.get("location_key", "")))
	state_name_label.text = "%s: %s" % [
		UiStore.tr_key("ui_inspector_state"),
		UiStore.tr_key(str(info.get("state_key", ""))),
	]

	var is_impassable: bool = bool(info.get("impassable", false))
	var is_capital: bool = bool(info.get("is_state_capital", false))
	if is_impassable:
		status_badge.visible = true
		status_badge.text = UiStore.tr_key("ui_badge_impassable")
		status_badge.add_theme_color_override("font_color", Color(0.88, 0.42, 0.36, 1.0))
	elif is_capital:
		status_badge.visible = true
		status_badge.text = UiStore.tr_key("ui_badge_capital")
		status_badge.add_theme_color_override("font_color", Color(0.95, 0.76, 0.28, 1.0))
	else:
		status_badge.visible = false

	owner_swatch.color = Color(
		float(info.get("owner_color_r", 128)) / 255.0,
		float(info.get("owner_color_g", 128)) / 255.0,
		float(info.get("owner_color_b", 128)) / 255.0,
		1.0
	)
	owner_label.text = "%s: %s" % [
		UiStore.tr_key("ui_inspector_owner"),
		UiStore.tr_key(str(info.get("owner_key", ""))),
	]
	trait_label.text = "%s: %s" % [
		UiStore.tr_key("ui_inspector_trait"),
		UiStore.tr_key(str(info.get("owner_trait_key", ""))),
	]

	var def_pct: int = int(info.get("defense_bonus_bp", 0)) / 100
	var def_sign := "+" if def_pct > 0 else ""
	terrain_label.text = "%s: %s  |  %s: %s%d%%" % [
		UiStore.tr_key("ui_inspector_terrain"),
		UiStore.tr_key(str(info.get("terrain_key", ""))),
		UiStore.tr_key("ui_inspector_defense"),
		def_sign,
		def_pct,
	]

	var control_pct: int = int(info.get("control_bp", 0)) / 100
	control_label.text = "%s: %d%%" % [UiStore.tr_key("ui_inspector_control"), control_pct]
	control_bar.value = float(control_pct)

	var supply_pct: int = int(info.get("supply_bp", 0)) / 100
	supply_label.text = "%s: %d%%" % [UiStore.tr_key("ui_inspector_supply"), supply_pct]
	supply_bar.value = float(supply_pct)

	debug_ids_label.visible = UiStore.debug_ids_enabled
	if UiStore.debug_ids_enabled:
		debug_ids_label.text = "loc_id=%d | state_id=%d | nation_id=%d | terrain_id=%d" % [
			int(info.get("location_id", -1)),
			int(info.get("state_id", -1)),
			int(info.get("owner_nation", -1)),
			int(info.get("terrain_id", -1)),
		]
