"""Strict zero-dependency RON tokenizer and recursive-descent parser.

Rejects floating-point literals, NaN/inf identifiers, numeric suffixes, duplicate
struct fields, and duplicate map keys. Every value node carries (line, col).
"""
from __future__ import annotations

from dataclasses import dataclass, field

FLOAT_IDENTS = {"inf", "nan", "infinity"}


class RonError(Exception):
    def __init__(self, line: int, col: int, msg: str):
        super().__init__(f"{line}:{col}: {msg}")
        self.line, self.col, self.msg = line, col, msg


@dataclass
class Node:
    line: int; col: int
@dataclass
class Str(Node):
    value: str = ""
@dataclass
class Int(Node):
    value: int = 0
@dataclass
class Float(Node):
    text: str = ""
@dataclass
class Bool(Node):
    value: bool = False
@dataclass
class Char(Node):
    value: str = ""
@dataclass
class Ident(Node):
    name: str = ""
@dataclass
class List(Node):
    items: list = field(default_factory=list)
@dataclass
class Map(Node):
    pairs: list = field(default_factory=list)
@dataclass
class Struct(Node):
    name: str | None = None; fields: dict = field(default_factory=dict)
@dataclass
class Tuple(Node):
    name: str | None = None; items: list = field(default_factory=list)
@dataclass
class Tok:
    kind: str; val: object; line: int; col: int


def _map_key(n: Node):
    """Canonical hashable key for duplicate map key detection."""
    if isinstance(n, (Str, Int, Bool, Char)):
        return (type(n).__name__, n.value)
    if isinstance(n, Ident):
        return ("Ident", n.name)
    if isinstance(n, Float):
        return ("Float", n.text)
    if isinstance(n, List):
        return ("List", tuple(_map_key(x) for x in n.items))
    if isinstance(n, Tuple):
        return ("Tuple", n.name, tuple(_map_key(x) for x in n.items))
    if isinstance(n, Struct):
        return ("Struct", n.name, tuple((k, _map_key(v)) for k, v in sorted(n.fields.items())))
    if isinstance(n, Map):
        return ("Map", tuple((_map_key(k), _map_key(v)) for k, v in n.pairs))
    return ("Node", id(n))


def _key_label(n: Node) -> str:
    if isinstance(n, Str):
        return repr(n.value)
    if isinstance(n, (Int, Bool, Char)):
        return str(n.value)
    return n.name if isinstance(n, Ident) else type(n).__name__


PUNCT = set("()[]{}:,#!")
ESCAPES = {"n": "\n", "t": "\t", "r": "\r", "0": "\0", "\\": "\\", '"': '"', "'": "'"}


def tokenize(src: str) -> list[Tok]:
    toks: list[Tok] = []
    i, line, col, n = 0, 1, 1, len(src)

    def adv(k: int = 1) -> None:
        nonlocal i, line, col
        for _ in range(k):
            if i < n and src[i] == "\n":
                line, col = line + 1, 1
            else:
                col += 1
            i += 1

    if src.startswith("\ufeff"):
        adv()
    while i < n:
        c = src[i]
        if c in " \t\r\n":
            adv()
            continue
        if src.startswith("//", i):
            while i < n and src[i] != "\n":
                adv()
            continue
        if src.startswith("/*", i):
            sl, sc, depth = line, col, 0
            while i < n:
                if src.startswith("/*", i):
                    depth += 1
                    adv(2)
                elif src.startswith("*/", i):
                    depth -= 1
                    adv(2)
                    if depth == 0:
                        break
                else:
                    adv()
            if depth != 0:
                raise RonError(sl, sc, "unterminated block comment")
            continue
        sl, sc = line, col
        if c in PUNCT:
            toks.append(Tok("punct", c, sl, sc))
            adv()
            continue
        if c == "r" and i + 1 < n and src[i + 1] in '#"':
            j = i + 1
            hashes = 0
            while j < n and src[j] == "#":
                hashes += 1
                j += 1
            if j < n and src[j] == '"':
                close = '"' + "#" * hashes
                end = src.find(close, j + 1)
                if end < 0:
                    raise RonError(sl, sc, "unterminated raw string")
                val = src[j + 1:end]
                adv(end + len(close) - i)
                toks.append(Tok("str", val, sl, sc))
                continue
        if c == '"' or (c == "b" and i + 1 < n and src[i + 1] == '"'):
            if c == "b":
                adv()
            adv()
            buf = []
            while True:
                if i >= n:
                    raise RonError(sl, sc, "unterminated string")
                ch = src[i]
                if ch == '"':
                    adv()
                    break
                if ch == "\\":
                    adv()
                    if i >= n:
                        raise RonError(sl, sc, "unterminated escape")
                    e = src[i]
                    if e in ESCAPES:
                        buf.append(ESCAPES[e])
                        adv()
                    elif e == "u" and i + 1 < n and src[i + 1] == "{":
                        end = src.find("}", i)
                        if end < 0:
                            raise RonError(line, col, "bad unicode escape")
                        try:
                            buf.append(chr(int(src[i + 2:end], 16)))
                        except (ValueError, OverflowError):
                            raise RonError(line, col, f"invalid unicode escape '{src[i:end + 1]}'")
                        adv(end + 1 - i)
                    elif e == "\n":
                        adv()
                        while i < n and src[i] in " \t\r\n":
                            adv()
                    else:
                        raise RonError(line, col, f"invalid escape '\\{e}'")
                    continue
                buf.append(ch)
                adv()
            toks.append(Tok("str", "".join(buf), sl, sc))
            continue
        if c == "'":
            j = i + 1
            if j < n and src[j] == "\\":
                j += 2
            elif j < n:
                j += 1
            if j >= n or src[j] != "'":
                raise RonError(sl, sc, "unterminated or invalid char literal")
            toks.append(Tok("char", src[i + 1:j], sl, sc))
            adv(j + 1 - i)
            continue
        if c in "+-" and i + 1 < n and (src[i + 1].isalpha() or src[i + 1] == "_"):
            j = i + 1
            while j < n and (src[j].isalnum() or src[j] == "_"):
                j += 1
            word = src[i + 1:j]
            if word.lower() in FLOAT_IDENTS:
                toks.append(Tok("float", src[i:j], sl, sc))
                adv(j - i)
                continue
            raise RonError(sl, sc, f"unexpected character {c!r}")
        if c.isdigit() or (c in "+-." and i + 1 < n and src[i + 1].isdigit()):
            j = i
            if src[j] in "+-":
                j += 1
            is_float = False
            if src.startswith(("0x", "0b", "0o"), j):
                base = {"x": 16, "b": 2, "o": 8}[src[j + 1]]
                j += 2
                k = j
                while k < n and (src[k].isalnum() or src[k] == "_"):
                    k += 1
                text = src[i:k]
                try:
                    val = int(text.replace("_", ""), 0) if base else 0
                except ValueError:
                    raise RonError(sl, sc, f"invalid integer literal '{text}'")
                adv(k - i)
                toks.append(Tok("int", val, sl, sc))
                continue
            while j < n and (src[j].isdigit() or src[j] == "_"):
                j += 1
            if j < n and src[j] == "." and not (j + 1 < n and src[j + 1] == "."):
                is_float = True
                j += 1
                while j < n and (src[j].isdigit() or src[j] == "_"):
                    j += 1
            if j < n and src[j] in "eE":
                is_float = True
                j += 1
                if j < n and src[j] in "+-":
                    j += 1
                exp_start = j
                while j < n and src[j].isdigit():
                    j += 1
                if j == exp_start:
                    raise RonError(sl, sc, f"incomplete exponent in '{src[i:j]}'")
            k = j
            while k < n and (src[k].isalnum() or src[k] == "_"):
                k += 1
            text = src[i:k]
            adv(k - i)
            if k != j:
                raise RonError(sl, sc, f"numeric suffix not allowed in '{text}'")
            if is_float:
                toks.append(Tok("float", text, sl, sc))
            else:
                toks.append(Tok("int", int(text.replace("_", "")), sl, sc))
            continue
        if c.isalpha() or c == "_":
            j = i
            while j < n and (src[j].isalnum() or src[j] == "_"):
                j += 1
            toks.append(Tok("id", src[i:j], sl, sc))
            adv(j - i)
            continue
        raise RonError(sl, sc, f"unexpected character {c!r}")
    toks.append(Tok("eof", None, line, col))
    return toks


class Parser:
    def __init__(self, toks: list[Tok]):
        self.t, self.p = toks, 0
        self.soft_errors: list[RonError] = []  # floats etc.; parsing continues

    def peek(self, k: int = 0) -> Tok:
        return self.t[min(self.p + k, len(self.t) - 1)]

    def next(self) -> Tok:
        tok = self.t[self.p]
        if self.p < len(self.t) - 1:
            self.p += 1
        return tok

    def expect(self, val: str) -> Tok:
        tok = self.next()
        if tok.kind != "punct" or tok.val != val:
            got = tok.val if tok.kind != "eof" else "end of file"
            raise RonError(tok.line, tok.col, f"expected '{val}', found {got!r}")
        return tok

    def is_p(self, val: str, k: int = 0) -> bool:
        tok = self.peek(k)
        return tok.kind == "punct" and tok.val == val

    def parse_document(self) -> Node:
        while self.is_p("#"):  # #![enable(...)] attributes
            self.next()
            if self.is_p("!"):
                self.next()
            self.expect("[")
            depth = 1
            while depth:
                tok = self.next()
                if tok.kind == "eof":
                    raise RonError(tok.line, tok.col, "unterminated attribute")
                if tok.kind == "punct" and tok.val == "[":
                    depth += 1
                elif tok.kind == "punct" and tok.val == "]":
                    depth -= 1
        val = self.parse_value()
        tok = self.peek()
        if tok.kind != "eof":
            raise RonError(tok.line, tok.col, f"trailing content after top-level value: {tok.val!r}")
        return val

    def parse_value(self) -> Node:
        tok = self.peek()
        if tok.kind == "str":
            self.next()
            return Str(tok.line, tok.col, tok.val)
        if tok.kind == "int":
            self.next()
            return Int(tok.line, tok.col, tok.val)
        if tok.kind == "float":
            self.next()
            self.soft_errors.append(RonError(tok.line, tok.col, f"floating-point literal '{tok.val}' forbidden (use integer bp)"))
            return Float(tok.line, tok.col, tok.val)
        if tok.kind == "char":
            self.next()
            return Char(tok.line, tok.col, tok.val)
        if tok.kind == "punct":
            if tok.val == "[":
                return self.parse_list()
            if tok.val == "{":
                return self.parse_map()
            if tok.val == "(":
                return self.parse_paren(None, tok)
            raise RonError(tok.line, tok.col, f"unexpected {tok.val!r}")
        if tok.kind == "id":
            self.next()
            if tok.val in ("true", "false"):
                return Bool(tok.line, tok.col, tok.val == "true")
            if tok.val.lower() in FLOAT_IDENTS:
                self.soft_errors.append(RonError(tok.line, tok.col, f"floating-point identifier '{tok.val}' forbidden"))
            if self.is_p("("):
                return self.parse_paren(tok.val, tok)
            return Ident(tok.line, tok.col, tok.val)
        raise RonError(tok.line, tok.col, "unexpected end of file")

    def parse_list(self) -> List:
        start = self.expect("[")
        items = []
        while not self.is_p("]"):
            items.append(self.parse_value())
            if not self.is_p("]"):
                self.expect(",")
        self.expect("]")
        return List(start.line, start.col, items)

    def parse_map(self) -> Map:
        start = self.expect("{")
        pairs, seen = [], {}
        while not self.is_p("}"):
            k = self.parse_value()
            self.expect(":")
            v = self.parse_value()
            mk = _map_key(k)
            if mk in seen:
                raise RonError(k.line, k.col, f"duplicate map key {_key_label(k)} (first at line {seen[mk]})")
            seen[mk] = k.line
            pairs.append((k, v))
            if not self.is_p("}"):
                self.expect(",")
        self.expect("}")
        return Map(start.line, start.col, pairs)

    def parse_paren(self, name: str | None, at: Tok) -> Node:
        self.expect("(")
        if self.is_p(")"):
            self.next()
            return Struct(at.line, at.col, name, {})
        if self.peek().kind == "id" and self.is_p(":", 1):
            fields: dict = {}
            while not self.is_p(")"):
                ftok = self.next()
                if ftok.kind != "id":
                    raise RonError(ftok.line, ftok.col, f"expected field name, found {ftok.val!r}")
                self.expect(":")
                val = self.parse_value()
                if ftok.val in fields:
                    raise RonError(ftok.line, ftok.col, f"duplicate field '{ftok.val}'")
                fields[ftok.val] = val
                if not self.is_p(")"):
                    self.expect(",")
            self.expect(")")
            return Struct(at.line, at.col, name, fields)
        items = []
        while not self.is_p(")"):
            items.append(self.parse_value())
            if not self.is_p(")"):
                self.expect(",")
        self.expect(")")
        return Tuple(at.line, at.col, name, items)


def parse_ron(src: str) -> tuple[Node | None, list[RonError]]:
    """Return (tree or None, errors). Hard syntax errors yield tree=None."""
    try:
        parser = Parser(tokenize(src))
        tree = parser.parse_document()
        return tree, parser.soft_errors
    except RonError as exc:
        return None, [exc]


def unwrap_option(node: Node | None) -> Node | None:
    """Some(x) -> x, None -> None, plain value -> value."""
    if isinstance(node, Ident) and node.name == "None":
        return None
    if isinstance(node, Tuple) and node.name == "Some" and len(node.items) == 1:
        return node.items[0]
    return node


def children(node: Node):
    """Yield (field_name_or_None, child) pairs."""
    if isinstance(node, Struct):
        yield from node.fields.items()
    elif isinstance(node, (List, Tuple)):
        for item in node.items:
            yield None, item
    elif isinstance(node, Map):
        for k, v in node.pairs:
            yield None, k
            yield None, v
