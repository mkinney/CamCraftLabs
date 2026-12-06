"""The ONE place that knows the on-disk fact record: Fact <-> JSONL line.

Provenance: our own interim record. The ncfacts schema is defined in CamCraftLabs#2 (separate PR);
a later PR points this module at that schema. Nothing else in ncfacts-extract reads or writes fact files directly.
"""

from __future__ import annotations

import json
from collections.abc import Iterable, Iterator

from ncfacts_extract.facts import Fact

# Bump together with to_record/from_record. "interim-0" means: not yet the CamCraftLabs#2 schema.
RECORD_FORMAT = "ncfacts-extract-interim-0"


def to_record(f: Fact) -> dict:
    rec = {
        "format": RECORD_FORMAT,
        "control": f.control,
        "subject": f.subject,
        "qualifier": f.qualifier,
        "predicate": f.predicate,
        "object": f.object,
        "note": f.note,
        "source": {"doc": f.doc, "edition": f.edition, "pdf_page": f.page},
        "provenance": {"extractor": f.extractor, "verifier": f.verifier, "method": "ncfacts-extract", "date": f.date},
        "verified": f.verified,
    }
    if f.extra:
        rec["extra"] = f.extra
    return rec


def from_record(rec: dict) -> Fact:
    if not isinstance(rec, dict):
        raise ValueError("record is not a JSON object")
    if rec.get("format") != RECORD_FORMAT:
        raise ValueError(f"unknown record format {rec.get('format')!r} (expected {RECORD_FORMAT})")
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
        raise ValueError(f"bad record: {e}") from e


def write_jsonl(path: str, facts: Iterable[Fact]) -> int:
    n = 0
    with open(path, "w", encoding="utf-8") as out:
        for f in facts:
            out.write(json.dumps(to_record(f), ensure_ascii=False, sort_keys=True) + "\n")
            n += 1
    return n


def read_jsonl(path: str) -> Iterator[Fact]:
    with open(path, encoding="utf-8") as fh:
        for ln, line in enumerate(fh, 1):
            if not line.strip():
                continue
            try:
                yield from_record(json.loads(line))
            except ValueError as e:
                raise ValueError(f"{path}:{ln}: {e}") from e
