"""Extract: a model reads each page of an intake folder and returns facts that cite that page.

Provenance: our own prompt and page loop (one call per page, facts in our own words, page cited).
Page text goes only to the backend the user chose; it is never written to the output.
"""

from __future__ import annotations

import collections
import datetime as dt
import json

from ncfacts_extract import facts, intake
from ncfacts_extract.backend import Backend, BackendError, parse_json
from ncfacts_extract.pdftext import MIN_TEXT

MAX_PAGE_CHARS = 12000

SYSTEM = f"""You write a table of cited facts (ncfacts) about CNC control behaviour for people who write post processors.
You read ONE page of a control manual and return the facts it states, as JSON only:
{{"facts": [{{"subject": "...", "qualifier": "", "predicate": "...", "object": "...", "note": ""}}]}}

subject: a code (G83, M98), an address word (F, Q), a parameter, an alarm, or a named concept
  (at most {facts.MAX_SUBJECT_WORDS} words).
predicate: exactly one of {", ".join(sorted(facts.PREDICATES))}.
object: a short value: a code, a word, a number, or at most {facts.MAX_OBJECT_WORDS} words.
qualifier: optional, at most {facts.MAX_QUALIFIER_WORDS} words, to tell apart two meanings of the same code
  on this control (for example a mode).
note: optional, at most {facts.MAX_NOTE_WORDS} words.

Rules:
- Write object and note in YOUR OWN WORDS. Never copy a sentence; never repeat 8 or more words in the page's order.
- Only facts this page states. Do not guess and do not add knowledge from other sources.
- No program listings and no macro code, only what a code or setting does.
- If the page holds no such facts (a cover, a table of contents, safety text), return {{"facts": []}}."""

USER = """Control: {control}
Document: {doc}
Page {page}:
-----
{text}
-----"""


def parse_ranges(spec: str, last: int) -> list[int]:
    """'1-5,9' -> [1,2,3,4,5,9]; empty -> all pages."""
    if not spec:
        return list(range(1, last + 1))
    out: set[int] = set()
    for part in spec.split(","):
        part = part.strip()
        try:
            a, _, b = part.partition("-")
            lo, hi = int(a), int(b or a)
        except ValueError as e:
            raise ValueError(f"bad page range {part!r}") from e
        if lo < 1 or hi > last or lo > hi:
            raise ValueError(f"page range {part!r} is outside 1-{last}")
        out.update(range(lo, hi + 1))
    return sorted(out)


def page_facts(backend: Backend, control: str, doc: str, edition: str, page: int,
               text: str) -> tuple[list[facts.Fact], list[str]]:
    """Facts from one page, and the reasons for each rejected item."""
    answer = backend.complete(SYSTEM, USER.format(control=control, doc=doc or "(unnamed)", page=page,
                                                  text=text[:MAX_PAGE_CHARS]))
    try:
        data = parse_json(answer)
    except BackendError:
        return [], ["answer is not JSON"]
    items = data.get("facts") if isinstance(data, dict) else data
    if not isinstance(items, list):
        return [], ["answer has no facts list"]
    good, bad = [], []
    for item in items:
        if isinstance(item, dict):
            item = {**item, "page": item.get("page", page)}
        f, why = facts.from_model(item, control, page, doc, edition)
        if f is None:
            bad.append(why)
        else:
            good.append(f)
    return good, bad


def run(work: str, backend: Backend, pages: str = "", log=print) -> tuple[list[facts.Fact], dict]:
    info = intake.load(work)
    control, doc, edition = info["control"], info.get("doc", ""), info.get("edition", "")
    today = dt.date.today().isoformat()
    out: list[facts.Fact] = []
    rejected: collections.Counter = collections.Counter()
    stats = {"pages": 0, "skipped_blank": 0, "failed_pages": 0}
    seen = set()
    for p in parse_ranges(pages, int(info["pages"])):
        text = intake.read_page(work, p)
        if len(text.strip()) < MIN_TEXT:
            stats["skipped_blank"] += 1
            continue
        stats["pages"] += 1
        try:
            got, bad = page_facts(backend, control, doc, edition, p, text)
        except BackendError as e:
            log(f"page {p}: {e}")
            stats["failed_pages"] += 1
            continue
        rejected.update(bad)
        for f in got:
            key = (f.subject, f.qualifier, f.predicate, f.object, f.page)
            if key in seen:
                continue
            seen.add(key)
            f.extractor, f.date = backend.ident, today
            out.append(f)
        log(f"page {p}: {len(got)} facts, {len(bad)} rejected")
    stats["facts"] = len(out)
    stats["rejected"] = dict(rejected)
    return out, stats


def summary(stats: dict) -> str:
    return json.dumps(stats, sort_keys=True)
