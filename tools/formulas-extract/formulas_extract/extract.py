"""Extract: a model reads each chosen page and returns the formulas it states, as draft records.

Provenance: our own prompt and page loop (one backend call per page, records in our own notation,
PDF page cited), on top of ncfacts-extract's intake folder, page ranges and backends (CamCraftLabs#6).
Page text goes only to the backend the user chose; it is never written to the draft.
"""

from __future__ import annotations

import collections
import datetime as dt

from formulas_extract import draft
from ncfacts_extract import audit, intake
from ncfacts_extract.backend import Backend, BackendError, parse_json
from ncfacts_extract.extract import MAX_PAGE_CHARS, parse_ranges
from ncfacts_extract.pdftext import MIN_TEXT

SYSTEM = f"""You write machining formula records for an open table of formulas.
You read ONE page of a book or paper and return the formulas it states, as JSON only:
{{"formulas": [{{"id": "...", "name": "...", "relation": "...", "inverse": "", "variables":
  [{{"sym": "...", "meaning": "...", "unit": "..."}}], "valid": "...", "properties": ["..."]}}]}}

id: a short lower-case name with '-' between words (for example chord-sagitta).
name: what the formula gives, at most {draft.MAX_NAME_WORDS} words.
relation: the formula in plain ASCII: numbers, the variable symbols, + - * / ^ and parentheses, the
  functions {", ".join(sorted(draft.FUNCTIONS))} and pi; one '=' per equation, ';' between two
  equations. No LaTeX, no Unicode symbols. Write 1000, not 1e3.
inverse: optional, the same relation solved for another variable, in the same notation.
variables: every symbol of relation and inverse, with its meaning and its unit (use 1 for none).
valid: where the formula holds (ranges, assumptions), at most {draft.MAX_TEXT_WORDS} words.
properties: optional, checks a test can make (limits, monotonic, inverse round trip).

Rules:
- Write name, meanings, valid and properties in YOUR OWN WORDS. Never copy a sentence; never repeat
  {audit.RUN} or more words in the page's order.
- Only formulas this page states. Do not add formulas from other sources.
- If the page holds no formula, return {{"formulas": []}}."""

USER = """Document: {doc}
Page {page}:
-----
{text}
-----"""


def today() -> str:
    return dt.date.today().isoformat()


def page_records(backend: Backend, doc: str, page: int, text: str, page_runs: set,
                 keys: list[str]) -> tuple[list[dict], list[str]]:
    """Core records from one page, and the reason for each rejected item."""
    answer = backend.complete(SYSTEM, USER.format(doc=doc or "(unnamed)", page=page, text=text[:MAX_PAGE_CHARS]))
    try:
        data = parse_json(answer)
    except BackendError:
        return [], ["answer is not JSON"]
    items = data.get("formulas") if isinstance(data, dict) else data
    if not isinstance(items, list):
        return [], ["answer has no formulas list"]
    good, bad = [], []
    for item in items:
        rec, why = draft.from_model(item, page_runs, keys)
        if rec is None:
            bad.append(why)
        else:
            good.append(rec)
    return good, bad


def run(work: str, backend: Backend, pages: str, ref: str = "", citation: str = "", isbn: str = "",
        log=print) -> tuple[list[dict], dict]:
    """Draft records for the chosen pages of an intake folder. Exactly one of ref and citation is given."""
    if bool(ref) == bool(citation):
        raise ValueError("give either --ref (an open-access record in data/refs) or --citation, not both")
    if not pages:
        raise ValueError("--pages is required: choose the pages that state the formulas")
    info = intake.load(work)
    doc = info.get("doc", "")
    keys = audit.key_values()
    date = today()
    out: list[dict] = []
    rejected: collections.Counter = collections.Counter()
    stats = {"pages": 0, "skipped_blank": 0, "failed_pages": 0}
    seen: set[str] = set()
    for p in parse_ranges(pages, int(info["pages"])):
        text = intake.read_page(work, p)
        if len(text.strip()) < MIN_TEXT:
            stats["skipped_blank"] += 1
            continue
        stats["pages"] += 1
        page_runs = audit.runs(audit.words(text)) | audit.runs(audit.words(intake.read_page(work, p, raw=True)))
        try:
            got, bad = page_records(backend, doc, p, text, page_runs, keys)
        except BackendError as e:
            log(f"page {p}: {e}")
            stats["failed_pages"] += 1
            continue
        rejected.update(bad)
        for core in got:
            if core["id"] in seen:
                rejected["id already drafted from an earlier page"] += 1
                continue
            seen.add(core["id"])
            out.append(draft.record(core, p, ref, citation, isbn, backend.ident, date))
        log(f"page {p}: {len(got)} formulas, {len(bad)} rejected")
    stats["formulas"] = len(out)
    stats["rejected"] = dict(rejected)
    return out, stats
