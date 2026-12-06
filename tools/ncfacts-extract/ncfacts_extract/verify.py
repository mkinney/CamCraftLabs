"""Verify: a second backend checks each extracted fact against the page it cites.

Provenance: our own check pass (verdicts yes / fixed / drop, a fix may change only fact fields,
a page change only to a neighbouring page). Only facts that pass leave with verified = yes or fixed.
"""

from __future__ import annotations

import collections
import json
from dataclasses import replace

from ncfacts_extract import facts, intake
from ncfacts_extract.backend import Backend, BackendError, parse_json

FIX_FIELDS = ("subject", "qualifier", "predicate", "object", "note")
MAX_CONTEXT_CHARS = 16000

SYSTEM = """You check facts about a CNC control against the manual page each fact cites.
For EACH fact decide:
- "yes": the page (or the page before or after) supports subject, predicate, object and note.
- "fixed": mostly right, but a detail is wrong or missing; give only the corrected fields in "fix"
  (any of subject, qualifier, predicate, object, note, page).
- "drop": not on these pages, wrong, too vague to help, or not a real fact.
Set "too_close": true when object or note repeats the manual's wording (8 or more words in a row);
then also give a reworded "note" in "fix", in your own words.
Return JSON only: {"checks": [{"id": 1, "verdict": "yes|fixed|drop", "fix": {}, "too_close": false}]}"""


def _model(ident: str) -> str:
    return ident.rsplit("@", 1)[0]


def _context(work: str, page: int, last: int) -> str:
    parts = []
    for p in (page - 1, page, page + 1):
        if 1 <= p <= last:
            parts.append(f"=== page {p} ===\n{intake.read_page(work, p)}")
    return "\n".join(parts)[:MAX_CONTEXT_CHARS]


def apply(f: facts.Fact, check: dict, verifier: str) -> facts.Fact | None:
    """The fact after one check, or None when it does not pass."""
    verdict = check.get("verdict")
    fix = check.get("fix") if isinstance(check.get("fix"), dict) else {}
    if verdict not in ("yes", "fixed"):
        return None
    if check.get("too_close") and not str(fix.get("note", "")).strip():
        return None  # copied wording and no reworded note: never pass it on
    new = replace(f, verifier=verifier, verified="yes" if verdict == "yes" and not fix else "fixed")
    for k in FIX_FIELDS:
        if k in fix:
            setattr(new, k, str(fix[k]).strip())
    if "page" in fix:
        try:
            page = int(fix["page"])
        except (TypeError, ValueError):
            return None
        if abs(page - f.page) > 1:
            return None
        new.page = page
    return None if facts.check(new) or not new.subject or not new.object else new


def run(work: str, items: list[facts.Fact], backend: Backend, allow_same_model: bool = False,
        log=print) -> tuple[list[facts.Fact], dict]:
    info = intake.load(work)
    last = int(info["pages"])
    same = sorted({f.extractor for f in items if _model(f.extractor) == _model(backend.ident)})
    if same and not allow_same_model:
        raise BackendError(f"verify backend uses the same model as the extractor ({', '.join(same)}); "
                           "choose another backend, or pass --allow-same-model")
    by_page: dict[int, list[facts.Fact]] = collections.defaultdict(list)
    for f in items:
        by_page[f.page].append(f)
    out: list[facts.Fact] = []
    cnt: collections.Counter = collections.Counter()
    for page in sorted(by_page):
        group = by_page[page]
        listing = [{"id": i, "subject": f.subject, "qualifier": f.qualifier, "predicate": f.predicate,
                    "object": f.object, "note": f.note, "page": f.page} for i, f in enumerate(group, 1)]
        user = f"Control: {info['control']}\nFacts:\n{json.dumps(listing, ensure_ascii=False)}\n\n" \
               f"{_context(work, page, last)}"
        try:
            data = parse_json(backend.complete(SYSTEM, user))
        except BackendError as e:
            log(f"page {page}: {e}; {len(group)} facts left unverified and dropped")
            cnt["unchecked"] += len(group)
            continue
        checks = data.get("checks") if isinstance(data, dict) else data
        by_id = {}
        for c in checks if isinstance(checks, list) else []:
            if isinstance(c, dict) and isinstance(c.get("id"), int):
                by_id[c["id"]] = c
        for i, f in enumerate(group, 1):
            c = by_id.get(i)
            if c is None:
                cnt["unchecked"] += 1
                continue
            cnt[str(c.get("verdict"))] += 1
            cnt["too_close"] += bool(c.get("too_close"))
            new = apply(f, c, backend.ident)
            if new is None:
                cnt["not_passed"] += 1
                continue
            if _model(f.extractor) == _model(backend.ident):
                new.extra = {**new.extra, "verified_by_same_model": True}
            out.append(new)
    stats = dict(cnt)
    stats["in"], stats["out"] = len(items), len(out)
    return out, stats
