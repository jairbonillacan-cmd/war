"""Bilingual quality, ADR-014 English engineering standard, and projection realism linters."""
from __future__ import annotations

import io
import re
import tokenize

from lore_corpus import LORE, ROOT, s, strings_in, walk
from lore_spec import L10N_KEY_FIELDS
from ron_parser import Ident, Str, Struct

ES_STOP = {"el", "los", "las", "del", "que", "por", "para", "una", "con", "sus", "entre", "como"}
EN_FUNC = {
    "the", "and", "with", "which", "their", "from", "into", "between", "against", "while", "would",
    "should", "through", "without", "within", "because", "however", "despite", "although", "whereas",
    "therefore", "whether", "they", "them", "this", "that", "these", "those", "have", "been", "being", "were",
}
EN_DOMAIN = {
    "market", "markets", "policy", "policies", "power", "powers", "state", "states", "border", "borders",
    "trade", "energy", "security", "alliance", "reform", "military", "economic", "treaty", "sanctions",
    "supply", "oil", "corridor", "tariff", "tariffs", "debt", "investment", "exports", "imports",
    "shipping", "maritime", "diplomatic", "strategic", "foreign", "domestic", "coalition", "summit",
    "strike", "war", "peace", "empire", "colony", "independence", "sovereignty", "autonomy", "government",
    "parliament", "president", "minister", "army", "navy", "troops", "forces", "fleet", "railway", "steel",
    "factory", "budget", "growth", "inflation",
}
ES_MISSING_ACCENT = {
    "nacion", "politica", "politico", "economica", "economico", "region", "situacion", "decision", "mexico",
    "estrategica", "estrategico", "energia", "petroleo", "tecnologia", "revolucion", "constitucion", "republica",
    "atlantico", "pacifico", "democratica", "sovietica", "sovietico", "transicion", "produccion", "poblacion",
    "nucleo", "nuclearizacion", "articulo", "historico", "historica", "critico", "critica", "comision", "union",
    "pais", "paises", "ejercito", "tambien", "mas", "despues", "traves", "logistica", "diplomatica", "diplomatico",
}
SPANGLISH_RE = re.compile(
    r"\b("
    r"nearshoring|friendshoring|reshoring|offshoring|decoupling|de-risking|derisking|backstop|"
    r"chokepoints?|spillover|benchmark|lock-in|trade-?off|bypass|pipelines?|hubs?|supply chain|"
    r"think tank|soft power|hard power|proxy war|lawfare|briefing|flashpoints?|roadmap|"
    r"stakeholders?|feedback|compliance|upgrade|defaults?|bailouts?|hedging|lockdown|outsourcing|know-how"
    r")\b",
    re.I,
)
FILLER_RE = re.compile(
    r"\b("
    r"delve|delving|tapestry|testament to|game[- ]changer|paradigm shift|multifaceted|"
    r"ever[- ]evolving|holistic|synergy|unlocking the power|it is worth noting|"
    r"needless to say|in today's world|in the realm of|a beacon of|seamlessly|seamless"
    r")\b",
    re.I,
)
SCIFI_RE = re.compile(
    r"\b("
    r"aliens?|extraterrestrials?|extraterrestres?|warp drive|hyperdrive|hiperimpulsor|"
    r"teleport(?:ation|ing)?|teletransport\w*|lightsabers?|sable de luz|cyborg overlords?|"
    r"galactic empires?|imperio gal[aá]ctico|faster-than-light|starships?|nave interestelar|"
    r"time travel|viaje en el tiempo|space marines?"
    r")\b",
    re.I,
)
COMMENT_RE = re.compile(r"//[^\n]*|/\*[\s\S]*?\*/")
L10N_SUFFIXES = tuple("_" + x for x in L10N_KEY_FIELDS)


def words_in(text: str) -> set[str]:
    return set(re.findall(r"[a-záéíóúñü]+", text.lower()))


def spanish_score(text: str) -> int:
    return len(words_in(text) & ES_STOP) + (3 if "¿" in text or "¡" in text else 0)


def _is_proper_noun_or_acronym(text: str) -> bool:
    tokens = [t.strip(".,;:()\"'-") for t in text.split() if t.strip(".,;:()\"'-")]
    if not tokens:
        return True
    cap_or_acr = sum(1 for t in tokens if t[0].isupper() or t.isupper() or t.isdigit())
    return cap_or_acr / len(tokens) >= 0.75


def check_es_quality(ctx, defs: dict) -> None:
    """Lint Spanish localization for English leakage, Spanglish, untranslated strings, and diacritics."""
    rep = ctx.report
    for key, locs in defs["es"].items():
        if key not in defs["en"]:
            continue
        rel, _k, v = locs[0]
        en_rel, _ek, ev = defs["en"][key][0]
        if not isinstance(v, Str) or not isinstance(ev, Str):
            continue
        es_txt, en_txt = v.value, ev.value
        es_words = words_in(es_txt)

        if es_txt.strip() == en_txt.strip() and len(es_txt.split()) > 3 and not _is_proper_noun_or_acronym(es_txt):
            rep.warn("L10N_QUALITY", rel, v, f"es text for '{key}' is identical to en (>3 words, untranslated)")
        else:
            ascii_words = set(re.findall(r"\b[a-z]+\b", es_txt.lower()))
            func_hits = sorted(ascii_words & EN_FUNC)
            # Ignore capitalized proper nouns (e.g. "Royal Navy", "Anglo-Persian Oil Company") for domain terms.
            lower_ascii = set(re.findall(r"\b[a-z]+\b", es_txt))
            dom_hits = sorted(lower_ascii & EN_DOMAIN)
            if func_hits:
                rep.warn("L10N_ENGLISH_LEAK", rel, v, f"es text for '{key}' contains English function word(s): {', '.join(func_hits)}")
            elif len(dom_hits) >= 2:
                rep.warn("L10N_ENGLISH_LEAK", rel, v, f"es text for '{key}' contains untranslated English term(s): {', '.join(dom_hits)}")

        spanglish = sorted({m.group(0).lower() for m in SPANGLISH_RE.finditer(es_txt)})
        if spanglish:
            rep.warn("L10N_SPANGLISH", rel, v, f"es text for '{key}' uses anglicism/Spanglish ({', '.join(spanglish)})")

        bad_acc = sorted(es_words & ES_MISSING_ACCENT)
        if bad_acc:
            rep.warn("L10N_QUALITY", rel, v, f"es text for '{key}' lacks Spanish diacritics: {', '.join(bad_acc)}")
        if "?" in es_txt and "¿" not in es_txt:
            rep.warn("L10N_QUALITY", rel, v, f"es text for '{key}' has '?' without opening '¿'")
        if "!" in es_txt and "¡" not in es_txt:
            rep.warn("L10N_QUALITY", rel, v, f"es text for '{key}' has '!' without opening '¡'")

        if spanish_score(en_txt) >= 3:
            rep.warn("L10N_QUALITY", en_rel, ev, f"en text for '{key}' looks Spanish")


def _lint_eng_line(rep, rel: str, line_no: int, text: str, label: str) -> None:
    if spanish_score(text) >= 3:
        rep.warn("ENGLISH_STANDARD", rel, (line_no, 1), f"{label} looks Spanish; engineering text must be English (ADR-014)")
    hits = sorted({m.group(0).lower() for m in FILLER_RE.finditer(text)})
    if hits:
        rep.warn("ADR014_FILLER", rel, (line_no, 1), f"{label} contains AI filler buzzword(s): {', '.join(hits)}")


def _strip_ron_strings(src: str) -> str:
    """Replace string literals with spaces (preserving newlines) so comment scanning ignores strings."""
    out, i, n = [], 0, len(src)
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            end = n if j < 0 else j
            out.append(src[i:end])
            i = end
        elif src.startswith("/*", i):
            j = src.find("*/", i + 2)
            end = n if j < 0 else j + 2
            out.append(src[i:end])
            i = end
        elif c == '"':
            out.append(" ")
            i += 1
            while i < n:
                if src[i] == "\\" and i + 1 < n:
                    out.append("\n" if src[i + 1] == "\n" else "  ")
                    i += 2
                elif src[i] == '"':
                    out.append(" ")
                    i += 1
                    break
                else:
                    out.append("\n" if src[i] == "\n" else " ")
                    i += 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def check_english_standard(ctx) -> None:
    """Enforce ADR-014 English engineering standard on docs, validator code, RON comments, and notes."""
    rep = ctx.report
    if ctx.mode == "full":
        docs_dir = ROOT / "docs" / "history"
        if docs_dir.exists():
            for p in sorted(docs_dir.glob("*.md")):
                rel = f"docs/history/{p.name}"
                for ln, text in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
                    _lint_eng_line(rep, rel, ln, text, "doc line")

        val_dir = ROOT / "tools" / "lore-validator"
        for p in sorted(val_dir.glob("*.py")):
            rel = f"tools/lore-validator/{p.name}"
            src = p.read_text(encoding="utf-8")
            try:
                toks = list(tokenize.generate_tokens(io.StringIO(src).readline))
            except tokenize.TokenError:
                continue
            prev_type = tokenize.INDENT
            for tok in toks:
                if tok.type == tokenize.COMMENT:
                    _lint_eng_line(rep, rel, tok.start[0], tok.string, "python comment")
                elif tok.type == tokenize.STRING and prev_type in (tokenize.INDENT, tokenize.NEWLINE, tokenize.ENCODING, tokenize.NL):
                    if tok.string.startswith(('"""', "'''")):
                        _lint_eng_line(rep, rel, tok.start[0], tok.string, "python docstring")
                if tok.type not in (tokenize.NL, tokenize.COMMENT, tokenize.ENCODING):
                    prev_type = tok.type

    # RON comments across all scoped files (including localization file headers/comments)
    ron_files = [f for f in ctx.corpus.trees if ctx.in_scope(f)]
    for rel in ron_files:
        src = (LORE / rel).read_text(encoding="utf-8")
        cleaned = _strip_ron_strings(src)
        for m in COMMENT_RE.finditer(cleaned):
            ln = cleaned.count("\n", 0, m.start()) + 1
            _lint_eng_line(rep, rel, ln, m.group(0), "RON comment")

    # verification_note and notes fields across scoped data files
    for rel in ctx.scoped_files():
        for node, _ in walk(ctx.corpus.trees[rel]):
            if not isinstance(node, Struct):
                continue
            eid = s(node.fields.get("id")) or node.name or "struct"
            for fname in ("verification_note", "notes"):
                val = node.fields.get(fname)
                txt = s(val)
                if txt:
                    _lint_eng_line(rep, rel, val.line, txt, f"{eid}.{fname}")


def check_projection_realism(ctx, defs: dict) -> None:
    """Gate 3.2: reject cheesy sci-fi tropes on Projected / near_future / endless_horizon content."""
    rep = ctx.report
    checked_keys: set[str] = set()
    for e in ctx.corpus.entities:
        if not ctx.in_scope(e.file):
            continue
        f = e.node.fields
        st = f.get("historical_status").name if isinstance(f.get("historical_status"), Ident) else None
        ek = s(f.get("era_key"))
        eks = {x.value for x in strings_in(f.get("era_keys"))}
        is_proj = st == "Projected" or ek in ("near_future", "endless_horizon") or bool(eks & {"near_future", "endless_horizon"})
        if not is_proj:
            continue
        eid = s(f.get("id")) or e.type
        note = f.get("verification_note")
        if s(note):
            hits = sorted({m.group(0).lower() for m in SCIFI_RE.finditer(s(note))})
            if hits:
                rep.err("PROJECTION_SCIFI", e.file, note, f"{eid}: Projected verification_note contains sci-fi trope(s): {', '.join(hits)}")
        for fname, val in f.items():
            if fname in L10N_KEY_FIELDS or fname.endswith(L10N_SUFFIXES):
                for key_node in strings_in(val):
                    checked_keys.add(key_node.value)
    for key in sorted(checked_keys):
        for lang in ("en", "es"):
            for rel, _k, v in defs[lang].get(key, []):
                if isinstance(v, Str):
                    hits = sorted({m.group(0).lower() for m in SCIFI_RE.finditer(v.value)})
                    if hits:
                        rep.err("PROJECTION_SCIFI", rel, v, f"Projected {lang} copy '{key}' contains sci-fi trope(s): {', '.join(hits)}")
