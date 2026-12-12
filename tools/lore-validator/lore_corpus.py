"""Corpus loading, entity indexing, and the error report for validate_lore.py."""
from __future__ import annotations

import json
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

from lore_spec import FIELD_TO_TYPE, ALL_SHARDS, shard_files
from ron_parser import Int, List, Map, Node, Str, Struct, Tuple, children, parse_ron, unwrap_option

ROOT = Path(__file__).resolve().parents[2]
LORE = ROOT / "data" / "lore"
REGISTRY_PATH = Path(__file__).resolve().parent / "world_countries_registry.json"
NO_INFERENCE_FILES = {"schema_manifest.ron", "graph/ai_strategic_context.ron", "eras/eras_extended.ron"}


@dataclass
class Finding:
    level: str  # error | warning | info
    check: str
    file: str
    line: int
    col: int
    msg: str

    def render(self) -> str:
        loc = (self.file or "<global>") + (f":{self.line}:{self.col}" if self.line else "")
        return f"{loc}: [{self.check}] {self.msg}"


@dataclass
class Report:
    findings: list = field(default_factory=list)
    scope: set | None = None  # None = report every file; else only these rel paths (+ global "")
    _seen: set = field(default_factory=set)

    def add(self, level: str, check: str, file: str, at, msg: str) -> None:
        global_like = not file or file.startswith(("docs/", "tools/", "data/", "<"))
        if self.scope is not None and not global_like and file not in self.scope:
            return
        if not global_like:
            file = "data/lore/" + file
        if isinstance(at, Node):
            line, col = at.line, at.col
        elif isinstance(at, tuple):
            line, col = at
        else:
            line, col = 0, 0
        key = (level, check, file, line, col, msg)
        if key in self._seen:
            return
        self._seen.add(key)
        self.findings.append(Finding(level, check, file, line, col, msg))

    def err(self, check, file, at, msg):
        self.add("error", check, file, at, msg)

    def warn(self, check, file, at, msg):
        self.add("warning", check, file, at, msg)

    def info(self, check, file, at, msg):
        self.add("info", check, file, at, msg)

    def by_level(self, level: str) -> list:
        return [f for f in self.findings if f.level == level]


@dataclass
class Entity:
    type: str
    node: Struct
    file: str
    parent_field: str | None


def rel_lore(path: Path) -> str:
    return path.relative_to(LORE).as_posix()


def shard_of(rel: str) -> str | None:
    for shard in ALL_SHARDS:
        if rel in shard_files(shard):
            return shard
    return None


def load_registry() -> dict:
    return json.loads(REGISTRY_PATH.read_text(encoding="utf-8"))


def s(node: Node | None) -> str | None:
    """String value of Str / Some(Str), else None."""
    node = unwrap_option(node)
    return node.value if isinstance(node, Str) else None


def i(node: Node | None) -> int | None:
    node = unwrap_option(node)
    return node.value if isinstance(node, Int) else None


def strings_in(node: Node | None) -> list[Str]:
    """Str nodes directly in a value: Str, Some(Str), [Str, ...]."""
    node = unwrap_option(node)
    if isinstance(node, Str):
        return [node]
    if isinstance(node, List):
        return [x for item in node.items for x in strings_in(item)]
    return []


def ints_in(node: Node | None) -> list[Int]:
    node = unwrap_option(node)
    if isinstance(node, Int):
        return [node]
    if isinstance(node, (List, Tuple)):
        return [x for item in node.items for x in ints_in(item)]
    if isinstance(node, Map):
        return [x for _, v in node.pairs for x in ints_in(v)]
    return []


def walk(node: Node, parent_field: str | None = None):
    """Yield (node, parent_field) for every node in the tree."""
    yield node, parent_field
    for fname, child in children(node):
        yield from walk(child, fname if fname is not None else parent_field)


class Corpus:
    def __init__(self, report: Report):
        self.report = report
        self.trees: dict[str, Node] = {}
        self.data_files: list[str] = []
        self.l10n_files: dict[str, list[str]] = {"en": [], "es": []}
        self.entities: list[Entity] = []
        self.load()

    def load(self) -> None:
        if not LORE.exists():
            self.report.err("STRUCTURE", "", None, "data/lore/ does not exist")
            return
        for path in sorted(LORE.rglob("*")):
            if path.is_dir():
                continue
            rel = rel_lore(path)
            if path.suffix != ".ron":
                self.report.warn("STRUCTURE", rel, None, "non-.ron file under data/lore/")
                continue
            try:
                src = path.read_text(encoding="utf-8")
            except UnicodeDecodeError as exc:
                self.report.err("SYNTAX", rel, None, f"file is not valid UTF-8: {exc}")
                continue
            if "\t" in src:
                self.report.warn("STYLE", rel, None, "tab characters found; use spaces")
            tree, errs = parse_ron(src)
            for e in errs:
                self.report.err("FLOAT" if "floating-point" in e.msg else "SYNTAX", rel, (e.line, e.col), e.msg)
            if tree is None:
                continue
            self.trees[rel] = tree
            parts = rel.split("/")
            if parts[0] == "localization":
                if len(parts) == 3 and parts[1] in ("en", "es"):
                    self.l10n_files[parts[1]].append(rel)
                else:
                    self.report.err("L10N", rel, None, "localization files must live in localization/en/ or localization/es/")
            else:
                self.data_files.append(rel)
        for rel in self.data_files:
            infer = rel not in NO_INFERENCE_FILES
            for node, pf in walk(self.trees[rel]):
                if isinstance(node, Struct):
                    t = node.name or (FIELD_TO_TYPE.get(pf) if infer else None)
                    if t:
                        self.entities.append(Entity(t, node, rel, pf))

    def of_type(self, t: str, files: set | None = None) -> list[Entity]:
        return [e for e in self.entities if e.type == t and (files is None or e.file in files)]


def git_porcelain() -> tuple[list[str] | None, str]:
    try:
        out = subprocess.run(
            ["git", "-C", str(ROOT), "status", "--porcelain", "-uall"],
            capture_output=True, text=True, encoding="utf-8", timeout=60,
        )
    except (OSError, subprocess.SubprocessError) as exc:
        return None, str(exc)
    if out.returncode != 0:
        return None, out.stderr.strip()
    return [ln for ln in out.stdout.splitlines() if ln.strip()], ""
