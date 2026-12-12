"""Localization parity/quality, manifest, quotas, git-scope, and stats checks."""
from __future__ import annotations

import re
from collections import Counter, defaultdict

from lore_corpus import LORE, ROOT, git_porcelain, ints_in, s, strings_in, walk
from lore_spec import (
    ALL_SHARDS, BP_LIMIT, BP_OPS, EDGE_KIND_ARGS, EFFECT_FIELDS, EFFECT_OPS, ENUMS, L10N_KEY_FIELDS,
    NON_L10N_KEY_FIELDS, NONNEG_BP, NONNEG_INT, QUOTAS, REGIONAL_SHARDS, RIPPLE_FIELDS, RIPPLE_OPS,
    SCALE_BP_LIMIT, SCALE_BP_SUFFIXES, TRIGGER_FIELDS, TRIGGER_OPS, shard_files,
)
from ron_parser import Bool, Ident, List, Map, Str, Struct, Tuple, unwrap_option

L10N_KEY_RE = re.compile(r"^[a-z0-9_.]+$")
PLACEHOLDER_RE = re.compile(r"\{[^{}]*\}")
EN_STOP = {"the", "and", "with", "which", "their", "from", "into", "between", "against", "while", "would"}
ES_STOP = {"el", "los", "las", "del", "que", "por", "para", "una", "con", "sus", "entre", "como"}
ES_MISSING_ACCENT = {
    "nacion", "politica", "politico", "economica", "economico", "region", "situacion", "decision", "mexico",
    "estrategica", "estrategico", "energia", "petroleo", "tecnologia", "revolucion", "constitucion", "republica",
    "atlantico", "pacifico", "democratica", "sovietica", "sovietico", "transicion", "produccion", "poblacion",
    "nucleo", "nuclearizacion", "articulo", "historico", "historica", "critico", "critica", "comision", "union",
}


def words_in(text: str) -> set[str]:
    return set(re.findall(r"[a-záéíóúñü]+", text.lower()))


def spanish_score(text: str) -> int:
    return len(words_in(text) & ES_STOP) + (3 if "¿" in text or "¡" in text else 0)


def is_l10n_field(fname: str) -> bool:
    return fname in L10N_KEY_FIELDS or fname.endswith(tuple("_" + x for x in L10N_KEY_FIELDS))


def check_localization(ctx) -> None:
    rep, corpus = ctx.report, ctx.corpus
    defs = {"en": defaultdict(list), "es": defaultdict(list)}
    per_file = {}
    for lang in ("en", "es"):
        for rel in corpus.l10n_files[lang]:
            tree = corpus.trees[rel]
            if not isinstance(tree, Struct):
                rep.err("L10N", rel, tree, 'localization file must be ( language: "..", entries: { .. } )')
                continue
            if s(tree.fields.get("language")) != lang:
                rep.err("L10N", rel, tree, f'language must be "{lang}"')
            extra = set(tree.fields) - {"language", "entries"}
            if extra:
                rep.warn("L10N", rel, tree, f"unexpected fields: {', '.join(sorted(extra))}")
            entries = tree.fields.get("entries")
            if not isinstance(entries, Map):
                rep.err("L10N", rel, tree, 'entries must be a map { "key": "text", ... }')
                continue
            keys = {}
            for k, v in entries.pairs:
                if not isinstance(k, Str):
                    rep.err("L10N", rel, k, "localization keys must be strings")
                    continue
                if not L10N_KEY_RE.match(k.value):
                    rep.err("L10N", rel, k, f"key '{k.value}' must be lowercase [a-z0-9_.]")
                if not isinstance(v, Str) or not v.value.strip():
                    rep.err("L10N", rel, v, f"empty or non-string text for key '{k.value}'")
                defs[lang][k.value].append((rel, k, v))
                keys[k.value] = (k, v)
            per_file[rel] = keys
    for lang in ("en", "es"):
        for key, locs in defs[lang].items():
            for rel, k, _ in locs[1:]:
                rep.err("L10N", rel, k, f"duplicate {lang} key '{key}' (first at data/lore/{locs[0][0]}:{locs[0][1].line})")
    for rel in corpus.l10n_files["en"] + corpus.l10n_files["es"]:
        lang = rel.split("/")[1]
        other = rel.replace(f"/{lang}/", "/es/" if lang == "en" else "/en/")
        if other not in per_file:
            if rel in per_file:
                rep.err("L10N", rel, None, f"no matching counterpart data/lore/{other}")
            continue
        if rel not in per_file:
            continue
        for key, (k, _v) in per_file[rel].items():
            if key not in per_file[other]:
                rep.err("L10N_PARITY", rel, k, f"key '{key}' missing from data/lore/{other}")
    if ctx.mode == "full":
        for a, b in (("en", "es"), ("es", "en")):
            for key in sorted(set(defs[a]) - set(defs[b])):
                rel, k, _ = defs[a][key][0]
                rep.err("L10N_PARITY", rel, k, f"key '{key}' exists in {a} but in no {b} shard")
    refs = defaultdict(list)
    unclassified = set()
    for rel in corpus.data_files:
        for node, _pf in walk(corpus.trees[rel]):
            if not isinstance(node, Struct):
                continue
            for fname, val in node.fields.items():
                if is_l10n_field(fname) or (fname.endswith("_keys") and fname != "era_keys" and fname[:-1] in L10N_KEY_FIELDS):
                    for st in strings_in(val):
                        refs[st.value].append((rel, st))
                elif fname.endswith("_key") and fname not in NON_L10N_KEY_FIELDS:
                    unclassified.add(fname)
                    for st in strings_in(val):
                        if st.value in defs["en"] or st.value in defs["es"]:
                            refs[st.value].append((rel, st))
    for fname in sorted(unclassified):
        rep.info("L10N", "", None, f"field '{fname}' ends in _key but is not a known localization field")
    for key, locs in refs.items():
        for lang in ("en", "es"):
            if key not in defs[lang]:
                for rel, st in locs:
                    rep.err("L10N_MISSING", rel, st, f"localization key '{key}' missing in {lang}")
    for key, locs in defs["en"].items():
        if key not in refs:
            rel, k, _ = locs[0]
            rep.warn("L10N_ORPHAN", rel, k, f"en key '{key}' is never referenced by any data file")
    for key, locs in defs["es"].items():
        if key not in refs and key not in defs["en"]:
            rel, k, _ = locs[0]
            rep.warn("L10N_ORPHAN", rel, k, f"es key '{key}' is never referenced by any data file")
    for key, locs in defs["es"].items():
        if key not in defs["en"]:
            continue
        rel, k, v = locs[0]
        ev = defs["en"][key][0][2]
        if not isinstance(v, Str) or not isinstance(ev, Str):
            continue
        if sorted(PLACEHOLDER_RE.findall(v.value)) != sorted(PLACEHOLDER_RE.findall(ev.value)):
            rep.err("L10N_PARITY", rel, v, f"placeholder mismatch for '{key}' between en and es")
        words = words_in(v.value)
        if v.value.strip() == ev.value.strip() and len(v.value.split()) >= 4:
            rep.warn("L10N_QUALITY", rel, v, f"es text for '{key}' is identical to en (untranslated)")
        elif len(set(re.findall(r"[a-z]+", v.value.lower())) & EN_STOP) >= 2:
            en_hits = sorted(set(re.findall(r"[a-z]+", v.value.lower())) & EN_STOP)
            rep.warn("L10N_QUALITY", rel, v, f"es text for '{key}' contains English words ({', '.join(en_hits)})")
        bad = sorted(words & ES_MISSING_ACCENT)
        if bad:
            rep.warn("L10N_QUALITY", rel, v, f"es text for '{key}' lacks diacritics: {', '.join(bad)}")
        en_rel, _, _ = defs["en"][key][0]
        if spanish_score(ev.value) >= 3:
            rep.warn("L10N_QUALITY", en_rel, ev, f"en text for '{key}' looks Spanish")


def _manifest_paths(tree) -> list[Str]:
    return [n for n, _ in walk(tree) if isinstance(n, Str) and n.value.endswith(".ron")]


def check_manifest(ctx) -> None:
    if not (ctx.mode == "full" or "global_core" in ctx.shards):
        return
    rel = "schema_manifest.ron"
    tree = ctx.corpus.trees.get(rel)
    if tree is None:
        return
    canonical = {f for sh in ALL_SHARDS for f in shard_files(sh)} - {rel}
    own = set(shard_files("global_core")) - {rel}
    listed = {}
    for st in _manifest_paths(tree):
        v = st.value.replace("\\", "/")
        path = (ROOT / v) if v.startswith("data/") else (LORE / v)
        try:
            key = path.resolve().relative_to(LORE.resolve()).as_posix()
        except ValueError:
            key = None
        if ctx.mode == "full":
            if not path.exists():
                ctx.report.err("MANIFEST", rel, st, f"listed file '{st.value}' does not exist")
        else:
            if key in own and not path.exists():
                ctx.report.err("MANIFEST", rel, st, f"listed global_core file '{st.value}' does not exist")
            elif key and key not in canonical and not path.exists():
                ctx.report.err("MANIFEST", rel, st, f"listed file '{st.value}' is not a canonical shard path and does not exist")
        if key:
            if key in listed:
                ctx.report.warn("MANIFEST", rel, st, f"'{st.value}' listed more than once")
            listed[key] = st
    if ctx.mode == "full":
        on_disk = {p.relative_to(LORE).as_posix() for p in LORE.rglob("*.ron")} - {rel}
        for missing in sorted(on_disk - set(listed)):
            ctx.report.err("MANIFEST", rel, None, f"data/lore/{missing} exists on disk but is not registered in schema_manifest.ron")
    else:
        for missing in sorted(canonical - set(listed)):
            ctx.report.warn("MANIFEST", rel, None, f"canonical file data/lore/{missing} is not registered in schema_manifest.ron")


def check_quotas(ctx) -> None:
    labels = ("situations", "events", "decisions", "news", "nodes", "edges", "chains")
    prefix_map = {"situations": "situations/", "decisions": "decisions/", "news": "news/",
                  "nodes": "graph/nodes_", "edges": "graph/edges_"}
    for sh in ctx.shards:
        files = set(shard_files(sh))
        if not all((LORE / f).exists() for f in files):
            continue
        counts = shard_counts(ctx, files)
        events_file = next((f for f in shard_files(sh) if f.startswith("events/")), shard_files(sh)[0])
        for label, need in zip(labels, QUOTAS[sh]):
            if counts[label] < need:
                target = events_file if label in ("events", "chains") else next(
                    (f for f in files if f.startswith(prefix_map[label])), events_file
                )
                ctx.report.warn("QUOTA", target, None, f"{sh}: {label} {counts[label]} < required {need}")
        if sh == "mexico" or sh in REGIONAL_SHARDS:
            eras = {s(e.node.fields.get("era_key")) for e in ctx.corpus.of_type("EventDef", files)}
            missing = [k for k in ctx.era_order if k not in eras]
            if missing:
                ctx.report.warn("QUOTA", events_file, None, f"{sh}: events missing eras: {', '.join(missing)}")
        if sh == "mexico":
            cats = {e.node.fields.get("category").name for e in ctx.corpus.of_type("EventDef", files)
                    if isinstance(e.node.fields.get("category"), Ident)}
            missing = sorted(ENUMS["Category"] - cats)
            if missing:
                ctx.report.warn("QUOTA", events_file, None, f"mexico: events missing categories: {', '.join(missing)}")


def shard_counts(ctx, files: set) -> dict:
    chains = 0
    for rel in files:
        if rel in ctx.corpus.trees and not rel.startswith("localization/"):
            chains += sum(1 for n, _ in walk(ctx.corpus.trees[rel]) if isinstance(n, (Struct, Tuple)) and n.name == "ScheduleEvent")
    l10n = {lang: sum(len(ctx.corpus.trees[f].fields["entries"].pairs) for f in files
                      if f.startswith(f"localization/{lang}/") and f in ctx.corpus.trees
                      and isinstance(ctx.corpus.trees[f], Struct) and isinstance(ctx.corpus.trees[f].fields.get("entries"), Map))
            for lang in ("en", "es")}
    return {
        "situations": len(ctx.corpus.of_type("SituationDef", files)),
        "events": len(ctx.corpus.of_type("EventDef", files)),
        "decisions": len(ctx.corpus.of_type("DecisionDef", files)),
        "news": len(ctx.corpus.of_type("NewsDispatchDef", files)),
        "nodes": len(ctx.corpus.of_type("GraphNode", files)),
        "edges": len(ctx.corpus.of_type("GraphEdge", files)),
        "chains": chains, "l10n_en": l10n["en"], "l10n_es": l10n["es"],
    }


def check_git_scope(ctx) -> None:
    lines, err = git_porcelain()
    if lines is None:
        ctx.report.err("GIT_SCOPE", "<git>", None, f"git status failed: {err}")
        return
    allowed = ("data/lore/", "docs/history/", "tools/lore-validator/")
    for ln in lines:
        for p in ln[3:].split(" -> "):
            p = p.strip().strip('"')
            if not p.startswith(allowed):
                ctx.report.err("GIT_SCOPE", "<git>", None, f"out-of-scope change '{ln[:2].strip()} {p}' (allowed: {', '.join(allowed)})")


def _positional_or_id(node, field_names=("id",)) -> list[Str]:
    if isinstance(node, Tuple):
        return [x for item in node.items for x in strings_in(item)][:1]
    return [x for fn in field_names for x in strings_in(node.fields.get(fn))]


def check_bounds(ctx) -> None:
    for rel in ctx.scoped_files():
        for node, _pf in walk(ctx.corpus.trees[rel]):
            if isinstance(node, Struct):
                for fname, val in node.fields.items():
                    if fname.endswith("_bp"):
                        lo, hi = (0, SCALE_BP_LIMIT) if fname.endswith(SCALE_BP_SUFFIXES) else (0, BP_LIMIT) if fname in NONNEG_BP else (-BP_LIMIT, BP_LIMIT)
                        for n in ints_in(val):
                            if not lo <= n.value <= hi:
                                ctx.report.err("BOUNDS", rel, n, f"{fname} = {n.value} outside [{lo}, {hi}]")
                    if fname in NONNEG_INT:
                        for n in ints_in(val):
                            if n.value < 0:
                                ctx.report.err("BOUNDS", rel, n, f"{fname} = {n.value} must be >= 0")
            if isinstance(node, Tuple) and node.name in BP_OPS:
                lo, hi = BP_OPS[node.name]
                for n in ints_in(node):
                    if not lo <= n.value <= hi:
                        ctx.report.err("BOUNDS", rel, n, f"{node.name}({n.value}) outside [{lo}, {hi}]")


def _op_name(node):
    node = unwrap_option(node)
    if isinstance(node, Ident):
        return node.name, node
    if isinstance(node, (Tuple, Struct)):
        return node.name, node
    return None, node


def _check_trigger(ctx, rel, node) -> None:
    name, n = _op_name(node)
    if n is None:
        return
    if name not in TRIGGER_OPS:
        ctx.report.warn("OPCODE", rel, n, f"unknown trigger opcode '{name}'")
    if name in ("AllOf", "AnyOf", "Not") and isinstance(n, Tuple):
        for item in n.items:
            for sub in (item.items if isinstance(item, List) else [item]):
                _check_trigger(ctx, rel, sub)


def check_opcodes(ctx) -> None:
    set_flags, has_flags, caps_set, caps_has = {}, {}, set(), {}
    for rel in ctx.corpus.data_files:
        scoped = ctx.in_scope(rel)
        for node, _pf in walk(ctx.corpus.trees[rel]):
            if isinstance(node, Struct) and scoped:
                for fname, val in node.fields.items():
                    if fname in TRIGGER_FIELDS:
                        _check_trigger(ctx, rel, val)
                    elif fname in EFFECT_FIELDS or fname in RIPPLE_FIELDS:
                        ops = RIPPLE_OPS if fname in RIPPLE_FIELDS else EFFECT_OPS
                        lst = unwrap_option(val)
                        if not isinstance(lst, List):
                            ctx.report.err("SCHEMA", rel, val, f"{fname} must be a list")
                            continue
                        for item in lst.items:
                            name, n = _op_name(item)
                            if name not in ops:
                                ctx.report.warn("OPCODE", rel, n, f"unknown {fname} opcode '{name}'")
                if node.name:
                    for (op, arg) in EDGE_KIND_ARGS:
                        if node.name == op and isinstance(node.fields.get(arg), Ident):
                            v = node.fields[arg]
                            if v.name not in ENUMS["EdgeKind"]:
                                ctx.report.warn("ENUM", rel, v, f"unknown EdgeKind variant '{v.name}' in {op}")
            if isinstance(node, Struct) and "capability_flags" in node.fields:
                caps_set.update(x.value for x in strings_in(node.fields["capability_flags"]))
            if isinstance(node, (Tuple, Struct)) and node.name:
                for st in _positional_or_id(node, ("flag", "id")):
                    if node.name in ("SetFlag", "SetGlobalFlag"):
                        set_flags.setdefault(st.value, (rel, st))
                    elif node.name in ("HasFlag", "HasGlobalFlag"):
                        has_flags.setdefault(st.value, (rel, st))
                    elif node.name == "UnlockCapability":
                        caps_set.add(st.value)
                    elif node.name == "HasCapability":
                        caps_has.setdefault(st.value, (rel, st))
    for flag, (rel, st) in has_flags.items():
        if flag not in set_flags:
            ctx.report.info("FLAG", rel, st, f"flag '{flag}' is checked but never set by any SetFlag")
    for cap, (rel, st) in caps_has.items():
        if cap not in caps_set:
            ctx.report.info("CAPABILITY", rel, st, f"capability '{cap}' is checked but never unlocked or declared")
    if ctx.mode == "full":
        targets = set()
        for rel in ctx.corpus.data_files:
            for node, _ in walk(ctx.corpus.trees[rel]):
                if isinstance(node, (Struct, Tuple)) and node.name == "ScheduleEvent":
                    targets.update(x.value for x in _positional_or_id(node, ("id", "event_id")))
        for e in ctx.corpus.of_type("EventDef"):
            if isinstance(e.node.fields.get("is_chain_followup"), Bool) and e.node.fields["is_chain_followup"].value:
                if s(e.node.fields.get("id")) not in targets:
                    ctx.report.warn("CHAIN", e.file, e.node, f"chain follow-up '{s(e.node.fields.get('id'))}' is never scheduled by a ScheduleEvent")


def collect_stats(ctx) -> dict:
    files = set(ctx.corpus.data_files + ctx.corpus.l10n_files["en"] + ctx.corpus.l10n_files["es"])
    scoped = files if ctx.scope is None else files & ctx.scope
    c = shard_counts(ctx, scoped)
    statuses = Counter()
    for e in ctx.corpus.entities:
        if e.file in scoped and isinstance(e.node.fields.get("historical_status"), Ident):
            statuses[e.node.fields["historical_status"].name] += 1
    l10n_keys = {lang: {k.value for f in ctx.corpus.l10n_files[lang] if f in scoped
                        for k, _ in (ctx.corpus.trees[f].fields.get("entries").pairs
                                     if isinstance(ctx.corpus.trees[f], Struct) and isinstance(ctx.corpus.trees[f].fields.get("entries"), Map) else [])
                        if isinstance(k, Str)} for lang in ("en", "es")}
    ref_keys = set()
    for rel in scoped:
        if rel.startswith("localization/"):
            continue
        for n, _ in walk(ctx.corpus.trees[rel]):
            if isinstance(n, Struct):
                for fname, val in n.fields.items():
                    if is_l10n_field(fname):
                        ref_keys.update(x.value for x in strings_in(val))

    def enum_counter(t, field):
        return dict(sorted(Counter(e.node.fields[field].name for e in ctx.corpus.of_type(t, scoped)
                                   if isinstance(e.node.fields.get(field), Ident)).items()))

    stats = {
        "files_parsed": len(scoped),
        "data_files": len([f for f in scoped if not f.startswith("localization/")]),
        "l10n_files_en": len([f for f in scoped if f.startswith("localization/en/")]),
        "l10n_files_es": len([f for f in scoped if f.startswith("localization/es/")]),
        "totals": {
            "nodes": c["nodes"], "edges": c["edges"], "situations": c["situations"], "events": c["events"],
            "decisions": c["decisions"], "news": c["news"], "schedule_event_links": c["chains"],
            "l10n_keys_en": len(l10n_keys["en"]), "l10n_keys_es": len(l10n_keys["es"]),
            "referenced_l10n_keys": len(ref_keys),
            "verified_historical": statuses.get("VerifiedHistorical", 0), "projected": statuses.get("Projected", 0),
        },
        "nodes_by_kind": enum_counter("GraphNode", "kind"),
        "nodes_by_tier": enum_counter("GraphNode", "promotion_tier"),
        "edges_by_kind": enum_counter("GraphEdge", "kind"),
        "events_by_category": enum_counter("EventDef", "category"),
        "events_by_era": dict(sorted(Counter(s(e.node.fields.get("era_key")) for e in ctx.corpus.of_type("EventDef", scoped)).items(), key=lambda kv: str(kv[0]))),
        "per_shard": {sh: shard_counts(ctx, set(shard_files(sh))) for sh in ctx.shards},
    }
    if ctx.mode == "full":
        present = ctx.required & ctx.node_ids
        dups = sum(c - 1 for c in Counter(s(e.node.fields.get("id")) for e in ctx.corpus.of_type("GraphNode")).values() if c > 1)
        stats["coverage"] = {"required": len(ctx.required), "present": len(present),
                             "missing": len(ctx.required - present), "duplicates": dups,
                             "extra_nodes": len(ctx.node_ids - ctx.required)}
    return stats
