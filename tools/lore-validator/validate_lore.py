#!/usr/bin/env python3
"""Total Horizon lore validator (zero external dependencies, Python 3.12).

Usage:
  python tools/lore-validator/validate_lore.py                  # full cross-shard validation
  python tools/lore-validator/validate_lore.py --shard mexico   # one shard (or worker name, e.g. mexico-lead)
  python tools/lore-validator/validate_lore.py --files data/lore/events/mena.ron ...
  Options: --json (print JSON only) --json-out PATH --allow-warnings --max-print N

Exit code 0 only when there are zero errors and zero warnings (unless --allow-warnings).
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True  # keep tools/lore-validator free of __pycache__

import argparse
import json
from pathlib import Path

import lore_checks as checks
import lore_graph as graph
import lore_l10n as l10n
import lore_lint as lint
import lore_logic as logic
from lore_corpus import LORE, ROOT, Corpus, Report, load_registry, rel_lore
from lore_spec import ALL_SHARDS, DOCS, SHARD_TO_WORKER, WORKER_TO_SHARD, shard_files


def resolve_scope(args) -> tuple[str, list[str], set | None]:
    """Return (mode, shards, scope_files). scope_files None = everything."""
    if args.shard:
        shards = []
        for name in args.shard:
            shard = WORKER_TO_SHARD.get(name, name)
            if shard not in ALL_SHARDS:
                raise SystemExit(f"unknown shard '{name}'; valid: {', '.join(ALL_SHARDS)} or worker names")
            shards.append(shard)
        scope = {f for sh in shards for f in shard_files(sh)}
        return "shard", shards, scope
    if args.files:
        scope = set()
        for raw in args.files:
            p = Path(raw)
            p = p if p.is_absolute() else (ROOT / p)
            try:
                scope.add(rel_lore(p.resolve()))
            except ValueError:
                raise SystemExit(f"{raw} is not under data/lore/")
        return "files", [], scope
    return "full", list(ALL_SHARDS), None


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--shard", nargs="+", help="shard or worker name(s)")
    ap.add_argument("--files", nargs="+", help="explicit data/lore files (syntax + l10n + refs)")
    ap.add_argument("--json", action="store_true", help="print JSON report only")
    ap.add_argument("--json-out", help="write JSON report to this path")
    ap.add_argument("--allow-warnings", action="store_true")
    ap.add_argument("--enforce-git-scope", action="store_true", help="fail if git status contains changes outside data/lore, docs/history, tools/lore-validator")
    ap.add_argument("--max-print", type=int, default=500)
    args = ap.parse_args(argv)

    mode, shards, scope = resolve_scope(args)
    report = Report(scope=scope)
    registry = load_registry()
    corpus = Corpus(report)
    ctx = checks.Context(corpus, report, registry, mode, shards, scope)

    checks.check_expected_files(ctx)
    checks.check_top_level(ctx)
    checks.check_schema(ctx)
    checks.check_ids(ctx)
    checks.check_nodes_and_coverage(ctx)
    graph.check_edges_and_graph(ctx)
    graph.check_ai_readiness(ctx)
    checks.check_refs(ctx)
    checks.check_history(ctx)
    logic.check_canonical_sync(ctx)
    logic.check_schedule_dag(ctx)
    logic.check_flags(ctx)
    logic.check_gameplay_balance(ctx)
    l10n.check_bounds(ctx)
    l10n.check_opcodes(ctx)
    l10n_defs = l10n.check_localization(ctx)
    lint.check_es_quality(ctx, l10n_defs)
    lint.check_english_standard(ctx)
    lint.check_projection_realism(ctx, l10n_defs)
    l10n.check_manifest(ctx)
    l10n.check_quotas(ctx)
    if args.enforce_git_scope:
        l10n.check_git_scope(ctx)

    stats = l10n.collect_stats(ctx)
    errors, warnings, infos = report.by_level("error"), report.by_level("warning"), report.by_level("info")
    passed = not errors and (args.allow_warnings or not warnings)
    result = {
        "validator": "tools/lore-validator/validate_lore.py",
        "mode": mode,
        "shards": shards,
        "status": "PASS" if passed else "FAIL",
        "error_count": len(errors),
        "warning_count": len(warnings),
        "info_count": len(infos),
        "stats": stats,
        "errors": [f.__dict__ for f in errors],
        "warnings": [f.__dict__ for f in warnings],
        "info": [f.__dict__ for f in infos],
    }
    if args.json_out:
        Path(args.json_out).write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    if args.json:
        print(json.dumps(result, indent=2, ensure_ascii=False))
    else:
        print_human(result, errors, warnings, infos, args.max_print)
    return 0 if passed else 1


def print_human(result, errors, warnings, infos, max_print: int) -> None:
    out = sys.stdout
    st = result["stats"]
    t = st["totals"]
    out.write(f"Total Horizon lore validator - mode={result['mode']}"
              + (f" shards={','.join(result['shards'])}" if result["mode"] == "shard" else "") + "\n")
    out.write(f"  files parsed: {st['files_parsed']} (data {st['data_files']}, l10n en {st['l10n_files_en']} / es {st['l10n_files_es']})\n")
    out.write(
        f"  nodes {t['nodes']} | edges {t['edges']} | situations {t['situations']} | events {t['events']} | "
        f"decisions {t['decisions']} | news {t['news']} | schedule_event_links {t['schedule_event_links']}\n"
        f"  l10n keys EN {t['l10n_keys_en']} / ES {t['l10n_keys_es']} | referenced keys {t['referenced_l10n_keys']} | "
        f"VerifiedHistorical {t['verified_historical']} / Projected {t['projected']}\n"
    )
    cov = st.get("coverage")
    if cov:
        out.write(f"  coverage: {cov['present']}/{cov['required']} required node IDs present, "
                  f"{cov['missing']} missing, {cov['duplicates']} duplicates\n")
    gr = st.get("graph") or {}
    if gr:
        out.write(f"  graph: giant component {gr.get('giant_component_size', 0)}/{gr.get('nodes_total', 0)} "
                  f"({gr.get('component_count', 0)} components, {gr.get('isolated_count', 0)} isolated) | "
                  f"AI O(N*k) ready: {gr.get('ai_actors_ready', 0)}/{gr.get('ai_actors_checked', 0)}\n")
    bal = (st.get("balance") or {}).get("events_by_shard_era") or {}
    if bal:
        eras = ["industrial_empires", "total_war", "cold_war", "modern_era", "near_future", "endless_horizon"]
        out.write("  events per region x era (ind/tw/cw/mod/nf/eh):\n")
        for sh, row in bal.items():
            counts = "/".join(str(row.get(e, 0)) for e in eras)
            out.write(f"    {sh:<18} {counts}\n")
    if st["per_shard"]:
        out.write("  per shard (sit/evt/dec/news/nodes/edges/chains, en/es keys):\n")
        for sh, row in st["per_shard"].items():
            out.write(f"    {sh:<18} {row['situations']}/{row['events']}/{row['decisions']}/{row['news']}/"
                      f"{row['nodes']}/{row['edges']}/{row['chains']}  l10n {row['l10n_en']}/{row['l10n_es']}"
                      f"  worker={SHARD_TO_WORKER.get(sh, '?')}\n")
    for label, items in (("ERRORS", errors), ("WARNINGS", warnings)):
        if items:
            out.write(f"\n{label} ({len(items)}):\n")
            for f in items[:max_print]:
                out.write(f"  {f.render()}\n")
            if len(items) > max_print:
                out.write(f"  ... {len(items) - max_print} more (use --json)\n")
    if infos:
        out.write(f"\nINFO ({len(infos)}): " + "; ".join(sorted({f.check for f in infos})) + " (use --json for detail)\n")
    out.write(f"\nRESULT: {result['status']} - {result['error_count']} errors, {result['warning_count']} warnings\n")


if __name__ == "__main__":
    sys.exit(main())
