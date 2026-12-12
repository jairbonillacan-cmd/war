extends VBoxContainer

## Tab 2 — Weapons & Tech Drawer (W) strictly matching SCREEN_BLUEPRINTS.md §6.2.
## Sub-tab A: 3-Axis Weapon Designer & Production Lines (weapons_designer_view.gd).
## Sub-tab B: 10-Node Tech Tree (3x3 columns + full-width Platinum Horizon Frontier 2100+ node).

const DesignerViewScript = preload("res://scripts/ui/weapons_designer_view.gd")
const ICON_FRONTIER: Texture2D = preload("res://assets/brand/icons/icon_tech_frontier.png")

const COL_BG := Color(0.106, 0.133, 0.176, 0.96)
const COL_LOCKED := Color(0.082, 0.102, 0.133, 0.85)
const COL_BORDER := Color(0.270, 0.330, 0.420, 0.90)
const COL_INTEL := Color(0.306, 0.604, 0.839, 1.0)
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)
const COL_FRONTIER := Color(0.875, 0.812, 0.651, 1.0)
const COL_FRONTIER_BG := Color(0.169, 0.157, 0.118, 0.95)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_TROUGH := Color(0.048, 0.062, 0.088, 0.98)

var _active_subtab: int = 0
var _btn_designer: Button = null
var _btn_tech: Button = null
var _designer_view: Control = null
var _tech_container: VBoxContainer = null
var _tech_data: Dictionary = {}

func _ready() -> void:
	add_theme_constant_override("separation", 8)
	var sub_row := HBoxContainer.new()
	sub_row.add_theme_constant_override("separation", 6)
	add_child(sub_row)

	_btn_designer = Button.new()
	_btn_designer.toggle_mode = true
	_btn_designer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_btn_designer.custom_minimum_size = Vector2(0.0, 28.0)
	_btn_designer.add_theme_font_size_override("font_size", 12)
	_btn_designer.pressed.connect(func() -> void: set_subtab(0))
	sub_row.add_child(_btn_designer)

	_btn_tech = Button.new()
	_btn_tech.toggle_mode = true
	_btn_tech.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_btn_tech.custom_minimum_size = Vector2(0.0, 28.0)
	_btn_tech.add_theme_font_size_override("font_size", 12)
	_btn_tech.pressed.connect(func() -> void: set_subtab(1))
	sub_row.add_child(_btn_tech)

	_designer_view = DesignerViewScript.new()
	add_child(_designer_view)

	_tech_container = VBoxContainer.new()
	_tech_container.add_theme_constant_override("separation", 8)
	_tech_container.visible = false
	add_child(_tech_container)

	UiStore.tech_updated.connect(_on_tech_updated)
	UiStore.language_changed.connect(_on_language_changed)
	if not UiStore.tech_cache.is_empty():
		_tech_data = UiStore.tech_cache
	_refresh()

func set_subtab(idx: int) -> void:
	_active_subtab = clampi(idx, 0, 1)
	_designer_view.visible = (_active_subtab == 0)
	_tech_container.visible = (_active_subtab == 1)
	_btn_designer.set_pressed_no_signal(_active_subtab == 0)
	_btn_tech.set_pressed_no_signal(_active_subtab == 1)
	if _active_subtab == 1:
		_rebuild_tech_tree()

func _on_tech_updated(tech: Dictionary, _ver: int) -> void:
	_tech_data = tech
	if visible and _active_subtab == 1:
		_rebuild_tech_tree()

func _on_language_changed(_lang: String) -> void:
	_refresh()

func _refresh() -> void:
	_btn_designer.text = UiStore.tr_key("ui_subtab_designer")
	_btn_tech.text = UiStore.tr_key("ui_subtab_tech")
	_btn_designer.set_pressed_no_signal(_active_subtab == 0)
	_btn_tech.set_pressed_no_signal(_active_subtab == 1)
	_rebuild_tech_tree()

func _rebuild_tech_tree() -> void:
	for child in _tech_container.get_children():
		child.queue_free()

	var nodes: Array = _tech_data.get("nodes", [])
	if nodes.is_empty():
		return

	# 3-Column Branch Headers (Infantry | Armor & Art | Industry) — zero horizontal scroll at 420 px.
	var col_hdrs := HBoxContainer.new()
	col_hdrs.add_theme_constant_override("separation", 6)
	_tech_container.add_child(col_hdrs)
	for bkey in ["tech_branch_inf", "tech_branch_arm", "tech_branch_ind"]:
		var lbl := Label.new()
		lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		lbl.text = UiStore.tr_key(bkey).to_upper()
		lbl.add_theme_font_size_override("font_size", 11)
		lbl.add_theme_color_override("font_color", COL_MUTED)
		col_hdrs.add_child(lbl)

	# 3x3 Grid for Generations I..III.
	var grid := GridContainer.new()
	grid.columns = 3
	grid.add_theme_constant_override("h_separation", 6)
	grid.add_theme_constant_override("v_separation", 6)
	_tech_container.add_child(grid)

	var by_pos: Dictionary = {}
	var frontier_node: Dictionary = {}
	for raw in nodes:
		if not (raw is Dictionary):
			continue
		var n: Dictionary = raw
		if bool(n.get("repeatable", false)):
			frontier_node = n
		else:
			by_pos[Vector2i(int(n.get("branch", 0)), int(n.get("tier", 0)))] = n

	for tier in range(3):
		for branch in range(3):
			var key_pos := Vector2i(branch, tier)
			if by_pos.has(key_pos):
				grid.add_child(_build_tech_card(by_pos[key_pos] as Dictionary, false))
			else:
				grid.add_child(Control.new())

	# Full-Width Bottom Repeatable Horizon Frontier (2100+) Platinum Card.
	if not frontier_node.is_empty():
		_tech_container.add_child(_build_tech_card(frontier_node, true))

func _build_tech_card(n: Dictionary, is_frontier: bool) -> PanelContainer:
	var tid: int = int(n.get("id", 0))
	var state: int = int(n.get("state", 0)) # 0=Locked, 1=Available, 2=Researching, 3=Completed
	var card := PanelContainer.new()
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.custom_minimum_size = Vector2(0.0, 82.0 if is_frontier else 86.0)
	card.mouse_filter = Control.MOUSE_FILTER_STOP

	var st := StyleBoxFlat.new()
	st.bg_color = COL_FRONTIER_BG if is_frontier else (COL_LOCKED if state == 0 else COL_BG)
	st.set_border_width_all(2 if state == 2 or is_frontier else 1)
	if state == 3:
		st.border_color = COL_POS
	elif state == 2:
		st.border_color = COL_INTEL
	elif is_frontier:
		st.border_color = COL_FRONTIER
	else:
		st.border_color = COL_BORDER if state == 1 else Color(0.22, 0.27, 0.34, 0.65)
	st.set_corner_radius_all(4)
	st.content_margin_left = 7.0
	st.content_margin_right = 7.0
	st.content_margin_top = 6.0
	st.content_margin_bottom = 6.0
	card.add_theme_stylebox_override("panel", st)

	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 3)
	card.add_child(box)

	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 6)
	box.add_child(top)
	if is_frontier:
		var ico := TextureRect.new()
		ico.texture = ICON_FRONTIER
		ico.custom_minimum_size = Vector2(20.0, 20.0)
		ico.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		ico.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		top.add_child(ico)

	var title := Label.new()
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.text = UiStore.tr_key(str(n.get("key", "")))
	title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	title.add_theme_font_size_override("font_size", 12 if is_frontier else 11)
	title.add_theme_color_override("font_color", COL_FRONTIER if is_frontier else (COL_MUTED if state == 0 else COL_TEXT))
	top.add_child(title)

	if is_frontier:
		var lvl := Label.new()
		lvl.theme_type_variation = &"TelemetryLabel"
		lvl.text = UiStore.tr_key("tech_lvl_fmt").replace("{lvl}", str(int(n.get("completed_level", 0))))
		lvl.add_theme_font_size_override("font_size", 11)
		lvl.add_theme_color_override("font_color", COL_FRONTIER)
		top.add_child(lvl)

	var fx := Label.new()
	fx.text = UiStore.tr_key(str(n.get("effect_key", "")))
	fx.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	fx.add_theme_font_size_override("font_size", 10)
	fx.add_theme_color_override("font_color", COL_POS if state == 3 else COL_MUTED)
	box.add_child(fx)

	if state == 2:
		var bar := ProgressBar.new()
		bar.custom_minimum_size = Vector2(0.0, 5.0)
		bar.max_value = 100.0
		bar.value = float(int(n.get("progress_bp", 0))) / 100.0
		bar.show_percentage = false
		var b_bg := StyleBoxFlat.new()
		b_bg.bg_color = COL_TROUGH
		var b_fill := StyleBoxFlat.new()
		b_fill.bg_color = COL_INTEL
		bar.add_theme_stylebox_override("background", b_bg)
		bar.add_theme_stylebox_override("fill", b_fill)
		box.add_child(bar)

	var foot := Label.new()
	foot.theme_type_variation = &"TelemetryLabel"
	foot.add_theme_font_size_override("font_size", 10)
	if state == 3:
		foot.text = "✓ " + UiStore.tr_key("tech_state_done")
		foot.add_theme_color_override("font_color", COL_POS)
	elif state == 2:
		foot.text = "%d d" % int(n.get("days_remaining", 0))
		foot.add_theme_color_override("font_color", COL_INTEL)
	elif state == 1:
		foot.text = "%s · %dd" % [UiStore.tr_key("tech_state_available"), int(n.get("cost_days", 90))]
		foot.add_theme_color_override("font_color", COL_FRONTIER if is_frontier else Color(0.851, 0.608, 0.220, 1.0))
	else:
		foot.text = UiStore.tr_key("tech_state_locked")
		foot.add_theme_color_override("font_color", COL_MUTED)
	box.add_child(foot)

	if state == 1:
		card.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		card.gui_input.connect(func(ev: InputEvent) -> void:
			if ev is InputEventMouseButton and (ev as InputEventMouseButton).pressed and (ev as InputEventMouseButton).button_index == MOUSE_BUTTON_LEFT:
				UiStore.start_research(tid)
				card.accept_event()
		)
	return card
