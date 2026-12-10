"""Draft formula records: the fields of data/formulas/formulas.jsonl, the PDF page, our own notation.

Provenance: our own checks. The record fields follow data/formulas/formulas.jsonl (CamCraftLabs#20);
the notation is the one those five hand-written records use (ASCII operators + - * / ^, named
functions, `;` between two relations). The page-text guard reuses the 8-word-run test of
ncfacts-extract's audit (CamCraftLabs#6), so a draft never holds page text.
"""

from __future__ import annotations

import re

import formulas_extract  # noqa: F401  (finds the sibling ncfacts_extract in a checkout)
from ncfacts_extract import audit

FUNCTIONS = frozenset({"sqrt", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "exp", "ln", "log",
                       "log10", "abs", "min", "max"})
CONSTANTS = frozenset({"pi"})
MAX_NAME_WORDS = 20
MAX_TEXT_WORDS = 40  # valid and each property: short, in our own words
MAX_UNIT_WORDS = 3  # a unit is a symbol such as mm, rev/min or 1, never a sentence
ID = re.compile(r"[a-z0-9][a-z0-9-]*")
SYM = re.compile(r"[A-Za-z][A-Za-z0-9_]*")
_TOKEN = re.compile(r"\s*(?:(\d+(?:\.\d+)?)|([A-Za-z_][A-Za-z0-9_]*)|([-+*/^(),=;]))")
CLOSED_NOTE = "not open access; citation only"
# The fields a model writes (and a verifier may fix); source, camcraft and the provenance block are ours.
CORE_FIELDS = ("id", "name", "relation", "inverse", "variables", "valid", "properties")


def notation_errors(expr: str, syms: set[str]) -> list[str]:
    """Why expr is not a relation in our own notation; [] when it is.

    Our notation: numbers, the declared variable symbols, the functions in FUNCTIONS, pi, the operators
    + - * / ^ and parentheses; each `;`-separated part is one equation with one `=`. LaTeX, Unicode
    maths symbols and undeclared names are refused."""
    if not expr.strip():
        return ["empty relation"]
    errs: list[str] = []
    pos, depth = 0, 0
    names: list[str] = []
    while pos < len(expr):
        if expr[pos:].strip() == "":
            break
        m = _TOKEN.match(expr, pos)
        if not m:
            return [f"character {expr[pos:].lstrip()[0]!r} is not in our notation"]
        pos = m.end()
        name, op = m.group(2), m.group(3)
        if name:
            names.append(name)
        elif op == "(":
            depth += 1
        elif op == ")":
            depth -= 1
            if depth < 0:
                return ["unbalanced parentheses"]
    if depth:
        errs.append("unbalanced parentheses")
    for part in expr.split(";"):
        if part.count("=") != 1:
            errs.append(f"each part needs exactly one '=': {part.strip()!r}")
    for n in names:
        if n not in syms and n not in FUNCTIONS and n not in CONSTANTS:
            errs.append(f"name {n!r} is neither a declared variable nor a known function")
    return errs


def _words(s: str) -> int:
    return len(s.split())


def _text(v) -> str:
    return v.strip() if isinstance(v, str) else ""


def from_model(item, page_runs: set, keys: list[str]) -> tuple[dict | None, str]:
    """One model item -> (core record fields, "") or (None, reason). Only known fields are kept, so
    nothing else the model sent (a quote, a page excerpt) reaches the draft."""
    if not isinstance(item, dict):
        return None, "item is not an object"
    fid, name, rel = _text(item.get("id")), _text(item.get("name")), _text(item.get("relation"))
    inv, valid = _text(item.get("inverse")), _text(item.get("valid"))
    if not ID.fullmatch(fid):
        return None, "id must be lower-case letters, digits and '-'"
    if not name or _words(name) > MAX_NAME_WORDS:
        return None, f"name empty or longer than {MAX_NAME_WORDS} words"
    if not valid or _words(valid) > MAX_TEXT_WORDS:
        return None, f"valid empty or longer than {MAX_TEXT_WORDS} words"
    props = item.get("properties", [])
    if not isinstance(props, list) or not all(isinstance(p, str) and p.strip() for p in props):
        return None, "properties must be a list of strings"
    props = [p.strip() for p in props]
    if any(_words(p) > MAX_TEXT_WORDS for p in props):
        return None, f"a property is longer than {MAX_TEXT_WORDS} words"
    raw_vars = item.get("variables")
    if not isinstance(raw_vars, list) or not raw_vars:
        return None, "variables missing"
    variables = []
    for v in raw_vars:
        if not isinstance(v, dict):
            return None, "a variable is not an object"
        sym, meaning, unit = _text(v.get("sym")), _text(v.get("meaning")), _text(v.get("unit"))
        if not SYM.fullmatch(sym) or not meaning or not unit or _words(meaning) > MAX_NAME_WORDS:
            return None, "each variable needs sym, meaning and unit"
        if _words(unit) > MAX_UNIT_WORDS:
            return None, f"unit longer than {MAX_UNIT_WORDS} words"
        variables.append({"sym": sym, "meaning": meaning, "unit": unit})
    syms = {v["sym"] for v in variables}
    if len(syms) != len(variables):
        return None, "a variable symbol is declared twice"
    for label, expr in (("relation", rel), ("inverse", inv)):
        if label == "inverse" and not inv:
            continue
        errs = notation_errors(expr, syms)
        if errs:
            return None, f"{label} is not in our notation: {errs[0]}"
    used = set(SYM.findall(rel + " " + inv))
    unused = sorted(syms - used)
    if unused:
        return None, f"variable {unused[0]!r} is not in the relation"
    rec = {"id": fid, "name": name, "relation": rel}
    if inv:
        rec["inverse"] = inv
    rec |= {"variables": variables, "valid": valid, "properties": props}
    # Every string that is kept, so no field can carry page text. audit.words splits on '-' and '_',
    # so an id or a symbol that spells out page words is caught as well.
    texts = [fid, name, rel, inv, valid, *props, *(s for v in variables for s in v.values())]
    for t in texts:
        if audit.copied_run(t, page_runs):
            return None, f"copies {audit.RUN}+ words from the page"
        if audit.scan_text(0, "", t, keys):
            return None, "clean-room or private-data finding"
    return rec, ""


def source(page: int, ref: str, citation: str, isbn: str) -> dict:
    """The source block of a record, shaped like the records in formulas.jsonl."""
    if ref:
        return {"ref": ref, "pdf_page": str(page), "open_access": True}
    src: dict = {"ref": None, "citation": citation}
    if isbn:
        src["isbn"] = isbn
    return src | {"pdf_page": str(page), "open_access": False, "note": CLOSED_NOTE}


def record(core: dict, page: int, ref: str, citation: str, isbn: str, extractor: str, date: str) -> dict:
    """A draft record. `draft` marks it unchecked: a person removes it after checking the page."""
    return core | {"source": source(page, ref, citation, isbn), "camcraft": [],
                   "draft": {"extractor": extractor, "date": date, "verified": "no"}}
