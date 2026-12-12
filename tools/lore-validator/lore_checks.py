"""Schema, ID, graph, referential integrity, historical rigor, bounds, and opcode checks."""
from __future__ import annotations

import re
from collections import Counter, defaultdict
from dataclasses import dataclass
from datetime import date

from lore_corpus import LORE, ROOT, Corpus, Report, i, ints_in, s, shard_of, strings_in, walk
from lore_l10n import spanish_score
from lore_spec import (
    ACTOR_FIELDS, BP_LIMIT, BP_OPS, DOCS, EDGE_KIND_ARGS, EFFECT_FIELDS, EFFECT_OPS, ENUM_FIELDS,
    ENUMS, ERA_FIELDS, L10N_KEY_FIELDS, NODE_PREFIX_KIND, NONNEG_BP, NONNEG_INT, REQUIRED_FIELDS,
    RIPPLE_FIELDS, RIPPLE_OPS, SCALE_BP_LIMIT, SCALE_BP_SUFFIXES, TOP_LIST_TO_TYPE, TRIGGER_FIELDS,
    TRIGGER_OPS, shard_files,
)
from ron_parser import Bool, Ident, Int, List, Str, Struct, Tuple, unwrap_option

AI_CONTEXT = "graph/ai_strategic_context.ron"
NODE_REF_RE = re.compile(r"^(country|bloc|state|org|chokepoint|corridor):[A-Za-z0-9_]+$")
ID_RE = re.compile(r"^[a-z0-9_]+$")
DATE_RE = re.compile(r"^(\d{4})(?:-(\d{2})(?:-(\d{2}))?)?$")
SCHEMA_TYPES = set(REQUIRED_FIELDS)
ID_PREFIX = {"SituationDef": "sit_", "EventDef": "evt_", "DecisionDef": "dec_", "NewsDispatchDef": "news_",
             "GraphEdge": "edge_", "SituationResolution": "res_"}
BIG_POWERS = {"USA", "RUS", "CHN", "JPN", "IND", "BRA", "GBR", "FRA", "DEU"}
FUTURE_ERAS = {"near_future", "endless_horizon"}
REF_KINDS = {"Event": "EventDef", "Situation": "SituationDef", "Decision": "DecisionDef", "News": "NewsDispatchDef",
             "Dispatch": "NewsDispatchDef"}
REF_FIELD_KINDS = {
    "trigger_event_id": {"EventDef"}, "event_id": {"EventDef"}, "followup_event_id": {"EventDef"},
    "news_dispatch_id": {"NewsDispatchDef"}, "situation_id": {"SituationDef"}, "decision_id": {"DecisionDef"},
    "trigger_source": {"EventDef", "SituationDef", "DecisionDef"},
}


@dataclass
class Context:
    corpus: Corpus
    report: Report
    registry: dict
    mode: str
    shards: list
    scope: set | None

    def __post_init__(self):
        reg = self.registry
        self.era_ranges = {e["key"]: (e["start_year"], e["end_year"] or 99999) for e in reg["eras"]}
        self.era_order = [e["key"] for e in sorted(reg["eras"], key=lambda e: e["id"])]
        self.offmap = set(reg["offmap_power_groups"])
        self.iso_to_key = {c["iso_a3"]: c["world_key"] for c in reg["external_countries"]}
        self.iso_to_key["MEX"] = reg["mexico"]["world_key"]
        self.state_keys = {st["key"] for st in reg["states"]}
        self.assigned = {sh: {f"country:{iso}" for iso in isos} for sh, isos in reg["shard_country_assignment"].items()}
        self.assigned["mexico"] = {"country:MEX"} | {b["node_id"] for b in reg["blocs"]} | {st["node_id"] for st in reg["states"]}
        self.assigned["global_core"] = set(reg["orgs"]) | set(reg["chokepoints"])
        self.required = set().union(*self.assigned.values())
        self.owner = {nid: sh for sh, ids in self.assigned.items() for nid in ids}
        self.node_ids = {s(e.node.fields.get("id")) for e in self.corpus.of_type("GraphNode")} - {None}
        self.resolvable = set(self.node_ids) if self.mode == "full" else self.node_ids | self.required
        self.ids_by_type = defaultdict(set)
        for t in ("EventDef", "SituationDef", "DecisionDef", "NewsDispatchDef"):
            for e in self.corpus.of_type(t):
                v = s(e.node.fields.get("id"))
                if v:
                    self.ids_by_type[t].add(v)

    def in_scope(self, rel: str) -> bool:
        return self.scope is None or rel in self.scope

    def scoped_files(self) -> list[str]:
        return [f for f in self.corpus.data_files if self.in_scope(f)]


def check_expected_files(ctx: Context) -> None:
    for sh in ctx.shards:
        for f in shard_files(sh):
            if not (LORE / f).exists():
                ctx.report.err("MISSING_FILE", f, None, f"expected {sh} file is missing")
        for doc in DOCS[sh]:
            p = ROOT / "docs" / "history" / doc
            if not p.exists():
                ctx.report.err("DOCS", f"docs/history/{doc}", None, f"expected {sh} document is missing")
            elif p.stat().st_size < 1500:
                ctx.report.err("DOCS", f"docs/history/{doc}", None, f"document too small ({p.stat().st_size} bytes)")


def check_top_level(ctx: Context) -> None:
    list_by_dir = {"situations": "situations", "events": "events", "decisions": "decisions", "news": "dispatches"}
    for rel in ctx.corpus.data_files:
        tree = ctx.corpus.trees[rel]
        if not isinstance(tree, Struct):
            ctx.report.err("SCHEMA", rel, tree, "top-level value must be a struct with named fields")
            continue
        if rel in ("schema_manifest.ron", AI_CONTEXT, "eras/eras_extended.ron"):
            continue
        if i(tree.fields.get("schema_version")) != 1:
            ctx.report.err("SCHEMA", rel, tree, "schema_version: 1 required")
        tag = s(tree.fields.get("region_id")) or s(tree.fields.get("shard_id"))
        if not tag:
            ctx.report.err("SCHEMA", rel, tree, "region_id or shard_id required")
        sh = shard_of(rel)
        if tag and sh and sh != "global_core" and tag not in (sh, f"{sh}_blocs"):
            ctx.report.warn("SCHEMA", rel, tree, f"region_id/shard_id '{tag}' does not match shard '{sh}'")
        top = rel.split("/")[0]
        expected = list_by_dir.get(top)
        if top == "graph":
            expected = "nodes" if "/nodes_" in rel else "edges" if "/edges_" in rel else None
        if expected and not isinstance(tree.fields.get(expected), List):
            ctx.report.err("SCHEMA", rel, tree, f"top-level list field '{expected}' required")
        for fname, t in TOP_LIST_TO_TYPE.items():
            lst = tree.fields.get(fname)
            if isinstance(lst, List):
                for item in lst.items:
                    if not isinstance(item, Struct) or (item.name and item.name != t):
                        ctx.report.err("SCHEMA", rel, item, f"items of '{fname}' must be {t}(...) structs")


def check_schema(ctx: Context) -> None:
    for e in ctx.corpus.entities:
        req = REQUIRED_FIELDS.get(e.type)
        if not req:
            continue
        f = e.node.fields
        missing = [x for x in req if x not in f]
        if missing:
            ctx.report.err("SCHEMA", e.file, e.node, f"{e.type} missing fields: {', '.join(missing)}")
        extra = [x for x in f if x not in req]
        if extra:
            ctx.report.warn("SCHEMA", e.file, e.node, f"{e.type} has non-schema fields: {', '.join(extra)}")
        for fname, val in f.items():
            enum = ENUM_FIELDS.get((e.type, fname))
            if enum:
                if not isinstance(val, Ident):
                    ctx.report.err("ENUM", e.file, val, f"{e.type}.{fname} must be a bare {enum} variant")
                elif val.name not in ENUMS[enum]:
                    ctx.report.warn("ENUM", e.file, val, f"unknown {enum} variant '{val.name}'")
            if fname == "historical_status":
                if not isinstance(val, Ident) or val.name not in ENUMS["HistoricalStatus"]:
                    ctx.report.err("ENUM", e.file, val, "historical_status must be VerifiedHistorical or Projected")
            if (fname in L10N_KEY_FIELDS or fname == "id") and not isinstance(val, Str):
                ctx.report.err("SCHEMA", e.file, val, f"{e.type}.{fname} must be a string")
            if fname == "is_chain_followup" and not isinstance(val, Bool):
                ctx.report.err("SCHEMA", e.file, val, "is_chain_followup must be true/false")
            if fname == "reference_year" and not isinstance(val, Int):
                ctx.report.err("SCHEMA", e.file, val, "reference_year must be an integer")
        idv = s(f.get("id"))
        if idv is not None and e.type != "GraphNode":
            if not ID_RE.match(idv):
                ctx.report.err("SCHEMA", e.file, f["id"], f"id '{idv}' must be lowercase snake_case")
            pre = ID_PREFIX.get(e.type)
            if pre and not idv.startswith(pre):
                ctx.report.warn("SCHEMA", e.file, f["id"], f"{e.type} id '{idv}' should start with '{pre}'")


def check_ids(ctx: Context) -> None:
    seen: dict[tuple, tuple] = {}
    for t in ("SituationDef", "EventDef", "DecisionDef", "NewsDispatchDef", "GraphEdge"):
        for e in ctx.corpus.of_type(t):
            idn = e.node.fields.get("id")
            v = s(idn)
            if not v:
                continue
            ns = "edge" if t == "GraphEdge" else "content"
            if (ns, v) in seen:
                pf, pn = seen[(ns, v)]
                ctx.report.err("DUPLICATE_ID", e.file, idn, f"duplicate id '{v}' (first at data/lore/{pf}:{pn.line})")
            else:
                seen[(ns, v)] = (e.file, idn)
    for e in ctx.corpus.of_type("SituationDef"):
        f = e.node.fields
        mx = i(f.get("max_progress_bp"))
        prev = -1
        ms = f.get("milestones")
        for m in ms.items if isinstance(ms, List) else []:
            th = i(m.fields.get("threshold_bp")) if isinstance(m, Struct) else None
            if th is None:
                continue
            if th <= prev:
                ctx.report.err("SITUATION", e.file, m, f"milestone threshold_bp {th} not strictly ascending")
            if mx is not None and th > mx:
                ctx.report.err("SITUATION", e.file, m, f"milestone threshold_bp {th} exceeds max_progress_bp {mx}")
            prev = th
        _unique_child_ids(ctx, e, "resolutions")
    for e in ctx.corpus.of_type("EventDef"):
        _unique_child_ids(ctx, e, "options")
        opts = e.node.fields.get("options")
        if isinstance(opts, List) and not opts.items:
            ctx.report.err("SCHEMA", e.file, opts, "EventDef needs at least one option")


def _unique_child_ids(ctx: Context, e, field: str) -> None:
    lst = e.node.fields.get(field)
    seen = set()
    for item in lst.items if isinstance(lst, List) else []:
        v = s(item.fields.get("id")) if isinstance(item, Struct) else None
        if v in seen:
            ctx.report.err("DUPLICATE_ID", e.file, item, f"duplicate {field} id '{v}' inside {s(e.node.fields.get('id'))}")
        seen.add(v)


def check_nodes_and_coverage(ctx: Context) -> None:
    by_id = defaultdict(list)
    for e in ctx.corpus.of_type("GraphNode"):
        f = e.node.fields
        nid = s(f.get("id"))
        if not nid:
            continue
        by_id[nid].append(e)
        prefix, _, rest = nid.partition(":")
        kinds = NODE_PREFIX_KIND.get(prefix)
        kind = f.get("kind").name if isinstance(f.get("kind"), Ident) else None
        if not kinds or not rest:
            ctx.report.err("NODE", e.file, f["id"], f"node id '{nid}' must use prefix country:|bloc:|state:|org:|chokepoint:|corridor:")
            continue
        if kind and kind not in kinds:
            ctx.report.err("NODE", e.file, f.get("kind"), f"node '{nid}' kind {kind} does not match prefix '{prefix}:' ({'/'.join(kinds)})")
        iso, wkey = s(f.get("iso_a3")), s(f.get("world_key"))
        if prefix == "country":
            if rest not in ctx.iso_to_key:
                ctx.report.err("NODE", e.file, f["id"], f"'{nid}' is not a canonical world_meta.ron ISO-A3 country")
            else:
                if iso != rest:
                    ctx.report.err("NODE", e.file, f.get("iso_a3", e.node), f'iso_a3 must be Some("{rest}") for {nid}')
                if wkey != ctx.iso_to_key[rest]:
                    ctx.report.err("NODE", e.file, f.get("world_key", e.node), f'world_key must be Some("{ctx.iso_to_key[rest]}") for {nid}, got {wkey!r}')
            tier = f.get("promotion_tier").name if isinstance(f.get("promotion_tier"), Ident) else None
            if rest in BIG_POWERS and tier != "V02OffMapPower":
                ctx.report.err("NODE", e.file, f.get("promotion_tier", e.node), f"{nid} must be promotion_tier: V02OffMapPower")
            if rest == "MEX" and tier != "MvpOnMap":
                ctx.report.err("NODE", e.file, f.get("promotion_tier", e.node), "country:MEX must be promotion_tier: MvpOnMap")
        else:
            if iso is not None or wkey is not None:
                ctx.report.err("NODE", e.file, e.node, f"non-country node '{nid}' must have iso_a3: None and world_key: None")
            if prefix in ("bloc", "state") and nid not in ctx.required:
                ctx.report.err("NODE", e.file, f["id"], f"'{nid}' is not a canonical mexico_blocks.ron {prefix}")
            if prefix in ("org", "chokepoint") and nid not in ctx.required:
                ctx.report.warn("NODE", e.file, f["id"], f"'{nid}' is not one of the canonical {prefix} IDs")
        grp = s(f.get("offmap_power_group"))
        if grp is not None and grp not in ctx.offmap:
            ctx.report.err("NODE", e.file, f.get("offmap_power_group"), f"unknown offmap_power_group '{grp}'")
        profiles = f.get("era_profiles")
        if isinstance(profiles, List):
            eras = [s(p.fields.get("era_key")) for p in profiles.items if isinstance(p, Struct)]
            dup = [k for k, c in Counter(eras).items() if c > 1]
            if dup:
                ctx.report.err("NODE", e.file, profiles, f"duplicate era_profiles era_key(s): {', '.join(map(str, dup))}")
            if not profiles.items:
                ctx.report.err("NODE", e.file, profiles, "era_profiles must not be empty")
        sh, owner = shard_of(e.file), ctx.owner.get(nid)
        if sh and owner and sh != owner:
            ctx.report.err("OWNERSHIP", e.file, f["id"], f"node '{nid}' belongs to shard '{owner}', not '{sh}'")
    for nid, ents in by_id.items():
        for dup in ents[1:]:
            ctx.report.err("DUPLICATE_ID", dup.file, dup.node, f"duplicate GraphNode '{nid}' (first at data/lore/{ents[0].file}:{ents[0].node.line})")
    if ctx.mode == "full":
        grouped = defaultdict(list)
        for nid in sorted(ctx.required - set(by_id)):
            grouped[ctx.owner[nid]].append(nid)
        for sh, ids in grouped.items():
            ctx.report.err("COVERAGE", "<coverage>", None, f"{len(ids)} required node(s) missing (owner {sh}): {', '.join(ids)}")
    elif ctx.mode == "shard":
        for sh in ctx.shards:
            nodes_file = next(x for x in shard_files(sh) if "/nodes_" in x)
            present = {s(e.node.fields.get("id")) for e in ctx.corpus.of_type("GraphNode", {nodes_file})}
            missing = sorted(ctx.assigned[sh] - present)
            if missing and (LORE / nodes_file).exists():
                ctx.report.err("COVERAGE", nodes_file, None, f"{len(missing)} assigned node(s) missing: {', '.join(missing)}")


def check_edges(ctx: Context) -> None:
    seen: dict[tuple, tuple] = {}
    for e in ctx.corpus.of_type("GraphEdge"):
        f = e.node.fields
        src, tgt = s(f.get("source")), s(f.get("target"))
        kind = f.get("kind").name if isinstance(f.get("kind"), Ident) else None
        if src and src == tgt:
            ctx.report.err("EDGE", e.file, e.node, f"self-loop edge {src} -> {tgt}")
        es, ee = s(f.get("era_start")), s(f.get("era_end"))
        if es in ctx.era_order and ee in ctx.era_order and ctx.era_order.index(ee) < ctx.era_order.index(es):
            ctx.report.err("ERA", e.file, f.get("era_end"), f"era_end '{ee}' precedes era_start '{es}'")
        direction = f.get("direction").name if isinstance(f.get("direction"), Ident) else None
        key, rkey = (src, tgt, kind, es), (tgt, src, kind, es)
        hit = seen.get(key)
        rhit = seen.get(rkey)
        if not hit and rhit and (direction == "Bidirectional" or rhit[2] == "Bidirectional"):
            hit = rhit
        if hit:
            ctx.report.warn("EDGE", e.file, e.node, f"duplicate edge {src}->{tgt} {kind} from {es} (also data/lore/{hit[0]}:{hit[1]})")
        else:
            seen[key] = (e.file, e.node.line, direction)


def _resolve(ctx: Context, rel: str, st: Str, kinds: set, what: str) -> None:
    if not any(st.value in ctx.ids_by_type[k] for k in kinds):
        ctx.report.err("REF", rel, st, f"{what} '{st.value}' does not resolve to any {'/'.join(sorted(kinds))}")


def _check_era(ctx: Context, rel: str, st: Str) -> None:
    if st.value not in ctx.era_ranges:
        ctx.report.err("ERA", rel, st, f"unknown era key '{st.value}' (valid: {', '.join(ctx.era_order)})")


def _node_ref(ctx: Context, rel: str, st: Str, allow_offmap: bool) -> None:
    if st.value in ctx.resolvable or (allow_offmap and st.value in ctx.offmap):
        return
    ctx.report.err("REF", rel, st, f"actor/node '{st.value}' does not resolve to an existing GraphNode"
                   + (" or offmap power" if allow_offmap else ""))


def check_refs(ctx: Context) -> None:
    for rel in ctx.scoped_files():
        is_ai, is_manifest = rel == AI_CONTEXT, rel == "schema_manifest.ron"
        for node, _pf in walk(ctx.corpus.trees[rel]):
            if isinstance(node, Str) and not is_manifest:
                if NODE_REF_RE.match(node.value):
                    _node_ref(ctx, rel, node, is_ai)
                elif is_ai and node.value.startswith("offmap_") and node.value not in ctx.offmap:
                    ctx.report.err("REF", rel, node, f"unknown offmap power '{node.value}' (valid: {', '.join(sorted(ctx.offmap))})")
            if isinstance(node, Struct):
                for fname, val in node.fields.items():
                    if fname in ACTOR_FIELDS:
                        for st in strings_in(val):
                            _node_ref(ctx, rel, st, is_ai)
                    if fname in REF_FIELD_KINDS:
                        for st in strings_in(val):
                            _resolve(ctx, rel, st, REF_FIELD_KINDS[fname], fname)
                    if fname in ERA_FIELDS:
                        for st in strings_in(val):
                            _check_era(ctx, rel, st)
                    if fname == "era_id":
                        for n in ints_in(val):
                            if not 0 <= n.value < len(ctx.era_order):
                                ctx.report.err("ERA", rel, n, f"era_id {n.value} out of range 0..{len(ctx.era_order) - 1}")
            if isinstance(node, (Struct, Tuple)) and node.name and node.name not in SCHEMA_TYPES:
                _check_opcode_args(ctx, rel, node)


def _positional_or_id(node, field_names=("id",)) -> list[Str]:
    if isinstance(node, Tuple):
        return [x for item in node.items for x in strings_in(item)][:1]
    return [x for fn in field_names for x in strings_in(node.fields.get(fn))]


def _check_opcode_args(ctx: Context, rel: str, node) -> None:
    name = node.name
    for frag, t in REF_KINDS.items():
        if frag in name:
            for st in _positional_or_id(node, ("id", "event_id", "situation_id", "decision_id")):
                _resolve(ctx, rel, st, {t}, f"{name} target")
            break
    if name.startswith("Era"):
        for st in _positional_or_id(node, ("era", "era_key")):
            _check_era(ctx, rel, st)
    if name in ("IsActor", "AtWarWith"):
        for st in _positional_or_id(node, ("actor", "id")):
            _node_ref(ctx, rel, st, False)
    if name in ("ControlsState", "AddStateInfra"):
        for st in _positional_or_id(node, ("state", "state_key")):
            if st.value not in ctx.state_keys and st.value not in ctx.resolvable:
                ctx.report.err("REF", rel, st, f"{name}: '{st.value}' is not a canonical state key")
    if name in ("ChokepointDisrupted", "DisruptChokepoint"):
        for st in _positional_or_id(node, ("id", "chokepoint")):
            if not st.value.startswith("chokepoint:"):
                ctx.report.err("REF", rel, st, f"{name}: '{st.value}' must be a chokepoint:* node id")
    if name == "DateAtLeast":
        for st in _positional_or_id(node, ("date",)):
            if _parse_date(st.value) is None:
                ctx.report.err("DATE", rel, st, f"DateAtLeast '{st.value}' is not a valid YYYY-MM-DD date")


def _parse_date(text: str):
    m = DATE_RE.match(text)
    if not m:
        return None
    try:
        return date(int(m[1]), int(m[2] or 1), int(m[3] or 1))
    except ValueError:
        return None


def check_history(ctx: Context) -> None:
    for e in ctx.corpus.entities:
        if not ctx.in_scope(e.file):
            continue
        f = e.node.fields
        if "historical_status" not in f:
            continue
        st = f["historical_status"].name if isinstance(f["historical_status"], Ident) else None
        ry, note, eid = i(f.get("reference_year")), s(f.get("verification_note")), s(f.get("id")) or e.type
        if ry is not None:
            if ry >= 2026 and st != "Projected":
                ctx.report.err("HISTORY", e.file, f["historical_status"], f"{eid}: reference_year {ry} >= 2026 requires historical_status: Projected")
            if ry <= 2025 and st == "Projected":
                ctx.report.warn("HISTORY", e.file, f["historical_status"], f"{eid}: reference_year {ry} <= 2025 tagged Projected; verify and tag VerifiedHistorical")
        if st == "VerifiedHistorical" and (note is None or len(note.strip()) < 12):
            ctx.report.err("HISTORY", e.file, f.get("verification_note", e.node), f"{eid}: VerifiedHistorical requires verification_note (>= 12 chars)")
        era_start = s(f.get("era_start"))
        if st == "VerifiedHistorical" and era_start in FUTURE_ERAS:
            ctx.report.err("HISTORY", e.file, f["historical_status"], f"{eid}: era_start '{era_start}' is projected; historical_status must be Projected")
        if note and spanish_score(note) >= 3:
            ctx.report.warn("ENGLISH", e.file, f["verification_note"], f"{eid}: verification_note looks Spanish; engineering text must be English")
        rd_node = unwrap_option(f.get("reference_date"))
        if isinstance(rd_node, Str):
            d = _parse_date(rd_node.value)
            if d is None:
                ctx.report.err("DATE", e.file, rd_node, f"{eid}: reference_date '{rd_node.value}' is not YYYY[-MM[-DD]]")
            elif ry is not None and d.year != ry:
                ctx.report.err("DATE", e.file, rd_node, f"{eid}: reference_date year {d.year} != reference_year {ry}")
        if ry is None:
            continue
        era_key = s(f.get("era_key"))
        if era_key in ctx.era_ranges:
            lo, hi = ctx.era_ranges[era_key]
            if not lo <= ry <= hi:
                ctx.report.err("ERA", e.file, f["era_key"], f"{eid}: reference_year {ry} outside era '{era_key}' ({lo}-{hi if hi < 99999 else '...'})")
        keys = [x.value for x in strings_in(f.get("era_keys")) if x.value in ctx.era_ranges]
        if keys and not any(ctx.era_ranges[k][0] <= ry <= ctx.era_ranges[k][1] for k in keys):
            ctx.report.err("ERA", e.file, f["era_keys"], f"{eid}: reference_year {ry} outside all era_keys {keys}")

