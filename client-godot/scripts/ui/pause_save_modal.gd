extends ColorRect

## Pause, Save/Load (`.kurosave`) & Settings Modals using Brand Kit OrnateModal (SCREEN_BLUEPRINTS.md §4, T-22).

signal modal_closed
signal return_main_menu_requested
signal quit_requested
signal game_loaded_enter_gameplay

const EMBLEMS := {
	"bloc_northeast": preload("res://assets/ui/emblems/bloc_northeast.png"),
	"bloc_central_highlands": preload("res://assets/ui/emblems/bloc_central_highlands.png"),
	"bloc_gulf_south": preload("res://assets/ui/emblems/bloc_gulf_south.png"),
	"bloc_north": preload("res://assets/ui/emblems/bloc_north.png"),
	"bloc_west": preload("res://assets/ui/emblems/bloc_west.png"),
	"bloc_bajio": preload("res://assets/ui/emblems/bloc_bajio.png"),
	"bloc_northwest": preload("res://assets/ui/emblems/bloc_northwest.png"),
	"bloc_yucatan": preload("res://assets/ui/emblems/bloc_yucatan.png"),
}

const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)

var _mode: String = "pause" # "pause" | "save" | "load" | "settings"
var _from_main_menu: bool = false
var _confirm_overwrite_slot: String = ""
var _modal_box: PanelContainer = null
var _title_lbl: Label = null
var _body_box: VBoxContainer = null
var _footer_lbl: Label = null
var _notice_lbl: Label = null

func _ready() -> void:
	visible = false
	color = Color(0.051, 0.067, 0.090, 0.56)
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build_shell()
	UiStore.language_changed.connect(func(_l: String) -> void:
		if visible:
			_rebuild_body()
	)
	UiStore.save_notice_updated.connect(func(notice: String) -> void:
		if visible and _notice_lbl != null:
			_notice_lbl.text = notice
			_notice_lbl.visible = true
			if _mode == "save" or _mode == "load":
				_rebuild_body()
	)

func _build_shell() -> void:
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)

	_modal_box = PanelContainer.new()
	_modal_box.theme_type_variation = &"OrnateModal"
	_modal_box.custom_minimum_size = Vector2(440.0, 360.0)
	center.add_child(_modal_box)

	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", 10)
	_modal_box.add_child(root)

	var hdr := HBoxContainer.new()
	root.add_child(hdr)
	_title_lbl = Label.new()
	_title_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_title_lbl.add_theme_font_size_override("font_size", 16)
	_title_lbl.add_theme_color_override("font_color", COL_BRASS)
	hdr.add_child(_title_lbl)

	var close_btn := Button.new()
	close_btn.text = "×"
	close_btn.custom_minimum_size = Vector2(28.0, 28.0)
	close_btn.focus_mode = Control.FOCUS_NONE
	close_btn.pressed.connect(close_modal)
	hdr.add_child(close_btn)

	root.add_child(HSeparator.new())

	_notice_lbl = Label.new()
	_notice_lbl.visible = false
	_notice_lbl.add_theme_font_size_override("font_size", 12)
	_notice_lbl.add_theme_color_override("font_color", COL_POS)
	root.add_child(_notice_lbl)

	_body_box = VBoxContainer.new()
	_body_box.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_body_box.add_theme_constant_override("separation", 8)
	root.add_child(_body_box)

	root.add_child(HSeparator.new())
	_footer_lbl = Label.new()
	_footer_lbl.add_theme_font_size_override("font_size", 11)
	_footer_lbl.add_theme_color_override("font_color", COL_MUTED)
	root.add_child(_footer_lbl)

func open_modal(mode: String, from_main_menu: bool = false) -> void:
	_mode = mode
	_from_main_menu = from_main_menu
	_confirm_overwrite_slot = ""
	if not from_main_menu:
		UiStore.set_paused(true)
	_notice_lbl.visible = false
	visible = true
	_rebuild_body()

func close_modal() -> void:
	if not visible:
		return
	visible = false
	modal_closed.emit()

func _clear_body() -> void:
	for c in _body_box.get_children():
		c.queue_free()

func _rebuild_body() -> void:
	_clear_body()
	var d := str(UiStore.top_bar_cache.get("date", "1900-01-01"))
	var chk := str(UiStore.top_bar_cache.get("checksum", "--------"))
	if chk.length() > 8:
		chk = chk.substr(0, 8)
	_footer_lbl.text = "%s  ·  BLAKE3 %s  ·  Total Horizon v0.1.0" % [d, chk]

	match _mode:
		"pause":
			_modal_box.custom_minimum_size = Vector2(390.0, 350.0)
			_title_lbl.text = UiStore.tr_key("modal_pause_title")
			_add_menu_btn(UiStore.tr_key("modal_pause_resume"), close_modal)
			_add_menu_btn(UiStore.tr_key("modal_pause_save"), func() -> void: open_modal("save", false))
			_add_menu_btn(UiStore.tr_key("modal_pause_load"), func() -> void: open_modal("load", false))
			_add_menu_btn(UiStore.tr_key("modal_pause_settings"), func() -> void: open_modal("settings", false))
			_add_menu_btn(UiStore.tr_key("modal_pause_main_menu"), func() -> void:
				visible = false
				return_main_menu_requested.emit()
			)
			_add_menu_btn(UiStore.tr_key("modal_pause_quit"), func() -> void: quit_requested.emit())
		"save", "load":
			_modal_box.custom_minimum_size = Vector2(610.0, 420.0)
			_title_lbl.text = UiStore.tr_key("modal_save_title" if _mode == "save" else "modal_load_title")
			_build_save_load_slots()
		"settings":
			_modal_box.custom_minimum_size = Vector2(540.0, 360.0)
			_title_lbl.text = UiStore.tr_key("modal_settings_title")
			_build_settings_body()

func _add_menu_btn(label: String, cb: Callable) -> void:
	var b := Button.new()
	b.text = label
	b.custom_minimum_size = Vector2(0.0, 38.0)
	b.focus_mode = Control.FOCUS_NONE
	b.pressed.connect(cb)
	_body_box.add_child(b)

func _build_save_load_slots() -> void:
	var saves: Array = UiStore.list_saves()
	var by_slot: Dictionary = {}
	for s in saves:
		by_slot[str(s.get("slot_name", ""))] = s

	var slots := [
		["manual", UiStore.tr_key("modal_save_manual"), true],
		["quicksave", UiStore.tr_key("modal_save_quick"), true],
		["autosave", UiStore.tr_key("modal_save_autosave"), false],
	]
	for entry in slots:
		var slot_id: String = entry[0]
		var slot_label: String = entry[1]
		var writable: bool = entry[2]
		var meta: Dictionary = by_slot.get(slot_id, {})
		var exists := not meta.is_empty()

		var card := PanelContainer.new()
		var sb := StyleBoxFlat.new()
		sb.bg_color = Color(0.098, 0.122, 0.161, 0.92)
		sb.border_color = Color(0.271, 0.329, 0.420, 0.85)
		sb.set_border_width_all(1)
		sb.set_corner_radius_all(3)
		sb.set_content_margin_all(10.0)
		card.add_theme_stylebox_override("panel", sb)
		_body_box.add_child(card)

		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 12)
		card.add_child(row)

		var emb := TextureRect.new()
		emb.custom_minimum_size = Vector2(36.0, 36.0)
		emb.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		emb.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		var bkey := str(meta.get("player_bloc_key", "bloc_northeast"))
		emb.texture = EMBLEMS.get(bkey, EMBLEMS["bloc_northeast"])
		emb.modulate.a = 1.0 if exists else 0.25
		row.add_child(emb)

		var info := VBoxContainer.new()
		info.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(info)

		var name_l := Label.new()
		name_l.text = slot_label
		name_l.add_theme_font_size_override("font_size", 14)
		name_l.add_theme_color_override("font_color", COL_TEXT)
		info.add_child(name_l)

		var sub_l := Label.new()
		sub_l.add_theme_font_size_override("font_size", 11)
		sub_l.add_theme_color_override("font_color", COL_MUTED)
		if exists:
			var kb := maxi(1, int(meta.get("file_size_bytes", 0)) / 1024)
			var chk := str(meta.get("checksum_short", ""))
			if chk.length() > 8:
				chk = chk.substr(0, 8)
			sub_l.text = "%s  ·  %s  ·  %d KB  ·  %s" % [
				UiStore.tr_key(bkey),
				str(meta.get("sim_date", "1900-01-01")),
				kb,
				chk,
			]
		else:
			sub_l.text = UiStore.tr_key("modal_save_empty")
		info.add_child(sub_l)

		if _mode == "save" and writable:
			var save_b := Button.new()
			var confirming := (_confirm_overwrite_slot == slot_id)
			save_b.text = UiStore.tr_key("modal_save_overwrite" if confirming else "modal_save_btn")
			save_b.custom_minimum_size = Vector2(138.0, 32.0)
			save_b.focus_mode = Control.FOCUS_NONE
			save_b.pressed.connect(func() -> void:
				if exists and _confirm_overwrite_slot != slot_id:
					_confirm_overwrite_slot = slot_id
					_rebuild_body()
				else:
					_confirm_overwrite_slot = ""
					UiStore.save_game(slot_id)
			)
			row.add_child(save_b)
		elif _mode == "load":
			var load_b := Button.new()
			load_b.text = UiStore.tr_key("modal_load_btn")
			load_b.custom_minimum_size = Vector2(110.0, 32.0)
			load_b.disabled = not exists
			load_b.focus_mode = Control.FOCUS_NONE
			load_b.pressed.connect(func() -> void:
				UiStore.load_game(slot_id)
				visible = false
				game_loaded_enter_gameplay.emit()
			)
			row.add_child(load_b)

	var back_b := Button.new()
	back_b.text = UiStore.tr_key("setup_back" if not _from_main_menu else "settings_close")
	back_b.custom_minimum_size = Vector2(120.0, 32.0)
	back_b.size_flags_horizontal = Control.SIZE_SHRINK_END
	back_b.focus_mode = Control.FOCUS_NONE
	back_b.pressed.connect(func() -> void:
		if _from_main_menu:
			close_modal()
		else:
			open_modal("pause", false)
	)
	_body_box.add_child(back_b)

func _build_settings_body() -> void:
	var lang_row := HBoxContainer.new()
	lang_row.add_theme_constant_override("separation", 10)
	_body_box.add_child(lang_row)
	var lang_l := Label.new()
	lang_l.text = UiStore.tr_key("settings_language")
	lang_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	lang_row.add_child(lang_l)
	for pair in [["en", "English"], ["es", "Español"]]:
		var code: String = pair[0]
		var b := Button.new()
		b.text = pair[1]
		b.custom_minimum_size = Vector2(100.0, 32.0)
		b.toggle_mode = true
		b.button_pressed = (UiStore.current_lang == code)
		b.focus_mode = Control.FOCUS_NONE
		b.pressed.connect(func() -> void: UiStore.set_language(code))
		lang_row.add_child(b)

	var scale_row := HBoxContainer.new()
	scale_row.add_theme_constant_override("separation", 8)
	_body_box.add_child(scale_row)
	var scale_l := Label.new()
	scale_l.text = UiStore.tr_key("settings_ui_scale")
	scale_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scale_row.add_child(scale_l)
	for pct in [90, 100, 115, 125]:
		var p: int = pct
		var b := Button.new()
		b.text = "%d%%" % p
		b.custom_minimum_size = Vector2(58.0, 30.0)
		b.toggle_mode = true
		b.button_pressed = (UiStore.ui_scale_pct == p)
		b.focus_mode = Control.FOCUS_NONE
		b.pressed.connect(func() -> void:
			UiStore.set_ui_scale_pct(p)
			_rebuild_body()
		)
		scale_row.add_child(b)

	var rm_chk := CheckBox.new()
	rm_chk.text = UiStore.tr_key("settings_reduced_motion")
	rm_chk.button_pressed = UiStore.reduced_motion
	rm_chk.focus_mode = Control.FOCUS_NONE
	rm_chk.toggled.connect(func(v: bool) -> void: UiStore.set_reduced_motion(v))
	_body_box.add_child(rm_chk)

	var perf_chk := CheckBox.new()
	perf_chk.text = UiStore.tr_key("settings_show_perf")
	perf_chk.button_pressed = UiStore.show_perf_telemetry
	perf_chk.focus_mode = Control.FOCUS_NONE
	perf_chk.toggled.connect(func(v: bool) -> void: UiStore.set_show_perf_telemetry(v))
	_body_box.add_child(perf_chk)

	var sp := Control.new()
	sp.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_body_box.add_child(sp)

	var close_b := Button.new()
	close_b.text = UiStore.tr_key("settings_close")
	close_b.custom_minimum_size = Vector2(120.0, 34.0)
	close_b.size_flags_horizontal = Control.SIZE_SHRINK_END
	close_b.focus_mode = Control.FOCUS_NONE
	close_b.pressed.connect(func() -> void:
		if _from_main_menu:
			close_modal()
		else:
			open_modal("pause", false)
	)
	_body_box.add_child(close_b)
