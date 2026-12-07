"""The ONE place that knows the on-disk fact records: Fact <-> JSONL lines.

Two records live here:

- ncfacts v0, the shareable record: one line per fact with exactly the fields of
  `schema/ncfacts-v0.schema.json` (CamCraftLabs#2, docs/ncfacts.md). It loads in
  `crates/ncfacts`, merges with `data/ncfacts`, and holds verified facts only.
- a draft, the local working record between `extract` and `verify`: it keeps the
  unverified facts, the verifier and the verify extras. A draft never leaves the
  computer and is never committed.

Provenance: our own record shapes; the v0 rules are docs/ncfacts.md and
schema/ncfacts-v0.schema.json (CamCraftLabs#2). Nothing else in ncfacts-extract
reads or writes fact files directly.
"""

from __future__ import annotations

import datetime as dt
import json
import re
from collections.abc import Iterable, Iterator

from ncfacts_extract.facts import Fact

# Draft tag. Bump together with to_draft/from_draft. A draft is NOT ncfacts.
DRAFT_FORMAT = "ncfacts-extract-draft-1"

# ncfacts v0 fields, in schema order. Only note and edition may be absent.
V0_REQUIRED = ("control", "subject", "qualifier", "predicate", "object", "source",
               "pdf_page", "extractor", "verified", "extracted_at")
V0_OPTIONAL = ("note", "edition")
# The file order of docs/ncfacts.md: key, then object, source and page.
V0_SORT = ("control", "subject", "qualifier", "predicate", "object", "source", "pdf_page")

_ID = re.compile(r"[a-z0-9][a-z0-9-]*\Z")
_SNAKE = re.compile(r"[a-z][a-z0-9_]*\Z")
_DATE = re.compile(r"[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])\Z")


def _text(rec: dict, field: str, allow_empty: bool) -> str:
    """One v0 text field, checked as docs/ncfacts.md asks (the loader checks the same)."""
    v = rec.get(field)
    if not isinstance(v, str):
        raise ValueError(f"{field} is not a string")
    if not v:
        if allow_empty:
            return v
        raise ValueError(f"{field} is empty")
    if v != v.strip():
        raise ValueError(f"{field} has leading or trailing space")
    if any(c <= "\x1f" or c == "\x7f" for c in v):
        raise ValueError(f"{field} has a control character")
    return v


def _check_v0(rec: dict) -> None:
    """The v0 rules the loader (crates/ncfacts) applies, checked where the fact is written."""
    unknown = set(rec) - set(V0_REQUIRED) - set(V0_OPTIONAL)
    if unknown:
        raise ValueError(f"unknown field(s) {sorted(unknown)}; ncfacts v0 has no such field")
    missing = [f for f in V0_REQUIRED if f not in rec]
    if missing:
        raise ValueError(f"missing field(s) {missing}")
    if not _ID.match(str(rec["control"])):
        raise ValueError(f"control {rec['control']!r} is not a lower-case id (a-z, 0-9, -)")
    _text(rec, "subject", False)
    _text(rec, "qualifier", True)
    if not _SNAKE.match(str(rec["predicate"])):
        raise ValueError(f"predicate {rec['predicate']!r} is not snake_case")
    _text(rec, "object", False)
    if "note" in rec:
        _text(rec, "note", False)
    _text(rec, "source", False)
    if "edition" in rec:
        _text(rec, "edition", False)
    page = rec["pdf_page"]
    if not isinstance(page, int) or isinstance(page, bool) or page < 1:
        raise ValueError(f"pdf_page {page!r} is not an integer 1 or more")
    _text(rec, "extractor", False)
    if rec["verified"] != "yes":
        raise ValueError(f"verified must be \"yes\" (v0 holds verified facts only), got {rec['verified']!r}")
    date = str(rec["extracted_at"])
    if not _DATE.match(date):
        raise ValueError(f"extracted_at {date!r} is not YYYY-MM-DD")
    try:
        dt.date.fromisoformat(date)
    except ValueError as e:
        raise ValueError(f"extracted_at {date!r} is not a real date") from e


def to_record(f: Fact) -> dict:
    """One Fact as an ncfacts v0 record. A fact that verify did not pass cannot go in."""
    if f.verified not in ("yes", "fixed"):
        raise ValueError(f"{f.subject!r}/{f.predicate!r} is not verified; run ncfacts-extract verify first")
    rec = {
        "control": f.control,
        "subject": f.subject,
        "qualifier": f.qualifier,
        "predicate": f.predicate,
        "object": f.object,
        "source": f.doc,
        "pdf_page": f.page,
        "extractor": f.extractor,
        "verified": "yes",  # v0 has one trust level; a "fixed" fact passed the checker too
        "extracted_at": f.date,
    }
    if f.note:
        rec["note"] = f.note
    if f.edition:
        rec["edition"] = f.edition
    _check_v0(rec)
    return rec


def from_record(rec: dict) -> Fact:
    """One ncfacts v0 record as a Fact. The verifier is not a v0 field, so it reads back empty."""
    if not isinstance(rec, dict):
        raise ValueError("record is not a JSON object")
    _check_v0(rec)
    return Fact(
        control=str(rec["control"]), subject=str(rec["subject"]), qualifier=str(rec["qualifier"]),
        predicate=str(rec["predicate"]), object=str(rec["object"]), note=str(rec.get("note", "")),
        page=int(rec["pdf_page"]), doc=str(rec["source"]), edition=str(rec.get("edition", "")),
        extractor=str(rec["extractor"]), verified=str(rec["verified"]), date=str(rec["extracted_at"]),
    )


def _sort_key(rec: dict) -> tuple:
    return tuple(rec[f] for f in V0_SORT)


def write_jsonl(path: str, facts: Iterable[Fact]) -> int:
    """An ncfacts v0 file: sorted by the docs/ncfacts.md order, no duplicates, one line per fact."""
    recs = [to_record(f) for f in facts]
    recs.sort(key=_sort_key)
    seen: set = set()
    for r in recs:
        key = _sort_key(r)
        if key in seen:
            raise ValueError(f"duplicate claim {r['subject']!r}/{r['predicate']!r} object {r['object']!r} "
                             f"page {r['pdf_page']}")
        seen.add(key)
    with open(path, "w", encoding="utf-8") as out:
        for r in recs:
            out.write(json.dumps(r, ensure_ascii=False) + "\n")
    return len(recs)


def read_jsonl(path: str) -> Iterator[Fact]:
    """Read an ncfacts v0 file (draft lines are rejected; use read_draft for those)."""
    with open(path, encoding="utf-8") as fh:
        for ln, line in enumerate(fh, 1):
            if not line.strip():
                continue
            try:
                yield from_record(json.loads(line))
            except ValueError as e:
                raise ValueError(f"{path}:{ln}: {e}") from e


def from_any(rec: dict) -> Fact:
    """A v0 record or a draft record as a Fact (the audit checks the content of both)."""
    if not isinstance(rec, dict):
        raise ValueError("record is not a JSON object")
    if "format" in rec:
        return from_draft(rec)
    return from_record(rec)


def read_any(path: str) -> Iterator[Fact]:
    """Read a fact file of either record (verify and audit accept drafts and v0 files)."""
    with open(path, encoding="utf-8") as fh:
        for ln, line in enumerate(fh, 1):
            if not line.strip():
                continue
            try:
                yield from_any(json.loads(line))
            except ValueError as e:
                raise ValueError(f"{path}:{ln}: {e}") from e


def to_draft(f: Fact) -> dict:
    """One Fact as a draft record: everything an unverified fact needs until verify passes it."""
    rec = {
        "format": DRAFT_FORMAT,
        "control": f.control,
        "subject": f.subject,
        "qualifier": f.qualifier,
        "predicate": f.predicate,
        "object": f.object,
        "note": f.note,
        "source": {"doc": f.doc, "edition": f.edition, "pdf_page": f.page},
        "provenance": {"extractor": f.extractor, "verifier": f.verifier, "method": "ncfacts-extract",
                       "date": f.date},
        "verified": f.verified,
    }
    if f.extra:
        rec["extra"] = f.extra
    return rec


def from_draft(rec: dict) -> Fact:
    if not isinstance(rec, dict):
        raise ValueError("record is not a JSON object")
    if rec.get("format") != DRAFT_FORMAT:
        raise ValueError(f"unknown record format {rec.get('format')!r} (expected {DRAFT_FORMAT})")
    src = rec.get("source") or {}
    prov = rec.get("provenance") or {}
    try:
        return Fact(
            control=str(rec["control"]), subject=str(rec["subject"]), predicate=str(rec["predicate"]),
            object=str(rec["object"]), page=int(src["pdf_page"]), doc=str(src.get("doc", "")),
            edition=str(src.get("edition", "")), qualifier=str(rec.get("qualifier", "")),
            note=str(rec.get("note", "")), extractor=str(prov.get("extractor", "")),
            verifier=str(prov.get("verifier", "")), verified=str(rec.get("verified", "no")),
            date=str(prov.get("date", "")), extra=dict(rec.get("extra") or {}),
        )
    except (KeyError, TypeError, ValueError) as e:
        raise ValueError(f"bad draft record: {e}") from e


def write_draft(path: str, facts: Iterable[Fact]) -> int:
    """A local draft file (extract's output). Never commit it; verify turns it into ncfacts v0."""
    n = 0
    with open(path, "w", encoding="utf-8") as out:
        for f in facts:
            out.write(json.dumps(to_draft(f), ensure_ascii=False, sort_keys=True) + "\n")
            n += 1
    return n


def read_draft(path: str) -> Iterator[Fact]:
    with open(path, encoding="utf-8") as fh:
        for ln, line in enumerate(fh, 1):
            if not line.strip():
                continue
            try:
                yield from_draft(json.loads(line))
            except ValueError as e:
                raise ValueError(f"{path}:{ln}: {e}") from e
