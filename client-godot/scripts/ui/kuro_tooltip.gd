extends PanelContainer

## Commercial Obsidian Brass rich BBCode tooltip with strict viewport-edge clamping (Stage C).
## Zero mouse interception (`MOUSE_FILTER_IGNORE`) and deterministic audit-pin support.

const DEFAULT_MARGIN: float = 12.0
const DEFAULT_OFFSET: Vector2 = Vector2(14.0, 18.0)

@onready var content_label: RichTextLabel = %ContentLabel

var _follow_mouse: bool = false
var _pinned_audit: bool = false
var _active_offset: Vector2 = DEFAULT_OFFSET
var _active_min_top_y: float = 0.0

func _ready() -> void:
	visible = false
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	if content_label != null:
		content_label.mouse_filter = Control.MOUSE_FILTER_IGNORE

func _process(_delta: float) -> void:
	if visible and _follow_mouse and not _pinned_audit:
		var vp := get_viewport()
		if vp != null:
			update_position(vp.get_mouse_position())

static func clamp_tooltip_pos(
	anchor_pos: Vector2,
	tip_size: Vector2,
	vp_size: Vector2,
	margin: float = DEFAULT_MARGIN,
	offset: Vector2 = DEFAULT_OFFSET,
	min_top_y: float = 0.0
) -> Vector2:
	var pos := anchor_pos + offset
	if pos.x + tip_size.x > vp_size.x - margin:
		var flipped_x := anchor_pos.x - tip_size.x - absf(offset.x)
		pos.x = flipped_x if flipped_x >= margin else (vp_size.x - tip_size.x - margin)
	if min_top_y > 0.0:
		pos.y = maxf(pos.y, min_top_y)
	if pos.y + tip_size.y > vp_size.y - margin:
		var flipped_y := anchor_pos.y - tip_size.y - maxf(absf(offset.y), 12.0)
		pos.y = flipped_y if flipped_y >= margin else (vp_size.y - tip_size.y - margin)
	var floor_y := maxf(margin, min_top_y) if (min_top_y > 0.0 and min_top_y + tip_size.y <= vp_size.y - margin) else margin
	var max_x := maxf(margin, vp_size.x - tip_size.x - margin)
	var max_y := maxf(floor_y, vp_size.y - tip_size.y - margin)
	return Vector2(clampf(pos.x, margin, max_x), clampf(pos.y, floor_y, max_y))

func show_rich(
	title: String,
	body: String,
	anchor_pos: Vector2,
	highlight: String = "",
	highlight_hex: String = "#4CAF7A",
	pinned: bool = false,
	custom_offset: Vector2 = DEFAULT_OFFSET,
	min_top_y: float = 0.0
) -> void:
	var parts: PackedStringArray = PackedStringArray()
	if not title.is_empty():
		parts.append("[color=#C6A15B][b]%s[/b][/color]" % title)
	if not highlight.is_empty():
		parts.append("[color=%s][b]%s[/b][/color]" % [highlight_hex, highlight])
	if not body.is_empty():
		parts.append("[color=#EFE9DC]%s[/color]" % body)

	content_label.text = "\n".join(parts)
	_pinned_audit = pinned
	_follow_mouse = not pinned
	_active_offset = custom_offset
	_active_min_top_y = min_top_y
	visible = true

	reset_size()
	var min_sz := get_combined_minimum_size()
	size = min_sz
	update_position(anchor_pos)

func update_position(anchor_pos: Vector2) -> void:
	var vp := get_viewport()
	if vp == null:
		return
	var vp_size := vp.get_visible_rect().size
	if vp_size.x <= 1.0 or vp_size.y <= 1.0:
		return
	var tip_sz := Vector2(maxf(size.x, get_combined_minimum_size().x), maxf(size.y, get_combined_minimum_size().y))
	size = tip_sz
	position = clamp_tooltip_pos(anchor_pos, tip_sz, vp_size, DEFAULT_MARGIN, _active_offset, _active_min_top_y)

func hide_tooltip() -> void:
	visible = false
	_follow_mouse = false
	_pinned_audit = false
	_active_min_top_y = 0.0

func is_pinned_audit() -> bool:
	return _pinned_audit
