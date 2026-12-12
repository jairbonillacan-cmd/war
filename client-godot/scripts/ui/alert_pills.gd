extends VBoxContainer

## Non-blocking Tier-3 Tactical Alert Pills (T-14, NEWS_AND_EVENTS_SYSTEM.md §4.2-4.5).
## Docked top-right below TopBar (280x36 px, max 3 visible + overflow), left-click pans camera,
## right-click dismisses cleanly without blocking simulation or map clicks.

const ICON_WAR: Texture2D = preload("res://assets/brand/icons/icon_alert_war.png")
const ICON_ENCIRCLE: Texture2D = preload("res://assets/brand/icons/icon_alert_encirclement.png")
const ICON_CAPITAL: Texture2D = preload("res://assets/brand/icons/icon_alert_capital_capture.png")

const COL_P0 := Color(0.922, 0.424, 0.388, 1.0)
const COL_P1 := Color(0.898, 0.663, 0.231, 1.0)
const COL_P2 := Color(0.239, 0.722, 0.478, 1.0)
const COL_BG := Color(0.082, 0.102, 0.133, 0.94)
const COL_BG_P0 := Color(0.200, 0.090, 0.098, 0.94)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)

@export var camera_path: NodePath

var _cam: Camera3D = null
var _dismissed_ids: Dictionary = {}
var _alerts: Array = []

func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_theme_constant_override("separation", 6)
	if not camera_path.is_empty():
		_cam = get_node_or_null(camera_path) as Camera3D
	UiStore.battles_updated.connect(_on_battles_updated)
	UiStore.language_changed.connect(_on_language_changed)
	if not UiStore.alerts_cache.is_empty():
		_on_battles_updated(UiStore.battles_cache, UiStore.alerts_cache, UiStore.last_battles_version)

func _on_battles_updated(_battles: Array, alerts: Array, _ver: int) -> void:
	_alerts = alerts
	_rebuild()

func _on_language_changed(_lang: String) -> void:
	_rebuild()

func _icon_for_kind(kind: int) -> Texture2D:
	if kind == 1 or kind == 2:
		return ICON_ENCIRCLE
	if kind >= 3:
		return ICON_CAPITAL
	return ICON_WAR

func _color_for_priority(prio: int) -> Color:
	if prio == 0:
		return COL_P0
	if prio == 1:
		return COL_P1
	return COL_P2

func _rebuild() -> void:
	for child in get_children():
		child.queue_free()

	var visible_alerts: Array[Dictionary] = []
	for raw in _alerts:
		if raw is Dictionary and not _dismissed_ids.has(int((raw as Dictionary).get("id", -1))):
			visible_alerts.append(raw as Dictionary)

	var limit := mini(visible_alerts.size(), 3)
	for i in range(limit):
		_add_pill(visible_alerts[i])

	if visible_alerts.size() > 3:
		var more := Label.new()
		more.text = "+%d" % (visible_alerts.size() - 3)
		more.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		more.add_theme_font_size_override("font_size", 11)
		more.add_theme_color_override("font_color", COL_MUTED)
		add_child(more)

func _add_pill(a: Dictionary) -> void:
	var prio: int = int(a.get("priority", 1))
	var accent := _color_for_priority(prio)

	var panel := PanelContainer.new()
	panel.custom_minimum_size = Vector2(280.0, 36.0)
	panel.mouse_filter = Control.MOUSE_FILTER_STOP
	panel.mouse_force_pass_scroll_events = false
	var st := StyleBoxFlat.new()
	st.bg_color = COL_BG_P0 if prio == 0 else COL_BG
	st.border_width_left = 3
	st.border_width_top = 1
	st.border_width_right = 1
	st.border_width_bottom = 1
	st.border_color = accent
	st.set_corner_radius_all(3)
	st.content_margin_left = 8.0
	st.content_margin_right = 8.0
	st.content_margin_top = 4.0
	st.content_margin_bottom = 4.0
	panel.add_theme_stylebox_override("panel", st)

	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	panel.add_child(row)

	var icon := TextureRect.new()
	icon.texture = _icon_for_kind(int(a.get("kind", 0)))
	icon.custom_minimum_size = Vector2(22.0, 22.0)
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	row.add_child(icon)

	var title := UiStore.tr_key(str(a.get("title_key", "")))
	var arg := UiStore.tr_key(str(a.get("arg_key", "")))
	var lbl := Label.new()
	lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	lbl.text = "%s · %s" % [title, arg] if not arg.is_empty() else title
	lbl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	lbl.add_theme_font_size_override("font_size", 12)
	lbl.add_theme_color_override("font_color", COL_TEXT)
	row.add_child(lbl)

	var days_rem: int = int(a.get("days_remaining", 0))
	if days_rem > 0:
		var badge := Label.new()
		badge.theme_type_variation = &"TelemetryLabel"
		badge.text = "%d d" % days_rem
		badge.add_theme_font_size_override("font_size", 11)
		badge.add_theme_color_override("font_color", accent)
		row.add_child(badge)

	var aid: int = int(a.get("id", -1))
	var lon: float = float(a.get("lon", -102.0))
	var lat: float = float(a.get("lat", 23.5))
	panel.gui_input.connect(func(ev: InputEvent) -> void:
		if ev is InputEventMouseButton and (ev as InputEventMouseButton).pressed:
			var mb := ev as InputEventMouseButton
			if mb.button_index == MOUSE_BUTTON_LEFT and _cam != null:
				_cam.call("set_view_geo_immediate", lon, lat, 7.5)
				panel.accept_event()
			elif mb.button_index == MOUSE_BUTTON_RIGHT:
				_dismissed_ids[aid] = true
				_rebuild()
				panel.accept_event()
	)
	add_child(panel)
