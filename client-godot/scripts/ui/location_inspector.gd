extends PanelContainer

## Bottom-left Obsidian Brass State/Location & Foreign Nation Inspector (Stage C / ADR-011).
## Redraws strictly on `UiStore.selected_location_updated` / `language_changed` — zero per-frame work.

const EMBLEM_TEXTURES: Dictionary = {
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

const TERRAIN_TEXTURES: Dictionary = {
	"terrain_plains": preload("res://assets/ui/icons/terrain_plains.png"),
	"terrain_hills": preload("res://assets/ui/icons/terrain_hills.png"),
	"terrain_forest": preload("res://assets/ui/icons/terrain_forest.png"),
	"terrain_jungle": preload("res://assets/ui/icons/terrain_jungle.png"),
	"terrain_urban": preload("res://assets/ui/icons/terrain_urban.png"),
	"terrain_mountain": preload("res://assets/ui/icons/terrain_mountain.png"),
	"terrain_impassable_ridge": preload("res://assets/ui/icons/terrain_impassable_ridge.png"),
}

const INSPECTOR_TARGET_W: float = 388.0
const INSPECTOR_LEFT_CLOSED: float = 68.0
const INSPECTOR_LEFT_OPEN: float = 488.0
const INSPECTOR_BOTTOM_OFFSET: float = -66.0
const REVEAL_SLIDE_PX: float = 8.0
const REVEAL_DURATION_S: float = 0.14

@onready var owner_emblem: TextureRect = %OwnerEmblem
@onready var loc_name_label: Label = %LocationNameLabel
@onready var close_btn: Button = %CloseBtn
@onready var state_name_label: Label = %StateNameLabel
@onready var capital_icon: TextureRect = %CapitalIcon
@onready var status_badge: Label = %StatusBadge
@onready var owner_swatch: ColorRect = %OwnerSwatch
@onready var owner_label: Label = %OwnerLabel
@onready var trait_label: Label = %TraitLabel
@onready var terrain_icon: TextureRect = %TerrainIcon
@onready var terrain_label: Label = %TerrainLabel
@onready var defense_badge: Label = %DefenseBadge
@onready var control_row: HBoxContainer = %ControlRow
@onready var control_label: Label = %ControlLabel
@onready var control_bar: ProgressBar = %ControlBar
@onready var supply_row: HBoxContainer = %SupplyRow
@onready var supply_label: Label = %SupplyLabel
@onready var supply_bar: ProgressBar = %SupplyBar
@onready var debug_ids_label: Label = %DebugIdsLabel

var _last_info: Dictionary = {}
var _fill_high: StyleBoxFlat = null
var _fill_mid: StyleBoxFlat = null
var _fill_low: StyleBoxFlat = null
var _reveal_tween: Tween = null
var _drawer_open: bool = false

func _ready() -> void:
	visible = false
	offset_left = INSPECTOR_LEFT_CLOSED
	offset_right = INSPECTOR_LEFT_CLOSED + INSPECTOR_TARGET_W
	UiStore.drawer_state_changed.connect(func(is_open: bool) -> void:
		_drawer_open = is_open
		var left_x := INSPECTOR_LEFT_OPEN if _drawer_open else INSPECTOR_LEFT_CLOSED
		offset_left = left_x
		offset_right = left_x + maxf(INSPECTOR_TARGET_W, size.x)
		if visible:
			_fit_bottom_anchor()
	)
	_fill_high = _make_bar_fill(Color(0.298, 0.686, 0.478, 0.96))
	_fill_mid = _make_bar_fill(Color(0.878, 0.643, 0.267, 0.96))
	_fill_low = _make_bar_fill(Color(0.851, 0.322, 0.290, 0.96))

	close_btn.focus_mode = Control.FOCUS_NONE
	close_btn.tooltip_text = UiStore.tr_key("ui_close")
	close_btn.pressed.connect(func(): UiStore.select_location(-1))
	for lbl in [loc_name_label, state_name_label, owner_label, terrain_label, debug_ids_label]:
		lbl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	UiStore.selected_location_updated.connect(_on_selected_location_updated)
	UiStore.language_changed.connect(_on_language_changed)
	UiStore.debug_ids_toggled.connect(func(_enabled: bool): _render(_last_info, false))

	if not UiStore.selected_location_cache.is_empty():
		_on_selected_location_updated(UiStore.selected_location_cache)

func _make_bar_fill(col: Color) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = col
	sb.set_corner_radius_all(1)
	sb.set_expand_margin_all(-1.0)
	return sb

func _set_label_text(lbl: Label, next_text: String) -> void:
	if lbl.text != next_text:
		lbl.text = next_text

func _kill_reveal_tween() -> void:
	if _reveal_tween != null:
		_reveal_tween.kill()
		_reveal_tween = null

## Cancels any active reveal animation and locks exact alpha=1.0 & bottom-anchor fit immediately.
func snap_reveal_immediate() -> void:
	_kill_reveal_tween()
	modulate.a = 1.0
	if visible:
		_fit_bottom_anchor()

func _on_language_changed(_lang: String) -> void:
	close_btn.tooltip_text = UiStore.tr_key("ui_close")
	_render(_last_info, false)

func _on_selected_location_updated(info: Dictionary) -> void:
	var should_animate := (not visible) and (not info.is_empty())
	_last_info = info
	_render(info, should_animate)

func _render(info: Dictionary, animate_reveal: bool) -> void:
	_kill_reveal_tween()
	if info.is_empty():
		visible = false
		modulate.a = 1.0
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

	var owner_key := str(info.get("owner_key", ""))
	if is_foreign:
		owner_emblem.texture = EMBLEM_TEXTURES["world_diplomatic"]
	else:
		owner_emblem.texture = EMBLEM_TEXTURES.get(owner_key, EMBLEM_TEXTURES["world_diplomatic"])

	var terrain_key := str(info.get("terrain_key", ""))
	var norm_terrain_key := terrain_key if terrain_key.begins_with("terrain_") else ("terrain_" + terrain_key)
	terrain_icon.texture = TERRAIN_TEXTURES.get(norm_terrain_key, TERRAIN_TEXTURES["terrain_plains"])
	_set_label_text(terrain_label, "%s: %s" % [
		UiStore.tr_key("ui_inspector_terrain"),
		UiStore.tr_key(terrain_key),
	])

	var def_pct: int = int(info.get("defense_bonus_bp", 0)) / 100
	var def_sign := "+" if def_pct > 0 else ""
	_set_label_text(defense_badge, "%s %s%d%%" % [
		UiStore.tr_key("ui_inspector_defense"),
		def_sign,
		def_pct,
	])
	var def_col := Color(0.298, 0.686, 0.478, 1.0) if def_pct > 0 else (
		Color(0.851, 0.322, 0.290, 1.0) if def_pct < 0 else Color(0.608, 0.651, 0.722, 1.0)
	)
	defense_badge.add_theme_color_override("font_color", def_col)

	if is_foreign:
		var continent_key := str(info.get("continent_key", ""))
		_set_label_text(state_name_label, "%s: %s" % [
			UiStore.tr_key("ui_continent"),
			UiStore.tr_key(continent_key),
		])
		capital_icon.visible = false
		var iso_a3 := str(info.get("iso_a3", "")).strip_edges().to_upper()
		status_badge.visible = not iso_a3.is_empty()
		if status_badge.visible:
			_set_label_text(status_badge, iso_a3)
			status_badge.add_theme_color_override("font_color", Color(0.875, 0.729, 0.455, 1.0))

		_set_label_text(owner_label, UiStore.tr_key("ui_foreign_nation"))
		_set_label_text(trait_label, UiStore.tr_key("ui_diplomatic_tier_simple"))
		trait_label.add_theme_color_override("font_color", Color(0.608, 0.651, 0.722, 1.0))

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
			capital_icon.visible = false
			status_badge.visible = true
			_set_label_text(status_badge, UiStore.tr_key("ui_badge_impassable"))
			status_badge.add_theme_color_override("font_color", Color(0.851, 0.322, 0.290, 1.0))
		elif is_capital:
			capital_icon.visible = true
			status_badge.visible = true
			_set_label_text(status_badge, UiStore.tr_key("ui_badge_capital"))
			status_badge.add_theme_color_override("font_color", Color(0.875, 0.729, 0.455, 1.0))
		else:
			capital_icon.visible = false
			status_badge.visible = false

		_set_label_text(owner_label, "%s: %s" % [
			UiStore.tr_key("ui_inspector_owner"),
			UiStore.tr_key(owner_key),
		])
		_set_label_text(trait_label, "%s: %s" % [
			UiStore.tr_key("ui_inspector_trait"),
			UiStore.tr_key(str(info.get("owner_trait_key", ""))),
		])
		trait_label.add_theme_color_override("font_color", Color(0.616, 0.808, 0.682, 1.0))

		control_row.visible = true
		supply_row.visible = true

		var control_pct: int = clampi(int(info.get("control_bp", 0)) / 100, 0, 100)
		_set_label_text(control_label, "%s: %d%%" % [UiStore.tr_key("ui_inspector_control"), control_pct])
		control_bar.value = float(control_pct)
		control_bar.add_theme_stylebox_override(
			"fill",
			_fill_high if control_pct >= 70 else (_fill_mid if control_pct >= 35 else _fill_low)
		)

		var supply_pct: int = clampi(int(info.get("supply_bp", 0)) / 100, 0, 100)
		_set_label_text(supply_label, "%s: %d%%" % [UiStore.tr_key("ui_inspector_supply"), supply_pct])
		supply_bar.value = float(supply_pct)
		supply_bar.add_theme_stylebox_override(
			"fill",
			_fill_high if supply_pct >= 70 else (_fill_mid if supply_pct >= 35 else _fill_low)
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
	if animate_reveal:
		_play_reveal_tween()
	else:
		modulate.a = 1.0

func _play_reveal_tween() -> void:
	var final_top := offset_top
	var final_bottom := offset_bottom
	modulate.a = 0.0
	offset_top = final_top + REVEAL_SLIDE_PX
	offset_bottom = final_bottom + REVEAL_SLIDE_PX
	_reveal_tween = create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	_reveal_tween.tween_property(self, "modulate:a", 1.0, REVEAL_DURATION_S)
	_reveal_tween.tween_property(self, "offset_top", final_top, REVEAL_DURATION_S)
	_reveal_tween.tween_property(self, "offset_bottom", final_bottom, REVEAL_DURATION_S)

func _fit_bottom_anchor() -> void:
	if not visible:
		return
	var base_x := INSPECTOR_LEFT_OPEN if _drawer_open else INSPECTOR_LEFT_CLOSED
	var target_w := INSPECTOR_TARGET_W
	offset_left = base_x
	offset_right = base_x + target_w
	size.x = target_w
	var min_sz := get_combined_minimum_size()
	target_w = maxf(target_w, min_sz.x)
	offset_right = base_x + target_w
	offset_bottom = INSPECTOR_BOTTOM_OFFSET
	offset_top = INSPECTOR_BOTTOM_OFFSET - min_sz.y
	size = Vector2(target_w, min_sz.y)
