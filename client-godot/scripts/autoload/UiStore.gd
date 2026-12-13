extends Node

## Unidirectional reactive UI store (ADR-011) connected to the native Rust `KuroBridge`.
## Zero simulation logic lives here: dispatches commands and emits signals only on snapshot changes.

signal top_bar_updated(data: Dictionary)
signal lut_updated(lut_bytes: PackedByteArray, location_count: int, lut_version: int)
signal labels_updated(labels: Array, labels_version: int)
signal corps_updated(corps: Array, selected_ids: PackedInt32Array, corps_version: int)
signal battles_updated(battles: Array, alerts: Array, battles_version: int)
signal supply_overlay_updated(frontlines: Array, rails: Array, hubs: Array)
signal production_updated(prod: Dictionary, production_version: int)
signal tech_updated(tech: Dictionary, tech_version: int)
signal country_updated(country: Dictionary, country_version: int)
signal diplomacy_updated(diplomacy: Dictionary, diplomacy_version: int)
signal events_updated(events: Dictionary, events_version: int)
signal peace_modal_requested(defender_nation_id: int)
signal drawer_state_changed(open: bool)
signal forecast_updated(forecast: Dictionary)
signal selected_location_updated(info: Dictionary)
signal console_updated(lines: PackedStringArray)
signal language_changed(lang: String)
signal debug_ids_toggled(enabled: bool)
signal save_notice_updated(notice: String)
signal settings_changed()

var bridge: Node = null
var last_snapshot_version: int = -1
var last_lut_version: int = -1
var last_labels_version: int = -1
var last_corps_version: int = -1
var last_battles_version: int = -1
var last_production_version: int = -1
var last_tech_version: int = -1
var last_country_version: int = -1
var last_diplomacy_version: int = -1
var last_events_version: int = -1
var last_selected_location: int = -2
var last_tick_count: int = -1

var top_bar_cache: Dictionary = {}
var selected_location_cache: Dictionary = {}
var map_labels_cache: Array = []
var corps_cache: Array = []
var selected_corps_cache: PackedInt32Array = PackedInt32Array()
var battles_cache: Array = []
var alerts_cache: Array = []
var frontline_segments_cache: Array = []
var rail_segments_cache: Array = []
var supply_hubs_cache: Array = []
var production_cache: Dictionary = {}
var tech_cache: Dictionary = {}
var country_cache: Dictionary = {}
var diplomacy_cache: Dictionary = {}
var events_cache: Dictionary = {}
var combat_forecast_cache: Dictionary = {}
var map_lut_cache: PackedByteArray = PackedByteArray()
var console_lines_cache: PackedStringArray = PackedStringArray()
var map_info_cache: Dictionary = {}

var current_lang: String = "en"
var l10n_dict: Dictionary = {}
var debug_ids_enabled: bool = false
var reduced_motion: bool = false
var show_perf_telemetry: bool = false
var ui_scale_pct: int = 100
var _last_save_notice: String = ""
var _console_visible: bool = false
var _console_dirty: bool = true

func _ready() -> void:
	if ClassDB.class_exists("KuroBridge"):
		bridge = ClassDB.instantiate("KuroBridge")
		bridge.name = "KuroBridge"
		add_child(bridge)
		map_info_cache = bridge.call("get_map_info_dict")
		_reload_localization(current_lang)
		_poll_now(true)
	else:
		push_error("KuroBridge GDExtension not found. Run tools/dev-build.ps1 first.")

func _process(_delta: float) -> void:
	_poll_now(false)

func _poll_now(force: bool) -> void:
	if bridge == null:
		return
	var ver: int = bridge.call("poll_snapshot_version")
	if force or ver != last_snapshot_version:
		last_snapshot_version = ver
		top_bar_cache = bridge.call("get_top_bar_dict")
		top_bar_updated.emit(top_bar_cache)
		var next_notice: String = str(top_bar_cache.get("last_save_notice", ""))
		if next_notice != _last_save_notice:
			_last_save_notice = next_notice
			if not next_notice.is_empty():
				save_notice_updated.emit(next_notice)

		if _console_visible:
			console_lines_cache = bridge.call("get_console_lines")
			_console_dirty = false
			console_updated.emit(console_lines_cache)
		else:
			_console_dirty = true

		var lut_ver: int = int(top_bar_cache.get("lut_version", 0))
		if force or lut_ver != last_lut_version:
			last_lut_version = lut_ver
			map_lut_cache = bridge.call("get_map_lut_bytes")
			var loc_count: int = int(top_bar_cache.get("location_count", map_info_cache.get("location_count", 84)))
			if map_lut_cache.size() > 0 and map_lut_cache.size() != loc_count * 3 * 4 and map_lut_cache.size() % 12 == 0:
				loc_count = map_lut_cache.size() / 12
			lut_updated.emit(map_lut_cache, loc_count, lut_ver)
			if bridge.has_method("get_frontline_segments_array"):
				frontline_segments_cache = bridge.call("get_frontline_segments_array")
				rail_segments_cache = bridge.call("get_rail_segments_array")
				supply_hubs_cache = bridge.call("get_supply_hubs_array")
				supply_overlay_updated.emit(frontline_segments_cache, rail_segments_cache, supply_hubs_cache)

		var labels_ver: int = int(top_bar_cache.get("labels_version", 0))
		if force or labels_ver != last_labels_version:
			last_labels_version = labels_ver
			map_labels_cache = bridge.call("get_map_labels_array")
			labels_updated.emit(map_labels_cache, labels_ver)

		var corps_ver: int = int(top_bar_cache.get("corps_version", 0))
		if force or corps_ver != last_corps_version:
			last_corps_version = corps_ver
			if bridge.has_method("get_corps_array"):
				corps_cache = bridge.call("get_corps_array")
				selected_corps_cache = bridge.call("get_selected_corps_ids")
				corps_updated.emit(corps_cache, selected_corps_cache, corps_ver)

		var battles_ver: int = int(top_bar_cache.get("battles_version", 0))
		if force or battles_ver != last_battles_version:
			last_battles_version = battles_ver
			if bridge.has_method("get_battles_array"):
				battles_cache = bridge.call("get_battles_array")
				alerts_cache = bridge.call("get_alerts_array")
				battles_updated.emit(battles_cache, alerts_cache, battles_ver)

		var prod_ver: int = int(top_bar_cache.get("production_version", 0))
		if force or prod_ver != last_production_version:
			last_production_version = prod_ver
			if bridge.has_method("get_player_production_dict"):
				production_cache = bridge.call("get_player_production_dict")
				production_updated.emit(production_cache, prod_ver)

		var tech_ver: int = int(top_bar_cache.get("tech_version", 0))
		if force or tech_ver != last_tech_version:
			last_tech_version = tech_ver
			if bridge.has_method("get_player_tech_dict"):
				tech_cache = bridge.call("get_player_tech_dict")
				tech_updated.emit(tech_cache, tech_ver)

		var country_ver: int = int(top_bar_cache.get("country_version", 0))
		if force or country_ver != last_country_version:
			last_country_version = country_ver
			if bridge.has_method("get_player_country_dict"):
				country_cache = bridge.call("get_player_country_dict")
				country_updated.emit(country_cache, country_ver)

		var diplo_ver: int = int(top_bar_cache.get("diplomacy_version", 0))
		if force or diplo_ver != last_diplomacy_version:
			last_diplomacy_version = diplo_ver
			if bridge.has_method("get_player_diplomacy_dict"):
				diplomacy_cache = bridge.call("get_player_diplomacy_dict")
				diplomacy_updated.emit(diplomacy_cache, diplo_ver)

		var ev_ver: int = int(top_bar_cache.get("events_version", 0))
		if force or ev_ver != last_events_version:
			last_events_version = ev_ver
			if bridge.has_method("get_player_events_dict"):
				events_cache = bridge.call("get_player_events_dict")
				events_updated.emit(events_cache, ev_ver)

		if bridge.has_method("get_combat_forecast_dict"):
			var next_fc: Dictionary = bridge.call("get_combat_forecast_dict")
			if next_fc != combat_forecast_cache:
				combat_forecast_cache = next_fc
				forecast_updated.emit(combat_forecast_cache)

		var sel_id: int = int(top_bar_cache.get("selected_location", -1))
		var tick_count: int = int(top_bar_cache.get("tick_count", 0))
		if force or sel_id != last_selected_location or (sel_id >= 0 and tick_count != last_tick_count):
			last_selected_location = sel_id
			selected_location_cache = bridge.call("get_selected_location_dict")
			selected_location_updated.emit(selected_location_cache)
		last_tick_count = tick_count

func set_console_visible(is_visible: bool) -> void:
	_console_visible = is_visible
	if is_visible and _console_dirty and bridge != null:
		console_lines_cache = bridge.call("get_console_lines")
		_console_dirty = false
		console_updated.emit(console_lines_cache)

func tr_key(key: String) -> String:
	if l10n_dict.has(key):
		return str(l10n_dict[key])
	return key

func toggle_language() -> void:
	var next_lang := "es" if current_lang == "en" else "en"
	set_language(next_lang)

func set_language(lang: String) -> void:
	var normalized := "es" if lang.to_lower() == "es" else "en"
	if normalized == current_lang and not l10n_dict.is_empty():
		return
	current_lang = normalized
	_reload_localization(current_lang)
	language_changed.emit(current_lang)
	if not top_bar_cache.is_empty():
		top_bar_updated.emit(top_bar_cache)
	if not selected_location_cache.is_empty():
		selected_location_updated.emit(selected_location_cache)

func _reload_localization(lang: String) -> void:
	if bridge == null:
		return
	l10n_dict = bridge.call("get_localization_dict", lang)

func get_map_info() -> Dictionary:
	return map_info_cache

func toggle_pause() -> void:
	if bridge != null:
		bridge.call("toggle_pause")

func set_paused(paused: bool) -> void:
	if bridge != null:
		bridge.call("set_paused", paused)

func set_speed(speed: int) -> void:
	if bridge != null:
		bridge.call("set_speed", clampi(speed, 0, 5))

func adjust_speed(delta: int) -> void:
	var cur: int = int(top_bar_cache.get("speed", 1))
	if bool(top_bar_cache.get("paused", true)) and delta > 0:
		set_speed(maxi(1, cur))
		return
	set_speed(clampi(cur + delta, 1, 5))

func set_map_mode(mode: int) -> void:
	if bridge != null:
		bridge.call("set_map_mode", clampi(mode, 0, 2))

func set_hover_location(loc_id: int) -> void:
	if bridge != null:
		bridge.call("set_hover_location", loc_id)

func select_location(loc_id: int) -> void:
	if bridge != null:
		bridge.call("select_location", loc_id)

func select_corps(ids: PackedInt32Array) -> void:
	if bridge != null and bridge.has_method("select_corps"):
		bridge.call("select_corps", ids)

func order_move_corps(corps_id: int, target_loc: int, append_queue: bool = false) -> void:
	if bridge != null and bridge.has_method("order_move_corps"):
		bridge.call("order_move_corps", corps_id, target_loc, append_queue)

func halt_corps(corps_id: int) -> void:
	if bridge != null and bridge.has_method("halt_corps"):
		bridge.call("halt_corps", corps_id)

func declare_war(attacker: int, defender: int) -> void:
	if bridge != null and bridge.has_method("declare_war"):
		bridge.call("declare_war", attacker, defender)

func set_fort_level(location: int, level: int) -> void:
	if bridge != null and bridge.has_method("set_fort_level"):
		bridge.call("set_fort_level", location, level)

func set_frontline_order(corps_id: int, order: int) -> void:
	if bridge != null and bridge.has_method("set_frontline_order"):
		bridge.call("set_frontline_order", corps_id, clampi(order, 0, 2))

func design_weapon_model(family: int, model_name: String, attack_pts: int, defense_pts: int, mass_prod_pts: int) -> void:
	if bridge != null and bridge.has_method("design_weapon_model"):
		bridge.call("design_weapon_model", clampi(family, 0, 2), model_name, clampi(attack_pts, 0, 5), clampi(defense_pts, 0, 5), clampi(mass_prod_pts, 0, 5))

func set_production_factories(family: int, factories: int) -> void:
	if bridge != null and bridge.has_method("set_production_factories"):
		bridge.call("set_production_factories", clampi(family, 0, 2), maxi(0, factories))

func start_research(tech_id: int) -> void:
	if bridge != null and bridge.has_method("start_research"):
		bridge.call("start_research", tech_id)

func recruit_corps(location_id: int, inf: int, art: int, arm: int) -> void:
	if bridge != null and bridge.has_method("recruit_corps"):
		bridge.call("recruit_corps", location_id, inf, art, arm)

func set_law(category: int, tier: int) -> void:
	if bridge != null and bridge.has_method("set_law"):
		bridge.call("set_law", clampi(category, 0, 2), clampi(tier, 0, 2))

func queue_building(state_id: int, building: int) -> void:
	if bridge != null and bridge.has_method("queue_building"):
		bridge.call("queue_building", state_id, clampi(building, 0, 3))

func improve_relations(target_id: int) -> void:
	if bridge != null and bridge.has_method("improve_relations"):
		bridge.call("improve_relations", target_id)

func propose_alliance(target_id: int) -> void:
	if bridge != null and bridge.has_method("propose_alliance"):
		bridge.call("propose_alliance", target_id)

func break_alliance(target_id: int) -> void:
	if bridge != null and bridge.has_method("break_alliance"):
		bridge.call("break_alliance", target_id)

func offer_peace(defender_id: int, annex_state_ids: PackedInt32Array) -> void:
	if bridge != null and bridge.has_method("offer_peace"):
		bridge.call("offer_peace", defender_id, annex_state_ids)

func market_trade(commodity_key: String, is_buy: bool, batches: int) -> void:
	if bridge != null and bridge.has_method("market_trade"):
		bridge.call("market_trade", commodity_key, is_buy, batches)

func open_peace_modal(defender_id: int) -> void:
	peace_modal_requested.emit(defender_id)

func choose_event_option(event_idx: int, option_index: int) -> void:
	if bridge != null and bridge.has_method("choose_event_option"):
		bridge.call("choose_event_option", event_idx, option_index)

func dismiss_news() -> void:
	if bridge != null and bridge.has_method("dismiss_news"):
		bridge.call("dismiss_news")

func start_new_campaign(player_nation: int, observe_mode: bool = false) -> void:
	if bridge != null and bridge.has_method("start_new_campaign"):
		bridge.call("start_new_campaign", clampi(player_nation, 0, 7), observe_mode)

func save_game(slot_name: String) -> void:
	if bridge != null and bridge.has_method("save_game"):
		bridge.call("save_game", slot_name)

func load_game(slot_name: String) -> void:
	if bridge != null and bridge.has_method("load_game"):
		bridge.call("load_game", slot_name)

func list_saves() -> Array:
	if bridge != null and bridge.has_method("list_saves_array"):
		return bridge.call("list_saves_array")
	return []

func get_scenario_blocs() -> Array:
	if bridge != null and bridge.has_method("get_scenario_blocs_array"):
		return bridge.call("get_scenario_blocs_array")
	return []

func set_reduced_motion(enabled: bool) -> void:
	if reduced_motion != enabled:
		reduced_motion = enabled
		settings_changed.emit()

func set_show_perf_telemetry(enabled: bool) -> void:
	if show_perf_telemetry != enabled:
		show_perf_telemetry = enabled
		settings_changed.emit()

func set_ui_scale_pct(pct: int) -> void:
	var clamped := clampi(pct, 90, 125)
	if ui_scale_pct != clamped:
		ui_scale_pct = clamped
		var win := get_window()
		if win != null:
			win.content_scale_factor = float(clamped) / 100.0
		settings_changed.emit()

func set_drawer_open(is_open: bool) -> void:
	drawer_state_changed.emit(is_open)

func pick_location_at_uv(u: float, v: float) -> int:
	if bridge == null or not is_finite(u) or not is_finite(v):
		return -1
	return bridge.call("pick_location_at_uv", u, v)

func pick_location_at_lon_lat(lon_deg: float, lat_deg: float) -> int:
	if bridge == null or not is_finite(lon_deg) or not is_finite(lat_deg):
		return -1
	if absf(lat_deg) > 90.0:
		return -1
	if bridge.has_method("pick_location_at_lon_lat"):
		return int(bridge.call("pick_location_at_lon_lat", lon_deg, lat_deg))
	var lon_min: float = float(map_info_cache.get("mexico_lon_min", -118.5))
	var lon_max: float = float(map_info_cache.get("mexico_lon_max", -86.5))
	var lat_min: float = float(map_info_cache.get("mexico_lat_min", 14.0))
	var lat_max: float = float(map_info_cache.get("mexico_lat_max", 33.0))
	if lon_deg < lon_min or lon_deg > lon_max or lat_deg < lat_min or lat_deg > lat_max:
		return -1
	var u: float = (lon_deg - lon_min) / maxf(lon_max - lon_min, 0.001)
	var v: float = (lat_max - lat_deg) / maxf(lat_max - lat_min, 0.001)
	return pick_location_at_uv(u, v)

func exec_debug_command(line: String) -> String:
	var trimmed := line.strip_edges()
	if trimmed.to_lower() == "toggle_debug_ids":
		debug_ids_enabled = not debug_ids_enabled
		debug_ids_toggled.emit(debug_ids_enabled)
		return "-> debug_ids = %s" % ("ON" if debug_ids_enabled else "OFF")
	if bridge == null:
		return "[error] KuroBridge is not initialized."
	return str(bridge.call("exec_debug_command", trimmed))

func is_bridge_ready() -> bool:
	return bridge != null
