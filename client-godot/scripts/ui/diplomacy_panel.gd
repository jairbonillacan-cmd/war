extends VBoxContainer

## Tab 3 — Diplomacy & External Market Drawer (E) matching SCREEN_BLUEPRINTS.md §6.3 (`T-19`).
## Sub-tabs: [ Regional Blocs (7) ] and [ External Market ] with 1-click relations, alliance, war, peace & trade.

const ICON_PEACE: Texture2D = preload("res://assets/brand/icons/icon_diplo_peace.png")
const ICON_MARKET: Texture2D = preload("res://assets/brand/icons/icon_external_market.png")
const ICON_INF: Texture2D = preload("res://assets/brand/icons/icon_infantry.png")
const ICON_ART: Texture2D = preload("res://assets/brand/icons/icon_artillery.png")
const ICON_ARM: Texture2D = preload("res://assets/brand/icons/icon_armor.png")
const ICON_MAT: Texture2D = preload("res://assets/brand/icons/icon_civ_factory.png")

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

const COL_ELEV := Color(0.106, 0.133, 0.176, 0.96)
const COL_BORDER := Color(0.270, 0.330, 0.420, 0.90)
const COL_BRASS := Color(0.851, 0.608, 0.220, 1.0)
const COL_TEXT := Color(0.902, 0.929, 0.961, 1.0)
const COL_MUTED := Color(0.651, 0.706, 0.769, 1.0)
const COL_POS := Color(0.239, 0.722, 0.478, 1.0)
const COL_DANGER := Color(0.922, 0.424, 0.388, 1.0)
const BATCH_SIZES: Array[int] = [1, 5, 10]

var _subtab: int = 0
var _batch_size: int = 1
var _expanded_bloc: int = -1
var _btn_blocs: Button = null
var _btn_market: Button = null
var _blocs_scroll: ScrollContainer = null
var _blocs_box: VBoxContainer = null
var _market_root: VBoxContainer = null
var _market_hdr_lbl: Label = null
var _market_disc_lbl: Label = null
var _batch_lbl: Label = null
var _batch_btns: Array[Button] = []
var _market_rows: VBoxContainer = null

func _ready() -> void:
	add_theme_constant_override("separation", 8)
	_build_ui()
	UiStore.diplomacy_updated.connect(func(_d: Dictionary, _v: int) -> void: _refresh())
	UiStore.language_changed.connect(func(_l: String) -> void: _refresh())
	_refresh()

func _card_style(border_col: Color = COL_BORDER) -> StyleBoxFlat:
	var st := StyleBoxFlat.new()
	st.bg_color = COL_ELEV
	st.border_width_left = 1
	st.border_width_top = 1
	st.border_width_right = 1
	st.border_width_bottom = 1
	st.border_color = border_col
	st.corner_radius_top_left = 3
	st.corner_radius_top_right = 3
	st.corner_radius_bottom_left = 3
	st.corner_radius_bottom_right = 3
	st.content_margin_left = 8.0
	st.content_margin_right = 8.0
	st.content_margin_top = 6.0
	st.content_margin_bottom = 6.0
	return st

func _build_ui() -> void:
	var sub_row := HBoxContainer.new()
	sub_row.add_theme_constant_override("separation", 6)
	add_child(sub_row)
	_btn_blocs = Button.new()
	_btn_blocs.toggle_mode = true
	_btn_blocs.icon = ICON_PEACE
	_btn_blocs.expand_icon = true
	_btn_blocs.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_btn_blocs.custom_minimum_size = Vector2(0.0, 30.0)
	_btn_blocs.pressed.connect(func() -> void: set_subtab(0))
	sub_row.add_child(_btn_blocs)

	_btn_market = Button.new()
	_btn_market.toggle_mode = true
	_btn_market.icon = ICON_MARKET
	_btn_market.expand_icon = true
	_btn_market.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_btn_market.custom_minimum_size = Vector2(0.0, 30.0)
	_btn_market.pressed.connect(func() -> void: set_subtab(1))
	sub_row.add_child(_btn_market)

	# Sub-view A: Regional Blocs (7)
	_blocs_scroll = ScrollContainer.new()
	_blocs_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(_blocs_scroll)
	_blocs_box = VBoxContainer.new()
	_blocs_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_blocs_box.add_theme_constant_override("separation", 6)
	_blocs_scroll.add_child(_blocs_box)

	# Sub-view B: Off-Map External Market
	_market_root = VBoxContainer.new()
	_market_root.visible = false
	_market_root.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_market_root.add_theme_constant_override("separation", 8)
	add_child(_market_root)

	var mcard := PanelContainer.new()
	mcard.add_theme_stylebox_override("panel", _card_style(COL_BRASS))
	_market_root.add_child(mcard)
	var mbox := VBoxContainer.new()
	mbox.add_theme_constant_override("separation", 6)
	mcard.add_child(mbox)
	_market_hdr_lbl = Label.new()
	_market_hdr_lbl.add_theme_font_size_override("font_size", 12)
	_market_hdr_lbl.add_theme_color_override("font_color", COL_BRASS)
	mbox.add_child(_market_hdr_lbl)
	_market_disc_lbl = Label.new()
	_market_disc_lbl.add_theme_font_size_override("font_size", 11)
	_market_disc_lbl.add_theme_color_override("font_color", COL_POS)
	_market_disc_lbl.visible = false
	mbox.add_child(_market_disc_lbl)

	var brow := HBoxContainer.new()
	brow.add_theme_constant_override("separation", 6)
	mbox.add_child(brow)
	_batch_lbl = Label.new()
	_batch_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_batch_lbl.add_theme_font_size_override("font_size", 12)
	_batch_lbl.add_theme_color_override("font_color", COL_MUTED)
	brow.add_child(_batch_lbl)
	for sz in BATCH_SIZES:
		var b := Button.new()
		b.toggle_mode = true
		b.text = "×%d" % sz
		b.custom_minimum_size = Vector2(44.0, 26.0)
		var cap_sz: int = sz
		b.pressed.connect(func() -> void:
			_batch_size = cap_sz
			_refresh()
		)
		brow.add_child(b)
		_batch_btns.append(b)

	_market_rows = VBoxContainer.new()
	_market_rows.add_theme_constant_override("separation", 6)
	_market_root.add_child(_market_rows)

func set_subtab(idx: int) -> void:
	_subtab = clampi(idx, 0, 1)
	_blocs_scroll.visible = (_subtab == 0)
	_market_root.visible = (_subtab == 1)
	_btn_blocs.set_pressed_no_signal(_subtab == 0)
	_btn_market.set_pressed_no_signal(_subtab == 1)
	_refresh()

func _refresh() -> void:
	var d: Dictionary = UiStore.diplomacy_cache
	_btn_blocs.text = UiStore.tr_key("ui_diplo_subtab_blocs")
	_btn_market.text = UiStore.tr_key("ui_diplo_subtab_market")
	_btn_blocs.set_pressed_no_signal(_subtab == 0)
	_btn_market.set_pressed_no_signal(_subtab == 1)
	_market_hdr_lbl.text = UiStore.tr_key("ui_market_header")
	_batch_lbl.text = UiStore.tr_key("ui_market_batch_lbl")

	var disc_bp: int = int(d.get("market_discount_bp", 10000))
	if disc_bp < 10000:
		_market_disc_lbl.visible = true
		_market_disc_lbl.text = UiStore.tr_key("ui_market_discount_fmt").format({"pct": str((10000 - disc_bp) / 100)})
	else:
		_market_disc_lbl.visible = false

	for i in range(BATCH_SIZES.size()):
		_batch_btns[i].set_pressed_no_signal(BATCH_SIZES[i] == _batch_size)

	_rebuild_blocs(d.get("blocs", []))
	_rebuild_market(d.get("market_prices", []))

func _rebuild_blocs(blocs: Array) -> void:
	for ch in _blocs_box.get_children():
		ch.queue_free()
	if _expanded_bloc < 0 and blocs.size() > 0 and blocs[0] is Dictionary:
		_expanded_bloc = int(blocs[0].get("nation_id", -1))

	for item in blocs:
		if not (item is Dictionary):
			continue
		var nid: int = int(item.get("nation_id", -1))
		var bkey := str(item.get("bloc_key", ""))
		var rel: int = int(item.get("relations", 0))
		var at_war: bool = bool(item.get("at_war", false))
		var allied: bool = bool(item.get("allied", false))
		var ws_pct: int = int(item.get("warscore_bp", 0)) / 100

		var bcol := COL_DANGER if at_war else (COL_POS if allied else (COL_BRASS if nid == _expanded_bloc else COL_BORDER))
		var card := PanelContainer.new()
		card.add_theme_stylebox_override("panel", _card_style(bcol))
		_blocs_box.add_child(card)
		var v := VBoxContainer.new()
		v.add_theme_constant_override("separation", 5)
		card.add_child(v)

		var top := HBoxContainer.new()
		top.add_theme_constant_override("separation", 8)
		v.add_child(top)
		var emb := TextureRect.new()
		if EMBLEMS.has(bkey):
			emb.texture = EMBLEMS[bkey]
		emb.custom_minimum_size = Vector2(28.0, 28.0)
		emb.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		emb.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		top.add_child(emb)

		var name_btn := Button.new()
		name_btn.flat = true
		name_btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		name_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		name_btn.text = UiStore.tr_key(bkey)
		name_btn.add_theme_font_size_override("font_size", 13)
		var cap_nid: int = nid
		name_btn.pressed.connect(func() -> void:
			_expanded_bloc = -1 if _expanded_bloc == cap_nid else cap_nid
			_refresh()
		)
		top.add_child(name_btn)

		var rel_lbl := Label.new()
		rel_lbl.text = "%+d" % rel
		rel_lbl.add_theme_font_size_override("font_size", 12)
		rel_lbl.add_theme_color_override("font_color", COL_POS if rel > 0 else (COL_DANGER if rel < 0 else COL_MUTED))
		top.add_child(rel_lbl)

		var badge := Label.new()
		badge.add_theme_font_size_override("font_size", 10)
		if at_war:
			badge.text = "%s %d%%" % [UiStore.tr_key("ui_diplo_status_war"), ws_pct]
			badge.add_theme_color_override("font_color", COL_DANGER)
		elif allied:
			badge.text = UiStore.tr_key("ui_diplo_status_allied")
			badge.add_theme_color_override("font_color", COL_POS)
		else:
			badge.text = UiStore.tr_key("ui_diplo_status_neutral")
			badge.add_theme_color_override("font_color", COL_MUTED)
		top.add_child(badge)

		if nid == _expanded_bloc or at_war:
			var acts := HBoxContainer.new()
			acts.add_theme_constant_override("separation", 5)
			v.add_child(acts)
			if at_war:
				var peace_btn := Button.new()
				peace_btn.text = UiStore.tr_key("ui_diplo_peace_treaty")
				peace_btn.icon = ICON_PEACE
				peace_btn.expand_icon = true
				peace_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				peace_btn.custom_minimum_size = Vector2(0.0, 28.0)
				peace_btn.pressed.connect(func() -> void: UiStore.open_peace_modal(cap_nid))
				acts.add_child(peace_btn)
			else:
				var imp_btn := Button.new()
				imp_btn.text = UiStore.tr_key("ui_diplo_improve")
				imp_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				imp_btn.custom_minimum_size = Vector2(0.0, 26.0)
				imp_btn.add_theme_font_size_override("font_size", 11)
				imp_btn.pressed.connect(func() -> void: UiStore.improve_relations(cap_nid))
				acts.add_child(imp_btn)

				var ally_btn := Button.new()
				ally_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				ally_btn.custom_minimum_size = Vector2(0.0, 26.0)
				ally_btn.add_theme_font_size_override("font_size", 11)
				if allied:
					ally_btn.text = UiStore.tr_key("ui_diplo_break_ally")
					ally_btn.pressed.connect(func() -> void: UiStore.break_alliance(cap_nid))
				else:
					ally_btn.text = UiStore.tr_key("ui_diplo_ally")
					ally_btn.disabled = (rel < 25)
					ally_btn.pressed.connect(func() -> void: UiStore.propose_alliance(cap_nid))
				acts.add_child(ally_btn)

				var war_btn := Button.new()
				war_btn.text = UiStore.tr_key("ui_diplo_declare_war")
				war_btn.custom_minimum_size = Vector2(88.0, 26.0)
				war_btn.add_theme_font_size_override("font_size", 11)
				war_btn.add_theme_color_override("font_color", COL_DANGER)
				war_btn.pressed.connect(func() -> void: UiStore.declare_war(0, cap_nid))
				acts.add_child(war_btn)

func _commodity_meta(key: String) -> Dictionary:
	match key:
		"infantry_weapons": return {"icon": ICON_INF, "l10n": "ui_market_inf"}
		"artillery_weapons": return {"icon": ICON_ART, "l10n": "ui_market_art"}
		"armor_weapons": return {"icon": ICON_ARM, "l10n": "ui_market_arm"}
		_: return {"icon": ICON_MAT, "l10n": "ui_market_mat"}

func _rebuild_market(prices: Array) -> void:
	for ch in _market_rows.get_children():
		ch.queue_free()
	for p in prices:
		if not (p is Dictionary):
			continue
		var ckey := str(p.get("commodity", ""))
		var units: int = int(p.get("unit_amount", 0)) * _batch_size
		var buy_cost: int = int(p.get("buy_cost_money", 0)) * _batch_size
		var sell_gain: int = int(p.get("sell_gain_money", 0)) * _batch_size
		var meta := _commodity_meta(ckey)

		var card := PanelContainer.new()
		card.add_theme_stylebox_override("panel", _card_style())
		_market_rows.add_child(card)
		var v := VBoxContainer.new()
		v.add_theme_constant_override("separation", 5)
		card.add_child(v)

		var top := HBoxContainer.new()
		top.add_theme_constant_override("separation", 8)
		v.add_child(top)
		var ic := TextureRect.new()
		ic.texture = meta["icon"]
		ic.custom_minimum_size = Vector2(22.0, 22.0)
		ic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		ic.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		top.add_child(ic)
		var lbl := Label.new()
		lbl.text = "%s (+%d)" % [UiStore.tr_key(str(meta["l10n"])), units]
		lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		lbl.add_theme_font_size_override("font_size", 13)
		lbl.add_theme_color_override("font_color", COL_TEXT)
		top.add_child(lbl)

		var brow := HBoxContainer.new()
		brow.add_theme_constant_override("separation", 6)
		v.add_child(brow)
		var buy_btn := Button.new()
		buy_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		buy_btn.custom_minimum_size = Vector2(0.0, 28.0)
		buy_btn.text = "%s (-%d)" % [UiStore.tr_key("ui_market_buy"), buy_cost]
		var cap_ckey := ckey
		buy_btn.pressed.connect(func() -> void: UiStore.market_trade(cap_ckey, true, _batch_size))
		brow.add_child(buy_btn)

		var sell_btn := Button.new()
		sell_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		sell_btn.custom_minimum_size = Vector2(0.0, 28.0)
		sell_btn.text = "%s (+%d)" % [UiStore.tr_key("ui_market_sell"), sell_gain]
		sell_btn.pressed.connect(func() -> void: UiStore.market_trade(cap_ckey, false, _batch_size))
		brow.add_child(sell_btn)
