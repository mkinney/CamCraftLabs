"""Audit: checks a fact file must pass before anyone shares it.

Provenance: our own checks, from the CamCraftLabs AGENTS.md clean-room and private-data rules:
1. wording   - no run of 8 or more consecutive words from the cited page (or its neighbours);
2. cleanroom - no probing macro code and no behaviour of other vendors' CAM post processors;
3. private   - no e-mail addresses, home paths, private hosts or addresses, or key-like strings.
"""

from __future__ import annotations

import json
import os
import re
import unicodedata
from dataclasses import dataclass

from ncfacts_extract import adapter, intake

RUN = 8
TEXT_FIELDS = ("subject", "qualifier", "object", "note")

CLEANROOM = [
    (re.compile(r"\brenishaw\b|\binspection[ -]plus\b", re.I), "probing vendor macro package"),
    (re.compile(r"\bprob(?:e|ing)[ -]+macros?\b|\bmacro[ -]+prob(?:e|ing)\b", re.I), "probing macro"),
    (re.compile(r"\bG65\s*P0*9[0-9]{3}\b", re.I), "call to a vendor macro program number (O9000-O9999)"),
    (re.compile(r"\bautodesk\b|\bfusion[ _-]?360\b|\bhsm ?works\b|\binventor[ _-]?cam\b|\bfeature ?cam\b|"
                r"\bpower ?mill\b", re.I), "Autodesk CAM product"),
    (re.compile(r"\bmaster ?cam\b|\bsolid ?cam\b|\bgibbs ?cam\b|\bhyper ?mill\b|\besprit\b|\bnx ?cam\b", re.I),
     "other vendor's CAM product"),
    (re.compile(r"\.(?:cps|pst)\b", re.I), "CAM post-processor file"),
]

PRIVATE = [
    (re.compile(r"[\w.+-]+@[\w-]+\.[\w.-]+"), "e-mail address"),
    (re.compile(r"/Users/[^/\s\"]+|/home/[^/\s\"]+|[A-Za-z]:\\\\?Users\\\\?[^\\\s\"]+"), "home directory path"),
    (re.compile(r"\b(?:10\.\d{1,3}|192\.168|172\.(?:1[6-9]|2\d|3[01]))\.\d{1,3}\.\d{1,3}\b"), "private IP address"),
    (re.compile(r"\b[\w-]+\.(?:local|lan|internal|home\.arpa)\b", re.I), "private host name"),
    (re.compile(r"\bsk-[A-Za-z0-9_-]{16,}|\bgh[pousr]_[A-Za-z0-9]{20,}|\bgithub_pat_\w{20,}|\bAKIA[0-9A-Z]{16}\b|"
                r"\bxox[abprs]-[A-Za-z0-9-]{10,}|-----BEGIN [A-Z ]*PRIVATE KEY-----"), "key or token"),
]


@dataclass
class Finding:
    line: int
    check: str
    field: str
    detail: str

    def as_dict(self) -> dict:
        return {"line": self.line, "check": self.check, "field": self.field, "detail": self.detail}


# Characters PDF text holds where a fact has plain ASCII. NFKC already splits ligatures (U+FB01 -> "fi").
_FOLD = str.maketrans({"\u2018": "'", "\u2019": "'", "\u02bc": "'", "\u2032": "'", "\u201b": "'",
                       "\u2010": "-", "\u2011": "-"})
_INVISIBLE = re.compile("[\u00ad\u200b\u200c\u200d\u2060\ufeff]")  # soft hyphen, zero-width characters


def normalize(text: str) -> str:
    """Fold the text forms PDF extraction produces (ligatures, curly quotes, soft and line-break hyphens)."""
    text = unicodedata.normalize("NFKC", text).translate(_FOLD)
    text = re.sub("\u00ad\\s*\n\\s*", "", text)  # soft hyphen at a line end: one word
    text = _INVISIBLE.sub("", text)
    text = re.sub(r"(\w)-\s*\n\s*(\w)", r"\1\2", text)  # words hyphenated across a line break
    return text.casefold()


def words(text: str) -> list[str]:
    """Whole words in any script (letters and digits), so manuals in other languages form words too."""
    return re.findall(r"[^\W_]+(?:['.#][^\W_]+)*", normalize(text))


def runs(ws: list[str], n: int = RUN) -> set[tuple[str, ...]]:
    return {tuple(ws[i:i + n]) for i in range(len(ws) - n + 1)}


def copied_run(text: str, page_runs: set[tuple[str, ...]], n: int = RUN) -> str:
    """The start of the first n-word run of text that also occurs on the page, or ""."""
    ws = words(text)
    for i in range(len(ws) - n + 1):
        if tuple(ws[i:i + n]) in page_runs:
            return " ".join(ws[i:i + 3]) + " ..."  # only a hint: never print the copied run itself
    return ""


def key_values(env: dict | None = None) -> list[str]:
    """API keys set for ncfacts-extract backends: a fact file must never contain one."""
    env = os.environ if env is None else env
    return [v for k, v in env.items() if k.startswith("NCFACTS_EXTRACT_") and k.endswith("_API_KEY") and len(v) >= 8]


def scan_text(line: int, field: str, text: str, keys: list[str]) -> list[Finding]:
    out = [Finding(line, "cleanroom", field, why) for rx, why in CLEANROOM if rx.search(text)]
    out += [Finding(line, "private", field, why) for rx, why in PRIVATE if rx.search(text)]
    out += [Finding(line, "private", field, "a ncfacts-extract API key") for k in keys if k in text]
    return out


class PageRuns:
    """Word runs of each page of an intake folder, loaded on first use. Both the layout text and the
    reading-order text count, so a sentence that layout text cuts up across columns is still found."""

    def __init__(self, work: str):
        self.work, self.last = work, int(intake.load(work)["pages"])
        self._cache: dict[int, set] = {}

    def near(self, page: int) -> set[tuple[str, ...]]:
        got: set[tuple[str, ...]] = set()
        for p in (page - 1, page, page + 1):
            if 1 <= p <= self.last:
                if p not in self._cache:
                    self._cache[p] = (runs(words(intake.read_page(self.work, p)))
                                      | runs(words(intake.read_page(self.work, p, raw=True))))
                got |= self._cache[p]
        return got


def run(path: str, work: str | None = None, env: dict | None = None) -> tuple[list[Finding], dict, list]:
    """Audit one fact file. Returns (findings, stats, facts that passed every check)."""
    keys = key_values(env)
    pages = PageRuns(work) if work else None
    findings: list[Finding] = []
    passed = []
    n = 0
    with open(path, encoding="utf-8") as fh:
        for ln, raw in enumerate(fh, 1):
            if not raw.strip():
                continue
            n += 1
            mine = scan_text(ln, "(line)", raw, keys)  # provenance and extra fields too
            try:
                f = adapter.from_record(json.loads(raw))
            except ValueError as e:
                findings.append(Finding(ln, "format", "(line)", str(e)))
                continue
            if pages is not None:
                near = pages.near(f.page)
                for field in TEXT_FIELDS:
                    hint = copied_run(getattr(f, field), near)
                    if hint:
                        mine.append(Finding(ln, "wording", field, f"{RUN}+ words copied from the page: {hint}"))
            findings += mine
            if not mine:
                passed.append(f)
    stats = {"facts": n, "passed": len(passed), "findings": len(findings), "wording_checked": pages is not None}
    for c in ("wording", "cleanroom", "private", "format"):
        stats[c] = sum(1 for x in findings if x.check == c)
    return findings, stats, passed
