"""Audit: checks a checked formula file must pass before a record goes to data/formulas.

Provenance: our own checks (CamCraftLabs#186), on top of ncfacts-extract's audit (CamCraftLabs#6) and
the source rule of data/formulas/formulas.jsonl (CamCraftLabs#20):
  wording   - no run of 8 or more words of the cited page or its neighbours, in any kept field;
  page      - a source.pdf_page that is a page of the document;
  source    - open access has a ref (in data/refs/refs.jsonl when that file is given); a closed source
              has ref null, a citation and the citation-only note;
  private   - no private paths, e-mail addresses, hosts or keys (cleanroom: no vendor CAM or probing macros);
  format    - the fields of formulas.jsonl in our own notation;
  verify    - checked by `verify` (no draft block left).
"""

from __future__ import annotations

import json
import re

from formulas_extract import draft
from ncfacts_extract import audit as nc_audit
from ncfacts_extract.audit import Finding

CHECKS = ("format", "verify", "page", "source", "wording", "cleanroom", "private")
# Beyond ncfacts-extract's private list: the path forms crates/formulas/tests/data.rs refuses.
PRIVATE = [(re.compile(r"~/|file://|/Users/|/home/|[A-Za-z]:\\"), "local path")]
_SELF_SCAN = "clean-room or private-data finding"  # from_model's own scan: reported once, as private/cleanroom


def text_fields(rec: dict) -> list[tuple[str, str]]:
    """(field, text) for every string a record keeps: what the wording check reads."""
    out = [(k, rec[k]) for k in ("id", "name", "relation", "inverse", "valid") if isinstance(rec.get(k), str)]
    props = rec.get("properties")
    out += [("properties", p) for p in (props if isinstance(props, list) else []) if isinstance(p, str)]
    variables = rec.get("variables")
    for v in variables if isinstance(variables, list) else []:
        if isinstance(v, dict):
            out += [(f"variables.{k}", v[k]) for k in ("sym", "meaning", "unit") if isinstance(v.get(k), str)]
    return out


def _page(src: dict, last: int | None) -> tuple[int | None, str]:
    raw = src.get("pdf_page")
    if not isinstance(raw, str) or not raw.strip():
        return None, "no source.pdf_page"
    if not raw.strip().isdigit() or int(raw) < 1:
        return None, f"source.pdf_page {raw!r} is not a page number"
    if last is not None and int(raw) > last:
        return None, f"source.pdf_page {raw} is outside 1-{last}"
    return int(raw), ""


def _source(src: dict, refs: set[str] | None) -> str:
    oa = src.get("open_access")
    if oa is True:
        ref = src.get("ref")
        if not isinstance(ref, str) or not ref:
            return "open access without a ref"
        if refs is not None and ref not in refs:
            return "ref is not in data/refs/refs.jsonl"
        return ""
    if oa is False:
        if src.get("ref") is not None or not str(src.get("citation") or "").strip():
            return "a closed source has ref null and a citation"
        if src.get("note") != draft.CLOSED_NOTE:
            return f"a closed source needs the note {draft.CLOSED_NOTE!r}"
        return ""
    return "source.open_access must be true or false"


def record_findings(ln: int, raw: str, rec, pages, refs: set[str] | None, keys: list[str]) -> list[Finding]:
    """Every finding of one line. `pages` is ncfacts-extract's PageRuns of the document, or None."""
    out = nc_audit.scan_text(ln, "(line)", raw, keys)
    out += [Finding(ln, "private", "(line)", why) for rx, why in PRIVATE if rx.search(raw)]
    if not isinstance(rec, dict):
        return out + [Finding(ln, "format", "(line)", "not a JSON object")]
    _, why = draft.from_model({k: rec[k] for k in draft.CORE_FIELDS if k in rec}, set(), [])
    if why and why != _SELF_SCAN:
        out.append(Finding(ln, "format", "(record)", why))
    if not isinstance(rec.get("camcraft"), list):
        out.append(Finding(ln, "format", "camcraft", "camcraft must be a list"))
    if "draft" in rec:
        out.append(Finding(ln, "verify", "draft", "still a draft: run verify first"))
    checked = rec.get("checked")
    if not (isinstance(checked, dict) and checked.get("verified") in ("yes", "fixed") and checked.get("verifier")):
        out.append(Finding(ln, "verify", "checked", "no checked block from verify"))
    src = rec.get("source") if isinstance(rec.get("source"), dict) else {}
    page, why = _page(src, pages.last if pages else None)
    if why:
        out.append(Finding(ln, "page", "source.pdf_page", why))
    why = _source(src, refs)
    if why:
        out.append(Finding(ln, "source", "source", why))
    if pages is not None and page is not None:
        near = pages.near(page)
        for field, text in text_fields(rec):
            hint = nc_audit.copied_run(text, near)
            if hint:
                out.append(Finding(ln, "wording", field, f"{nc_audit.RUN}+ words copied from the page: {hint}"))
    return out


def ref_ids(path: str) -> set[str]:
    with open(path, encoding="utf-8") as fh:
        return {json.loads(line).get("id", "") for line in fh if line.strip()}


def run(path: str, work: str | None = None, refs: set[str] | None = None,
        env: dict | None = None) -> tuple[list[Finding], dict, list[dict]]:
    """Audit one record file. Returns (findings, stats, records that passed every check)."""
    keys = nc_audit.key_values(env)
    pages = nc_audit.PageRuns(work) if work else None
    findings: list[Finding] = []
    passed: list[dict] = []
    n = 0
    with open(path, encoding="utf-8") as fh:
        for ln, raw in enumerate(fh, 1):
            if not raw.strip():
                continue
            n += 1
            try:
                rec = json.loads(raw)
            except ValueError:
                findings.append(Finding(ln, "format", "(line)", "not JSON"))
                continue
            mine = record_findings(ln, raw, rec, pages, refs, keys)
            findings += mine
            if not mine:
                passed.append(rec)
    stats = {"records": n, "passed": len(passed), "findings": len(findings), "wording_checked": pages is not None}
    for c in CHECKS:
        stats[c] = sum(1 for x in findings if x.check == c)
    return findings, stats, passed
