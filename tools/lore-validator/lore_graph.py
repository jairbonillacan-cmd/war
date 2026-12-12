"""Graph structural integrity, connectivity, and deterministic kuro-ai readiness (Gate 4)."""
from __future__ import annotations

from collections import defaultdict, deque

from lore_corpus import i, s, shard_of, strings_in
from ron_parser import Ident, List, Struct

AI_CONTEXT = "graph/ai_strategic_context.ron"
MAX_RELEVANT_ACTORS = 12


def _era_span(ctx, es: str | None, ee: str | None) -> tuple[int, int]:
    last = len(ctx.era_order) - 1
    lo = ctx.era_order.index(es) if es in ctx.era_order else 0
    hi = ctx.era_order.index(ee) if ee in ctx.era_order else last
    return lo, hi


def _overlaps(a: tuple[int, int], b: tuple[int, int]) -> bool:
    return a[0] <= b[1] and b[0] <= a[1]


def check_edges_and_graph(ctx) -> None:
    """Enforce zero dangling/self-loop/duplicate edges and 100% single-component connectivity."""
    seen: dict[tuple, list[tuple]] = defaultdict(list)
    node_entities = {s(e.node.fields.get("id")): e for e in ctx.corpus.of_type("GraphNode") if s(e.node.fields.get("id"))}
    undirected: dict[str, set[str]] = defaultdict(set)
    incident: dict[str, list[tuple[int, str, str]]] = defaultdict(list)
    cp_ctrl: dict[str, int] = defaultdict(int)
    cp_exp: dict[str, int] = defaultdict(int)

    for e in ctx.corpus.of_type("GraphEdge"):
        f = e.node.fields
        src, tgt = s(f.get("source")), s(f.get("target"))
        kind = f.get("kind").name if isinstance(f.get("kind"), Ident) else None
        direction = f.get("direction").name if isinstance(f.get("direction"), Ident) else None
        es, ee = s(f.get("era_start")), s(f.get("era_end"))
        w = i(f.get("weight_bp")) or 0

        if src and src not in ctx.resolvable:
            ctx.report.err("EDGE_DANGLING", e.file, f.get("source", e.node), f"edge source '{src}' does not resolve to any GraphNode")
        if tgt and tgt not in ctx.resolvable:
            ctx.report.err("EDGE_DANGLING", e.file, f.get("target", e.node), f"edge target '{tgt}' does not resolve to any GraphNode")
        if src and src == tgt:
            ctx.report.err("EDGE_SELF_LOOP", e.file, e.node, f"self-loop edge {src} -> {tgt}")
        if es in ctx.era_order and ee in ctx.era_order and ctx.era_order.index(ee) < ctx.era_order.index(es):
            ctx.report.err("ERA", e.file, f.get("era_end"), f"era_end '{ee}' precedes era_start '{es}'")

        span = _era_span(ctx, es, ee)
        hit = None
        for rec in seen[(src, tgt, kind)]:
            if _overlaps(span, rec[3]):
                hit = rec
                break
        if hit is None:
            for rec in seen[(tgt, src, kind)]:
                if (direction == "Bidirectional" or rec[2] == "Bidirectional") and _overlaps(span, rec[3]):
                    hit = rec
                    break
        if hit is not None:
            ctx.report.err(
                "EDGE_DUPLICATE", e.file, e.node,
                f"duplicate typed edge {src}->{tgt} {kind} ({es}..{ee or 'end'}) overlaps data/lore/{hit[0]}:{hit[1]} ({hit[4]})",
            )
        else:
            seen[(src, tgt, kind)].append((e.file, e.node.line, direction, span, f"{es}..{ee or 'end'}"))

        if src in node_entities and tgt in node_entities and src != tgt:
            undirected[src].add(tgt)
            undirected[tgt].add(src)
            incident[src].append((abs(w), tgt, kind or ""))
            incident[tgt].append((abs(w), src, kind or ""))
            for end in (src, tgt):
                if end.startswith("chokepoint:"):
                    if kind == "ChokepointControl":
                        cp_ctrl[end] += 1
                    elif kind == "ChokepointExposure":
                        cp_exp[end] += 1

    ctx.graph_incident = incident
    ctx.graph_stats = {}
    if ctx.mode != "full":
        return

    all_nodes = sorted(node_entities)
    isolated = [nid for nid in all_nodes if not undirected[nid]]
    for nid in isolated:
        ent = node_entities[nid]
        owner = ctx.owner.get(nid, shard_of(ent.file) or "?")
        ctx.report.err("GRAPH_ISOLATED", ent.file, ent.node, f"isolated node '{nid}' has degree 0 (owner {owner})")

    visited: set[str] = set()
    components: list[list[str]] = []
    for nid in all_nodes:
        if nid in visited:
            continue
        comp: list[str] = []
        q = deque([nid])
        visited.add(nid)
        while q:
            cur = q.popleft()
            comp.append(cur)
            for nxt in sorted(undirected[cur]):
                if nxt not in visited:
                    visited.add(nxt)
                    q.append(nxt)
        components.append(sorted(comp))
    components.sort(key=lambda c: (-len(c), c[0]))

    giant_size = len(components[0]) if components else 0
    non_giant = components[1:]
    if non_giant:
        ctx.report.err(
            "GRAPH_DISCONNECTED", "<graph>", None,
            f"graph is disconnected: giant component {giant_size}/{len(all_nodes)} ({len(components)} components, {len(isolated)} isolated)",
        )
        for idx, comp in enumerate(non_giant, 1):
            if len(comp) == 1:
                continue  # already reported as GRAPH_ISOLATED with exact file:line
            owners = sorted({ctx.owner.get(n, "?") for n in comp})
            first_ent = node_entities[comp[0]]
            ctx.report.err(
                "GRAPH_DISCONNECTED", first_ent.file, first_ent.node,
                f"disconnected component #{idx} (size {len(comp)}, owner {','.join(owners)}): {', '.join(comp)}",
            )

    ctx.graph_stats = {
        "nodes_total": len(all_nodes),
        "giant_component_size": giant_size,
        "component_count": len(components),
        "isolated_count": len(isolated),
        "isolated_nodes": isolated,
        "non_giant_components": non_giant,
    }
    _check_chokepoint_telemetry(ctx, node_entities, cp_ctrl, cp_exp)


def _check_chokepoint_telemetry(ctx, node_entities, cp_ctrl, cp_exp) -> None:
    ai_tree = ctx.corpus.trees.get(AI_CONTEXT)
    cascades = set()
    if isinstance(ai_tree, Struct) and isinstance(ai_tree.fields.get("chokepoint_cascades"), List):
        for cc in ai_tree.fields["chokepoint_cascades"].items:
            if isinstance(cc, Struct):
                cp = s(cc.fields.get("chokepoint"))
                if cp:
                    cascades.add(cp)
    for nid in sorted(n for n in node_entities if n.startswith("chokepoint:")):
        if cp_ctrl[nid] == 0:
            ctx.report.info("CHOKEPOINT", node_entities[nid].file, node_entities[nid].node, f"{nid}: no ChokepointControl edge")
        if cp_exp[nid] == 0:
            ctx.report.info("CHOKEPOINT", node_entities[nid].file, node_entities[nid].node, f"{nid}: no ChokepointExposure edge")
        if nid not in cascades:
            ctx.report.info("CHOKEPOINT", AI_CONTEXT, None, f"{nid}: no ChokepointCascade entry in ai_strategic_context.ron")


def _rank_relevant(edges: list[tuple[int, str, str]], k: int = MAX_RELEVANT_ACTORS) -> list[tuple[int, str, str]]:
    """Deterministic O(k) top-k ranking by (|weight_bp| desc, neighbor_id asc, edge_kind asc)."""
    best: dict[tuple[str, str], int] = {}
    for w, nbr, kind in edges:
        key = (nbr, kind)
        if w > best.get(key, -1):
            best[key] = w
    ranked = sorted(((w, nbr, kind) for (nbr, kind), w in best.items()), key=lambda x: (-x[0], x[1], x[2]))
    return ranked[:k]


def check_ai_readiness(ctx) -> None:
    """Verify deterministic O(N*k) Relevant Actors (ADR-008) and Off-Map promotion mapping (ADR-007)."""
    node_entities = {s(e.node.fields.get("id")): e for e in ctx.corpus.of_type("GraphNode") if s(e.node.fields.get("id"))}
    incident = getattr(ctx, "graph_incident", defaultdict(list))

    # 1. Verify GraphNode promotion tiers (MvpOnMap -> V02OffMapPower -> V10WorldOnMap)
    for nid, ent in sorted(node_entities.items()):
        f = ent.node.fields
        kind = f.get("kind").name if isinstance(f.get("kind"), Ident) else None
        tier = f.get("promotion_tier").name if isinstance(f.get("promotion_tier"), Ident) else None
        grp = s(f.get("offmap_power_group"))
        if kind in ("RegionalBloc", "SubnationalState") and tier != "MvpOnMap":
            ctx.report.err("AI_PROMOTION", ent.file, f.get("promotion_tier", ent.node), f"{nid}: {kind} must have promotion_tier: MvpOnMap")
        if kind == "Country" and nid != "country:MEX":
            if tier not in ("V02OffMapPower", "V10WorldOnMap"):
                ctx.report.err("AI_PROMOTION", ent.file, f.get("promotion_tier", ent.node), f"{nid}: external country must be V02OffMapPower or V10WorldOnMap")
            if grp is None:
                ctx.report.err("AI_PROMOTION", ent.file, f.get("offmap_power_group", ent.node), f"{nid}: external country must set offmap_power_group for v0.2 promotion")

    # 2. Simulate O(N*k) Relevant Actors for all 197 countries + 8 Mexican blocs (full mode)
    ai_ok, ai_total = 0, 0
    if ctx.mode == "full":
        actors = sorted(n for n in node_entities if n.startswith(("country:", "bloc:")))
        for nid in actors:
            ai_total += 1
            ranked = _rank_relevant(incident.get(nid, []))
            if not ranked:
                ent = node_entities[nid]
                owner = ctx.owner.get(nid, "?")
                ctx.report.err(
                    "AI_RELEVANT_ACTORS", ent.file, ent.node,
                    f"{nid}: derived 0 relevant_actors (k={MAX_RELEVANT_ACTORS}); needs >= 1 strategic edge (owner {owner})",
                )
            else:
                ai_ok += 1

    # 3. Validate ai_strategic_context.ron offmap powers, promotion stages, and strategic profiles
    ai_tree = ctx.corpus.trees.get(AI_CONTEXT)
    if not isinstance(ai_tree, Struct):
        return
    if not (ctx.mode == "full" or "global_core" in ctx.shards):
        return

    offmap_seen: set[str] = set()
    offmap_list = ai_tree.fields.get("offmap_powers")
    if isinstance(offmap_list, List):
        for op in offmap_list.items:
            if not isinstance(op, Struct):
                continue
            oid = s(op.fields.get("id"))
            if not oid:
                continue
            offmap_seen.add(oid)
            anchor = s(op.fields.get("anchor_actor"))
            members = [st.value for st in strings_in(op.fields.get("member_actors"))]
            promotes = [st.value for st in strings_in(op.fields.get("v10_promotes_to"))]
            if ctx.mode == "full":
                ai_total += 1
                pool = [edge for m in set(([anchor] if anchor else []) + members + promotes) for edge in incident.get(m, [])]
                if not _rank_relevant(pool):
                    ctx.report.err("AI_RELEVANT_ACTORS", AI_CONTEXT, op, f"{oid}: v0.2 off-map power derives 0 relevant_actors")
                else:
                    ai_ok += 1
                for fld in ("member_actors", "v10_promotes_to"):
                    for st in strings_in(op.fields.get(fld)):
                        ent = node_entities.get(st.value)
                        if ent is None or not st.value.startswith("country:"):
                            continue
                        ngrp = s(ent.node.fields.get("offmap_power_group"))
                        if ngrp != oid:
                            ctx.report.err(
                                "AI_PROMOTION", AI_CONTEXT, st,
                                f"{oid}.{fld} includes {st.value}, but GraphNode ({ent.file}:{ent.node.line}) has offmap_power_group={ngrp!r}",
                            )
    for missing in sorted(ctx.offmap - offmap_seen):
        ctx.report.err("AI_PROMOTION", AI_CONTEXT, ai_tree, f"missing canonical OffMapPowerDef '{missing}'")

    # Promotion stages v0.1 -> v0.2 -> v1.0
    stages = ai_tree.fields.get("promotion_path")
    milestones = set()
    if isinstance(stages, List):
        for stg in stages.items:
            if isinstance(stg, Struct):
                ms = s(stg.fields.get("milestone"))
                if ms:
                    milestones.add(ms)
    for req_ms in ("v0.1", "v0.2", "v1.0"):
        if req_ms not in milestones:
            ctx.report.err("AI_PROMOTION", AI_CONTEXT, ai_tree, f"promotion_path missing milestone '{req_ms}'")

    # StrategicProfiles: bounded k <= 12 and promotion tier/group alignment
    profiles = ai_tree.fields.get("strategic_profiles")
    if isinstance(profiles, List):
        for prof in profiles.items:
            if not isinstance(prof, Struct):
                continue
            act = s(prof.fields.get("actor"))
            cap = i(prof.fields.get("relevant_actor_cap"))
            rel_list = prof.fields.get("relevant_actors")
            rel_count = len(rel_list.items) if isinstance(rel_list, List) else 0
            if cap is None or not (1 <= cap <= MAX_RELEVANT_ACTORS):
                ctx.report.err("AI_RELEVANT_ACTORS", AI_CONTEXT, prof, f"{act}: relevant_actor_cap={cap} must be in 1..{MAX_RELEVANT_ACTORS}")
            if rel_count == 0 or (cap is not None and rel_count > cap):
                ctx.report.err("AI_RELEVANT_ACTORS", AI_CONTEXT, prof, f"{act}: relevant_actors count {rel_count} outside 1..{cap}")
            if ctx.mode == "full" and act in node_entities:
                nf = node_entities[act].node.fields
                ntier = nf.get("promotion_tier").name if isinstance(nf.get("promotion_tier"), Ident) else None
                ptier = prof.fields.get("promotion_tier").name if isinstance(prof.fields.get("promotion_tier"), Ident) else None
                if ntier and ptier and ntier != ptier:
                    ctx.report.err("AI_PROMOTION", AI_CONTEXT, prof, f"{act}: StrategicProfile promotion_tier {ptier} != GraphNode {ntier}")
                if act.startswith("country:") and act != "country:MEX":
                    ngrp = s(nf.get("offmap_power_group"))
                    pgrp = s(prof.fields.get("offmap_power_group"))
                    if ngrp != pgrp:
                        ctx.report.err(
                            "AI_PROMOTION", AI_CONTEXT, prof,
                            f"{act}: StrategicProfile offmap_power_group {pgrp!r} != GraphNode {ngrp!r} ({node_entities[act].file}:{node_entities[act].node.line})",
                        )

    if ctx.mode == "full":
        ctx.graph_stats["ai_actors_checked"] = ai_total
        ctx.graph_stats["ai_actors_ready"] = ai_ok
