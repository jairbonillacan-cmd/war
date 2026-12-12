extends PanelContainer

## Hover Combat Forecast Card + Active Battle Card (T-14, SCREEN_BLUEPRINTS.md §8).
## Driven by the exact single-source `evaluate_combat_modifiers()` payload from `kuro-core`.

const CARD_WIDTH: float = 296.0
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)
const COL_WARN := Color(0.898, 0.663, 0.231, 1.0)
const COL_DANGER := Color(0.922, 0.424, 0.388, 1.0)
const COL_BG := Color(0.106, 0.133, 0.176, 0.96)
const COL_TINT_POS := Color(0.082, 0.180, 0.141, 0.94)
const COL_TINT_WARN := Color(0.192, 0.145, 0.078, 0.94)
const COL_TINT_DANGER := Color(0.200, 0.090, 0.098, 0.94)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)

var _vbox: VBoxContainer = null
var _header_panel: PanelContainer = null
var _verdict_lbl: Label = null
var _ratio_lbl: Label = null
var _matchup_lbl: Label = null
var _mods_header: Label = null
var _mods_box: VBoxContainer = null
var _footer_lbl: Label = null

var _style_root: StyleBoxFlat = null
var _style_header: StyleBoxFlat = null
var _pinned_mode: bool = false
var _last_forecast: Dictionary = {}
var _last_battle: Dictionary = {}

func _ready() -> void:
	visible = false
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	custom_minimum_size = Vector2(CARD_WIDTH, 0.0)
	_build_ui()
	UiStore.forecast_updated.connect(_on_forecast_updated)
	UiStore.battles_updated.connect(_on_battles_updated)
	UiStore.language_changed.connect(_on_language_changed)

func _build_ui() -> void:
	_style_root = StyleBoxFlat.new()
	_style_root.bg_color = COL_BG
	_style_root.set_border_width_all(1)
	_style_root.border_color = COL_WARN
	_style_root.set_corner_radius_all(4)
	_style_root.content_margin_left = 10.0
	_style_root.content_margin_right = 10.0
	_style_root.content_margin_top = 8.0
	_style_root.content_margin_bottom = 8.0
	add_theme_stylebox_override("panel", _style_root)

	_vbox = VBoxContainer.new()
	_vbox.add_theme_constant_override("separation", 6)
	add_child(_vbox)

	_style_header = StyleBoxFlat.new()
	_style_header.bg_color = COL_TINT_POS
	_style_header.set_corner_radius_all(3)
	_style_header.content_margin_left = 8.0
	_style_header.content_margin_right = 8.0
	_style_header.content_margin_top = 4.0
	_style_header.content_margin_bottom = 4.0

	_header_panel = PanelContainer.new()
	_header_panel.add_theme_stylebox_override("panel", _style_header)
	_vbox.add_child(_header_panel)

	var hrow := HBoxContainer.new()
	_header_panel.add_child(hrow)

	_verdict_lbl = Label.new()
	_verdict_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_verdict_lbl.add_theme_font_size_override("font_size", 12)
	hrow.add_child(_verdict_lbl)

	_ratio_lbl = Label.new()
	_ratio_lbl.theme_type_variation = &"TelemetryLabel"
	_ratio_lbl.add_theme_font_size_override("font_size", 12)
	hrow.add_child(_ratio_lbl)

	_matchup_lbl = Label.new()
	_matchup_lbl.add_theme_font_size_override("font_size", 12)
	_matchup_lbl.add_theme_color_override("font_color", COL_TEXT)
	_matchup_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_vbox.add_child(_matchup_lbl)

	_mods_header = Label.new()
	_mods_header.add_theme_font_size_override("font_size", 11)
	_mods_header.add_theme_color_override("font_color", COL_MUTED)
	_vbox.add_child(_mods_header)

	_mods_box = VBoxContainer.new()
	_mods_box.add_theme_constant_override("separation", 2)
	_vbox.add_child(_mods_box)

	var sep := HSeparator.new()
	_vbox.add_child(sep)

	_footer_lbl = Label.new()
	_footer_lbl.add_theme_font_size_override("font_size", 11)
	_footer_lbl.add_theme_color_override("font_color", COL_MUTED)
	_vbox.add_child(_footer_lbl)

func _on_forecast_updated(fc: Dictionary) -> void:
	_last_forecast = fc
	_refresh()

func _on_battles_updated(battles: Array, _alerts: Array, _ver: int) -> void:
	_last_battle = battles[0] if (not battles.is_empty() and battles[0] is Dictionary) else {}
	_refresh()

func _on_language_changed(_lang: String) -> void:
	_refresh()

func _process(_delta: float) -> void:
	if visible and not _pinned_mode:
		_place_near_cursor(get_viewport().get_mouse_position())

func _place_near_cursor(mouse_pos: Vector2) -> void:
	var vp := get_viewport_rect().size
	var sz := get_combined_minimum_size()
	var x := mouse_pos.x + 16.0
	var y := mouse_pos.y + 16.0
	if x + sz.x > vp.x - 12.0:
		x = mouse_pos.x - sz.x - 16.0
	if y + sz.y > vp.y - 36.0:
		y = vp.y - sz.y - 36.0
	position = Vector2(clampf(x, 12.0, maxf(12.0, vp.x - sz.x - 12.0)), clampf(y, 52.0, maxf(52.0, vp.y - sz.y - 36.0)))

func _apply_verdict(verdict: int, ratio_bp: int) -> void:
	var glyph := "◆"
	var col := COL_WARN
	var tint := COL_TINT_WARN
	var key := "ui_forecast_contested"
	if verdict == 0:
		glyph = "▲"
		col = COL_POS
		tint = COL_TINT_POS
		key = "ui_forecast_advantage"
	elif verdict == 2:
		glyph = "▼"
		col = COL_DANGER
		tint = COL_TINT_DANGER
		key = "ui_forecast_disadvantage"
	_style_root.border_color = col
	_style_header.bg_color = tint
	_verdict_lbl.text = "%s %s" % [glyph, UiStore.tr_key(key)]
	_verdict_lbl.add_theme_color_override("font_color", col)
	var ratio_str := "%.2f" % (float(ratio_bp) / 10000.0)
	_ratio_lbl.text = UiStore.tr_key("ui_forecast_ratio").replace("{ratio}", ratio_str)
	_ratio_lbl.add_theme_color_override("font_color", COL_TEXT)

func _populate_modifiers(mods: Array) -> void:
	for c in _mods_box.get_children():
		c.queue_free()
	_mods_header.text = UiStore.tr_key("ui_forecast_mods")
	_mods_header.visible = not mods.is_empty()
	for raw in mods:
		if not (raw is Dictionary):
			continue
		var m: Dictionary = raw
		var val_bp: int = int(m.get("value_bp", 0))
		var row := HBoxContainer.new()
		var lbl := Label.new()
		lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		lbl.add_theme_font_size_override("font_size", 12)
		var pos := val_bp >= 0
		lbl.text = " %s %s" % ["▲" if pos else "▼", UiStore.tr_key(str(m.get("label_key", "")))]
		lbl.add_theme_color_override("font_color", COL_POS if pos else COL_DANGER)
		var val := Label.new()
		val.theme_type_variation = &"TelemetryLabel"
		val.add_theme_font_size_override("font_size", 12)
		val.text = "%+d%%" % (val_bp / 100)
		val.add_theme_color_override("font_color", COL_POS if pos else COL_DANGER)
		row.add_child(lbl)
		row.add_child(val)
		_mods_box.add_child(row)

func _refresh() -> void:
	if not _last_forecast.is_empty():
		_pinned_mode = false
		visible = true
		_apply_verdict(int(_last_forecast.get("verdict", 1)), int(_last_forecast.get("ratio_bp", 10000)))
		var atk_loc := UiStore.tr_key(str(_last_forecast.get("attacker_loc_key", "")))
		var tgt_loc := UiStore.tr_key(str(_last_forecast.get("target_loc_key", "")))
		var def_owner := UiStore.tr_key(str(_last_forecast.get("defender_owner_key", "")))
		_matchup_lbl.text = "%s -> %s (%s)" % [atk_loc, tgt_loc, def_owner]
		_populate_modifiers(_last_forecast.get("top_modifiers", []) as Array)
		var sup_pct := int(_last_forecast.get("attacker_supply_bp", 10000)) / 100
		_footer_lbl.text = UiStore.tr_key("ui_forecast_footer").replace("{sup}", str(sup_pct))
		size = Vector2(CARD_WIDTH, 0.0)
		reset_size()
		_place_near_cursor(get_viewport().get_mouse_position())
		return

	if not _last_battle.is_empty():
		_pinned_mode = true
		visible = true
		_apply_verdict(int(_last_battle.get("verdict", 1)), int(_last_battle.get("ratio_bp", 10000)))
		var loc_name := UiStore.tr_key(str(_last_battle.get("location_key", "")))
		var atk_name := UiStore.tr_key(str(_last_battle.get("attacker_key", "")))
		var def_name := UiStore.tr_key(str(_last_battle.get("defender_key", "")))
		_matchup_lbl.text = "%s: %s (%s vs %s)" % [UiStore.tr_key("ui_battle_active_header"), loc_name, atk_name, def_name]
		_populate_modifiers(_last_battle.get("top_modifiers", []) as Array)
		_footer_lbl.text = UiStore.tr_key("ui_battle_org_fmt") \
			.replace("{atk}", str(int(_last_battle.get("attacker_org_bp", 0)) / 100)) \
			.replace("{def}", str(int(_last_battle.get("defender_org_bp", 0)) / 100)) \
			.replace("{day}", str(int(_last_battle.get("days_elapsed", 0))))
		size = Vector2(CARD_WIDTH, 0.0)
		reset_size()
		var vp := get_viewport_rect().size
		position = Vector2((vp.x - CARD_WIDTH) * 0.5, 92.0)
		return

	visible = false
