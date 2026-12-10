"""Verify: a second backend checks each draft formula record against the page it cites.

Provenance: our own check pass (CamCraftLabs#186), shaped like ncfacts-extract's verify (CamCraftLabs#6):
verdicts yes / fixed / drop; a fix may change only the formula fields, and the page only to a
neighbouring page; the verifier must be another model unless the user allows the same one. A fixed
record passes the draft checks again (our notation, no page text, no clean-room or private finding).
"""

from __future__ import annotations

import collections
import datetime as dt
import json

from formulas_extract import draft
from ncfacts_extract import audit, intake
from ncfacts_extract.backend import Backend, BackendError, parse_json

FIX_FIELDS = ("name", "relation", "inverse", "variables", "valid", "properties", "page")
MAX_CONTEXT_CHARS = 16000

SYSTEM = f"""You check formula records against the page of a book or paper that each record cites.
For EACH record decide:
- "yes": the page (or the page before or after) states this formula, and its relation, inverse,
  variables with units, valid and properties are right.
- "fixed": the page states it, but a detail is wrong or missing; give only the corrected fields in
  "fix" (any of name, relation, inverse, variables, valid, properties, page).
- "drop": the page does not state it, it is wrong, or it is not a real formula.
A relation is plain ASCII: numbers, the variable symbols, + - * / ^ and parentheses, the functions
{", ".join(sorted(draft.FUNCTIONS))} and pi; one '=' per equation, ';' between two equations.
Set "too_close": true when a field repeats the page's wording ({audit.RUN} or more words in a row); then
give that field again in "fix", in your own words.
Return JSON only: {{"checks": [{{"n": 1, "verdict": "yes|fixed|drop", "fix": {{}}, "too_close": false}}]}}"""


def today() -> str:
    return dt.date.today().isoformat()


def model_of(ident: str) -> str:
    return ident.rsplit("@", 1)[0]


def read(path: str) -> list[dict]:
    """Draft records written by `extract`. A line that is not one is an error, with its line number."""
    out = []
    with open(path, encoding="utf-8") as fh:
        for ln, raw in enumerate(fh, 1):
            if not raw.strip():
                continue
            try:
                rec = json.loads(raw)
                extractor = rec["draft"]["extractor"]
                int(rec["source"]["pdf_page"])
            except (ValueError, KeyError, TypeError) as e:
                raise ValueError(f"{path}:{ln}: not a draft record of formulas-extract extract") from e
            if not isinstance(extractor, str) or not extractor:
                raise ValueError(f"{path}:{ln}: draft.extractor is empty")
            out.append(rec)
    return out


def _context(work: str, page: int, last: int) -> str:
    parts = [f"=== page {p} ===\n{intake.read_page(work, p)}" for p in (page - 1, page, page + 1) if 1 <= p <= last]
    return "\n".join(parts)[:MAX_CONTEXT_CHARS]


def core_of(rec: dict) -> dict:
    return {k: rec[k] for k in draft.CORE_FIELDS if k in rec}


def apply(rec: dict, check: dict, verifier: str, near, keys: list[str], last: int,
          date: str) -> tuple[dict | None, str]:
    """The checked record after one verdict, or (None, reason). `near(page)` gives the word runs of
    that page and its neighbours, so a fix cannot bring page text in."""
    verdict = check.get("verdict")
    fix = check.get("fix") if isinstance(check.get("fix"), dict) else {}
    if verdict not in ("yes", "fixed"):
        return None, "dropped by the verifier"
    if check.get("too_close") and not fix:
        return None, "too close to the page and no reworded fix"
    if set(fix) - set(FIX_FIELDS):
        return None, "fix changes a field it may not change"
    page = int(rec["source"]["pdf_page"])
    if "page" in fix:
        try:
            moved = int(fix["page"])
        except (TypeError, ValueError):
            return None, "fix page is not a number"
        if abs(moved - page) > 1 or not 1 <= moved <= last:
            return None, "fix moves the record more than one page"
        page = moved
    core, why = draft.from_model(core_of(rec) | {k: v for k, v in fix.items() if k != "page"}, near(page), keys)
    if core is None:
        return None, f"after the check: {why}"
    extractor = rec["draft"]["extractor"]
    checked = {"extractor": extractor, "verifier": verifier,
               "verified": "yes" if verdict == "yes" and not fix else "fixed", "date": date}
    if model_of(extractor) == model_of(verifier):
        checked["same_model"] = True
    source = dict(rec["source"]) | {"pdf_page": str(page)}
    return core | {"source": source, "camcraft": rec.get("camcraft", []), "checked": checked}, ""


def run(work: str, records: list[dict], backend: Backend, allow_same_model: bool = False,
        log=print) -> tuple[list[dict], dict]:
    """Checked records (in candidate form) and counts. Raises BackendError for the same model."""
    same = sorted({r["draft"]["extractor"] for r in records
                   if model_of(r["draft"]["extractor"]) == model_of(backend.ident)})
    if same and not allow_same_model:
        raise BackendError(f"verify backend uses the same model as the extractor ({', '.join(same)}); "
                           "choose another backend, or pass --allow-same-model")
    last = int(intake.load(work)["pages"])
    pages = audit.PageRuns(work)
    keys = audit.key_values()
    date = today()
    by_page: dict[int, list[dict]] = collections.defaultdict(list)
    for r in records:
        by_page[int(r["source"]["pdf_page"])].append(r)
    out: list[dict] = []
    cnt: collections.Counter = collections.Counter()
    for page in sorted(by_page):
        group = by_page[page]
        if not 1 <= page <= last:
            log(f"page {page}: outside 1-{last}; {len(group)} records dropped")
            cnt["not_passed"] += len(group)
            continue
        listing = [{"n": i, "record": core_of(r), "page": page} for i, r in enumerate(group, 1)]
        user = f"Records:\n{json.dumps(listing, ensure_ascii=False)}\n\n{_context(work, page, last)}"
        try:
            data = parse_json(backend.complete(SYSTEM, user))
        except BackendError as e:
            log(f"page {page}: {e}; {len(group)} records left unchecked and dropped")
            cnt["unchecked"] += len(group)
            continue
        checks = data.get("checks") if isinstance(data, dict) else data
        by_n = {c["n"]: c for c in (checks if isinstance(checks, list) else [])
                if isinstance(c, dict) and isinstance(c.get("n"), int)}
        for i, r in enumerate(group, 1):
            c = by_n.get(i)
            if c is None:
                cnt["unchecked"] += 1
                continue
            cnt[str(c.get("verdict"))] += 1
            new, why = apply(r, c, backend.ident, pages.near, keys, last, date)
            if new is None:
                cnt["not_passed"] += 1
                log(f"page {page}: a record did not pass: {why}")  # the reason only, never page text
                continue
            out.append(new)
    stats = dict(cnt)
    stats["in"], stats["out"] = len(records), len(out)
    return out, stats
