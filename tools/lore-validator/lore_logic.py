"""Canonical era/registry sync, ScheduleEvent DAG cycles, flag audit, and balance telemetry."""
from __future__ import annotations

import re
from collections import Counter, defaultdict
from datetime import date

from lore_corpus import ROOT, i, s, shard_of, strings_in, walk
from lore_spec import REGIONAL_SHARDS, shard_files
from ron_parser import List, Struct, Tuple, parse_ron, unwrap_option

DATE_RE = re.compile(r"^(\d{4})(?:-(\d{2})(?:-(\d{2}))?)?$")
ISO_RE = re.compile(r"^[A-Z]{3}$")
COUNTRY_KEY_RE = re.compile(r"^country_[a-z0-9_]+$")
STATE_KEY_RE = re.compile(r"^state_[a-z0-9_]+$")
BLOC_KEY_RE = re.compile(r"^bloc_[a-z0-9_]+$")
EXPECTED_COUNTS = {
    "external_countries": 196, "mexico": 1, "blocs": 8, "states": 32,
    "orgs": 27, "chokepoints": 19, "total_required_nodes": 283,
}


def _parse_date(text: str):
    m = DATE_RE.match(text)
    if not m:
        return None
    try:
        return date(int(m[1]), int(m[2] or 1), int(m[3] or 1))
    except ValueError:
        return None


def _pos_or_id(node, fields=("id",)):
    if isinstance(node, Tuple):
        return [x for item in node.items for x in strings_in(item)][:1]
    return [x for fn in fields for x in strings_in(node.fields.get(fn))]


def check_canonical_sync(ctx) -> None:
    """Verify zero drift against data/eras/eras.ron, data/scenarios/mexico_blocks.ron, and registry keys."""
    eras_path = ROOT / "data" / "eras" / "eras.ron"
    if not eras_path.exists():
        ctx.report.err("CANONICAL", "data/eras/eras.ron", None, "canonical eras.ron is missing")
        return
    eras_tree, errs = parse_ron(eras_path.read_text(encoding="utf-8"))
    if errs or not isinstance(eras_tree, Struct) or not isinstance(eras_tree.fields.get("eras"), List):
        ctx.report.err("CANONICAL", "data/eras/eras.ron", None, f"failed to parse canonical eras.ron: {errs}")
        return

    canon_eras: dict[str, tuple[int, int, int | None]] = {}
    for item in eras_tree.fields["eras"].items:
        if isinstance(item, Struct):
            k = s(item.fields.get("key"))
            if k:
                canon_eras[k] = (i(item.fields.get("id")), i(item.fields.get("start_year")), i(item.fields.get("end_year")))

    reg_eras = {e["key"]: (e["id"], e["start_year"], e["end_year"]) for e in ctx.registry["eras"]}
    if reg_eras != canon_eras:
        ctx.report.err("CANONICAL", "tools/lore-validator/world_countries_registry.json", None, "registry eras drifted from data/eras/eras.ron")

    ext_tree = ctx.corpus.trees.get("eras/eras_extended.ron")
    if isinstance(ext_tree, Struct) and isinstance(ext_tree.fields.get("eras"), List):
        seen_ext = {}
        for item in ext_tree.fields["eras"].items:
            if not isinstance(item, Struct):
                continue
            k = s(item.fields.get("era_key"))
            vals = (i(item.fields.get("era_id")), i(item.fields.get("start_year")), i(item.fields.get("end_year")))
            seen_ext[k] = vals
            if k not in canon_eras:
                ctx.report.err("ERA", "eras/eras_extended.ron", item, f"era_key '{k}' not in data/eras/eras.ron")
            elif canon_eras[k] != vals:
                ctx.report.err("ERA", "eras/eras_extended.ron", item, f"era '{k}' {vals} does not match data/eras/eras.ron {canon_eras[k]}")
        for missing in sorted(set(canon_eras) - set(seen_ext)):
            ctx.report.err("ERA", "eras/eras_extended.ron", ext_tree, f"missing canonical era '{missing}' from data/eras/eras.ron")

    # Cross-check mexico_blocks.ron (8 blocs + 32 states)
    mb_path = ROOT / "data" / "scenarios" / "mexico_blocks.ron"
    if mb_path.exists():
        mb_tree, mb_errs = parse_ron(mb_path.read_text(encoding="utf-8"))
        if not mb_errs and isinstance(mb_tree, Struct) and isinstance(mb_tree.fields.get("factions"), List):
            mb_blocs = {s(f.fields.get("key")) for f in mb_tree.fields["factions"].items if isinstance(f, Struct)} - {None}
            mb_states = {st.value for f in mb_tree.fields["factions"].items if isinstance(f, Struct) for st in strings_in(f.fields.get("state_keys"))}
            reg_blocs = {b["key"] for b in ctx.registry["blocs"]}
            reg_states = {st["key"] for st in ctx.registry["states"]}
            if mb_blocs != reg_blocs:
                ctx.report.err("CANONICAL", "data/scenarios/mexico_blocks.ron", None, f"bloc keys drift: diff={sorted(mb_blocs ^ reg_blocs)}")
            if mb_states != reg_states:
                ctx.report.err("CANONICAL", "data/scenarios/mexico_blocks.ron", None, f"state keys drift: diff={sorted(mb_states ^ reg_states)}")

    # Verify canonical registry counts & key formats (196 external + MEX + 8 blocs + 32 states + 27 orgs + 19 chokepoints = 283)
    reg = ctx.registry
    actual = {
        "external_countries": len(reg["external_countries"]), "mexico": 1 if reg.get("mexico") else 0,
        "blocs": len(reg["blocs"]), "states": len(reg["states"]),
        "orgs": len(reg["orgs"]), "chokepoints": len(reg["chokepoints"]),
        "total_required_nodes": len(ctx.required),
    }
    for k, want in EXPECTED_COUNTS.items():
        if actual[k] != want:
            ctx.report.err("CANONICAL", "tools/lore-validator/world_countries_registry.json", None, f"expected {want} {k}, got {actual[k]}")
    for c in reg["external_countries"] + [reg["mexico"]]:
        if not ISO_RE.match(c["iso_a3"]) or not COUNTRY_KEY_RE.match(c["world_key"]):
            ctx.report.err("CANONICAL", "tools/lore-validator/world_countries_registry.json", None, f"invalid country canonical key: {c}")
    for b in reg["blocs"]:
        if not BLOC_KEY_RE.match(b["key"]) or b["node_id"] != f"bloc:{b['key']}":
            ctx.report.err("CANONICAL", "tools/lore-validator/world_countries_registry.json", None, f"invalid bloc key: {b}")
    for st in reg["states"]:
        if not STATE_KEY_RE.match(st["key"]) or st["node_id"] != f"state:{st['key']}":
            ctx.report.err("CANONICAL", "tools/lore-validator/world_countries_registry.json", None, f"invalid state key: {st}")

    # Verify SimDate / DateAtLeast / reference_year / reference_date bounds against data/eras/eras.ron (epoch 1900-01-01)
    min_year = min(v[1] for v in canon_eras.values())
    for e in ctx.corpus.entities:
        if not ctx.in_scope(e.file):
            continue
        f = e.node.fields
        eid = s(f.get("id")) or e.type
        ry = i(f.get("reference_year"))
        if ry is not None and ry < min_year:
            ctx.report.err("DATE_BOUNDS", e.file, f.get("reference_year", e.node), f"{eid}: reference_year {ry} < SimDate epoch {min_year}")
        rd_node = unwrap_option(f.get("reference_date"))
        if rd_node is not None and s(rd_node):
            d = _parse_date(s(rd_node))
            if d and d.year < min_year:
                ctx.report.err("DATE_BOUNDS", e.file, rd_node, f"{eid}: reference_date '{d}' precedes SimDate epoch {min_year}-01-01")
        ek = s(f.get("era_key"))
        eks = [x.value for x in strings_in(f.get("era_keys"))]
        allowed = [k for k in ([ek] if ek else eks) if k in canon_eras]
        if allowed and e.type in ("EventDef", "DecisionDef", "SituationDef"):
            lo = min(canon_eras[k][1] for k in allowed)
            hi = max((canon_eras[k][2] or 99999) for k in allowed)
            for node, _ in walk(e.node):
                if isinstance(node, (Struct, Tuple)) and node.name == "DateAtLeast":
                    for st in _pos_or_id(node, ("date",)):
                        d = _parse_date(st.value)
                        if d is None:
                            continue
                        if d.year < min_year:
                            ctx.report.err("DATE_BOUNDS", e.file, st, f"{eid}: DateAtLeast '{st.value}' precedes SimDate epoch {min_year}-01-01")
                        elif not (lo <= d.year <= hi):
                            ctx.report.err(
                                "DATE_BOUNDS", e.file, st,
                                f"{eid}: DateAtLeast '{st.value}' outside era(s) {allowed} ({lo}-{hi if hi < 99999 else '...'})",
                            )


def check_schedule_dag(ctx) -> None:
    """Detect any cycle or self-loop across ScheduleEvent chains (FAIL on cycle)."""
    adj: dict[str, list[tuple[str, str, object]]] = defaultdict(list)
    for e in ctx.corpus.of_type("EventDef"):
        eid = s(e.node.fields.get("id"))
        if not eid:
            continue
        for node, _ in walk(e.node):
            if isinstance(node, (Struct, Tuple)) and node.name == "ScheduleEvent":
                for st in _pos_or_id(node, ("id", "event_id")):
                    if st.value == eid:
                        ctx.report.err("CHAIN_CYCLE", e.file, node, f"ScheduleEvent self-loop: {eid} -> {eid}")
                    else:
                        adj[eid].append((st.value, e.file, node))

    color: dict[str, int] = {}
    stack: list[str] = []
    reported: set[tuple[str, ...]] = set()

    def dfs(u: str) -> None:
        color[u] = 1
        stack.append(u)
        for v, rel, node in adj.get(u, []):
            st = color.get(v, 0)
            if st == 1:
                cyc = stack[stack.index(v):] + [v]
                sig = tuple(sorted(cyc[:-1]))
                if sig not in reported:
                    reported.add(sig)
                    ctx.report.err("CHAIN_CYCLE", rel, node, f"ScheduleEvent DAG cycle detected: {' -> '.join(cyc)}")
            elif st == 0:
                dfs(v)
        stack.pop()
        color[u] = 2

    for u in sorted(adj):
        if color.get(u, 0) == 0:
            dfs(u)


def _walk_trigger_flags(node, negated: bool = False):
    node = unwrap_option(node)
    if node is None or not isinstance(node, (Tuple, Struct)):
        return
    nm = node.name
    if nm == "Not" and isinstance(node, Tuple):
        for item in node.items:
            yield from _walk_trigger_flags(item, not negated)
        return
    if nm in ("AllOf", "AnyOf") and isinstance(node, Tuple):
        for item in node.items:
            for sub in (item.items if isinstance(item, List) else [item]):
                yield from _walk_trigger_flags(sub, negated)
        return
    if nm in ("HasFlag", "HasGlobalFlag"):
        for st in _pos_or_id(node, ("flag", "id")):
            yield (nm, st.value, negated, st)


def check_flags(ctx) -> None:
    """Enforce flag referential integrity for HasFlag/SetFlag and HasGlobalFlag/SetGlobalFlag."""
    global_producers = {"local": set(), "global": set()}
    for rel in ctx.corpus.data_files:
        for node, _ in walk(ctx.corpus.trees[rel]):
            if isinstance(node, (Struct, Tuple)) and node.name in ("SetFlag", "SetGlobalFlag"):
                scope = "global" if node.name == "SetGlobalFlag" else "local"
                for st in _pos_or_id(node, ("flag", "id")):
                    global_producers[scope].add(st.value)

    if ctx.mode != "full":
        return

    for etype in ("EventDef", "DecisionDef", "SituationDef"):
        for e in ctx.corpus.of_type(etype):
            eid = s(e.node.fields.get("id")) or etype
            own_sets = {"local": set(), "global": set()}
            for node, _ in walk(e.node):
                if isinstance(node, (Struct, Tuple)) and node.name in ("SetFlag", "SetGlobalFlag"):
                    scope = "global" if node.name == "SetGlobalFlag" else "local"
                    for st in _pos_or_id(node, ("flag", "id")):
                        own_sets[scope].add(st.value)

            trig = e.node.fields.get("trigger")
            if trig is not None:
                for op, flag, neg, st in _walk_trigger_flags(trig):
                    scope = "global" if op == "HasGlobalFlag" else "local"
                    set_op = "SetGlobalFlag" if scope == "global" else "SetFlag"
                    if neg:
                        if flag not in own_sets[scope]:
                            if flag not in global_producers[scope]:
                                ctx.report.err(
                                    "FLAG_GUARD", e.file, st,
                                    f"{eid}: Not({op}('{flag}')) single-fire guard has no matching {set_op} anywhere",
                                )
                            elif etype in ("EventDef", "SituationDef"):
                                ctx.report.warn(
                                    "FLAG_GUARD", e.file, st,
                                    f"{eid}: Not({op}('{flag}')) is not set by this {etype}'s own options/effects/resolutions",
                                )
                            else:
                                ctx.report.info(
                                    "FLAG_GUARD_EXTERNAL", e.file, st,
                                    f"{eid}: Not({op}('{flag}')) relies on external {set_op} (mutual-exclusion precondition)",
                                )
                    else:
                        if flag not in global_producers[scope]:
                            ctx.report.err(
                                "FLAG_DEAD", e.file, st,
                                f"{eid}: positive trigger {op}('{flag}') has no {set_op} producer anywhere in corpus",
                            )

            if etype == "SituationDef":
                res_list = e.node.fields.get("resolutions")
                if isinstance(res_list, List):
                    for res in res_list.items:
                        if not isinstance(res, Struct) or "trigger" not in res.fields:
                            continue
                        rid = s(res.fields.get("id")) or "resolution"
                        for op, flag, neg, st in _walk_trigger_flags(res.fields["trigger"]):
                            scope = "global" if op == "HasGlobalFlag" else "local"
                            set_op = "SetGlobalFlag" if scope == "global" else "SetFlag"
                            if not neg and flag not in global_producers[scope]:
                                ctx.report.err(
                                    "FLAG_DEAD", e.file, st,
                                    f"{eid}.{rid}: positive trigger {op}('{flag}') has no {set_op} producer anywhere in corpus",
                                )


def check_gameplay_balance(ctx) -> None:
    """Gate 5 Paradox gameplay balance telemetry: per-region x era event counts and option quality."""
    ev_matrix: dict[str, dict[str, int]] = {}
    region_shards = ["mexico", *REGIONAL_SHARDS]
    for sh in region_shards:
        if sh not in ctx.shards:
            continue
        files = set(shard_files(sh))
        ev_file = next(f for f in shard_files(sh) if f.startswith("events/"))
        counts = Counter(s(e.node.fields.get("era_key")) for e in ctx.corpus.of_type("EventDef", files))
        row = {era: counts.get(era, 0) for era in ctx.era_order}
        ev_matrix[sh] = row
        for era, cnt in row.items():
            if cnt < 2:
                ctx.report.warn(
                    "BALANCE_ERA_COVERAGE", ev_file, None,
                    f"{sh}: era '{era}' has {cnt} event(s) (minimum 2 required per region per era)",
                )

    for e in ctx.corpus.of_type("EventDef"):
        if not ctx.in_scope(e.file):
            continue
        eid = s(e.node.fields.get("id")) or "EventDef"
        opts = e.node.fields.get("options")
        if not isinstance(opts, List):
            continue
        if len(opts.items) < 2:
            ctx.report.err("BALANCE_OPTIONS", e.file, opts, f"{eid}: has {len(opts.items)} option(s) (minimum 2 required)")
        for opt in opts.items:
            if not isinstance(opt, Struct):
                continue
            oid = s(opt.fields.get("id")) or "option"
            eff = opt.fields.get("effects")
            rip = opt.fields.get("graph_ripples")
            n_eff = len(eff.items) if isinstance(eff, List) else 0
            n_rip = len(rip.items) if isinstance(rip, List) else 0
            if n_eff == 0 and n_rip == 0:
                ctx.report.err("BALANCE_EMPTY_OPTION", e.file, opt, f"{eid}.{oid}: option has 0 mechanical effects and 0 graph_ripples")
            w = i(opt.fields.get("ai_weight_bp"))
            if w in (0, 10000):
                ctx.report.warn("BALANCE_WEIGHT", e.file, opt, f"{eid}.{oid}: degenerate ai_weight_bp={w} (must be between 1 and 9999)")

    ctx.balance_stats = {"events_by_shard_era": ev_matrix}
