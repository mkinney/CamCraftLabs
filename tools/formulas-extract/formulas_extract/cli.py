"""formulas-extract command line: intake, extract (a local draft), verify (a second backend), audit, and
record (all four as one recorded run).

Provenance: our own CLI (CamCraftLabs#134, #185, #186, #187), beside ncfacts-extract, whose intake, pdftext,
backend and audit modules it calls. Exit codes: 0 ok, 1 audit findings, 2 usage or run error (including
extract when every chosen page failed, and verify when nothing passed and some records went unchecked).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

from formulas_extract import __version__, audit, extract, record, verify
from ncfacts_extract import intake
from ncfacts_extract.backend import BackendError, from_env
from ncfacts_extract.pdftext import ToolError

DEFAULT_WORK = "formulas-extract-work"


def _err(*a) -> None:
    print(*a, file=sys.stderr)


def _name(s: str) -> str:
    if not re.fullmatch(r"[a-z0-9][a-z0-9._-]*", s):
        raise argparse.ArgumentTypeError("document name: lower-case letters, digits, '.', '_' and '-' only")
    return s


def _work(a) -> str:
    return a.work or os.path.join(DEFAULT_WORK, a.name)


def _intake(a, pdf: str, work: str) -> None:
    # ncfacts-extract's intake stores a control id; for a book that slot holds the document name.
    info = intake.run(pdf, work, a.name, a.doc, a.edition, a.ocr, a.split, log=_err)
    _err(f"intake: {info['pages']} pages, {info['blank_after_ocr']} without text, OCR: {info['ocr']} -> {work}")


def cmd_intake(a) -> int:
    _intake(a, a.pdf, _work(a))
    return 0


def cmd_extract(a) -> int:
    if os.path.isdir(a.source):
        work = a.source
    else:
        if not a.name:
            raise ValueError("--name is required when the source is a PDF")
        work = _work(a)
        _intake(a, a.source, work)
    out = a.out or f"{intake.load(work)['control']}.formulas.draft.jsonl"
    records, stats = extract.run(work, from_env(a.backend), a.pages, a.ref or "", a.citation or "",
                                 a.isbn or "", log=_err)
    summary = json.dumps(stats, sort_keys=True)
    if stats["pages"] and stats["failed_pages"] == stats["pages"]:
        _err(f"formulas-extract extract: every page failed, nothing written: {summary}")
        return 2
    _write(out, records)
    _err(f"extract: {summary} -> {out} (a local draft: check each record against its page, never commit it)")
    return 0


def _write(path: str, records: list[dict]) -> None:
    with open(path, "w", encoding="utf-8") as f:
        for r in records:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")


def cmd_verify(a) -> int:
    records = verify.read(a.draft)
    stem = a.draft[: -len(".draft.jsonl")] if a.draft.endswith(".draft.jsonl") else a.draft
    out = a.out or f"{stem}.checked.jsonl"
    if os.path.abspath(out) == os.path.abspath(a.draft):
        raise ValueError("--out must differ from the input file")
    passed, stats = verify.run(a.work, records, from_env(a.backend), a.allow_same_model, log=_err)
    summary = json.dumps(stats, sort_keys=True)
    if not passed and stats.get("unchecked", 0):
        _err(f"formulas-extract verify: nothing passed and some records went unchecked, nothing written: {summary}")
        return 2
    _write(out, passed)
    _err(f"verify: {summary} -> {out} (run audit next)")
    return 0


def _default_refs() -> str:
    # In a checkout, data/refs/refs.jsonl sits four levels above this file.
    here = os.path.dirname(os.path.abspath(__file__))
    return os.path.join(here, "..", "..", "..", "data", "refs", "refs.jsonl")


def cmd_audit(a) -> int:
    refs_path = a.refs or _default_refs()
    refs = audit.ref_ids(refs_path) if a.refs or os.path.exists(refs_path) else None
    findings, stats, passed = audit.run(a.records, a.work, refs)
    for f in findings:
        print(json.dumps(f.as_dict(), ensure_ascii=False))
    if a.pass_out:
        _write(a.pass_out, passed)
    if not stats["wording_checked"]:
        _err("audit: wording check NOT run (give --work with the intake folder of the document)")
    if refs is None:
        _err("audit: open-access refs NOT checked against data/refs/refs.jsonl (give --refs)")
    _err(f"audit: {json.dumps(stats, sort_keys=True)}")
    return 1 if findings or (a.strict and not stats["wording_checked"]) else 0


def cmd_record(a) -> int:
    if os.path.isdir(a.source):
        a.name = a.name or intake.load(a.source)["control"]
    elif not a.name:
        raise ValueError("--name is required when the source is a PDF")
    refs_path = a.refs or _default_refs()
    refs = audit.ref_ids(refs_path) if a.refs or os.path.exists(refs_path) else None
    return record.run(a, from_env(a.extract_backend), from_env(a.verify_backend), refs, log=_err)


def parser() -> argparse.ArgumentParser:
    ap = argparse.ArgumentParser(prog="formulas-extract", description="Draft formula records with page citations "
                                 "from a document you own, locally. Records only: never share pages or page text.")
    ap.add_argument("--version", action="version", version=f"formulas-extract {__version__}")
    sp = ap.add_subparsers(dest="cmd", required=True)

    def pdf_opts(p, name_required):
        p.add_argument("--name", type=_name, required=name_required, help="short document name, e.g. smith-1993")
        p.add_argument("--doc", default="", help="title of the document (sent to the backend with each page)")
        p.add_argument("--edition", default="", help="edition of the document")
        p.add_argument("--work", help=f"local work folder (default {DEFAULT_WORK}/<name>); never commit it")
        p.add_argument("--ocr", choices=["auto", "always", "never"], default="auto")
        p.add_argument("--split", type=int, default=0, metavar="N", help="OCR large scans in parts of N pages")

    p = sp.add_parser("intake", help="page text (and OCR for scans) into a local work folder (ncfacts-extract's intake)")
    p.add_argument("pdf")
    pdf_opts(p, True)
    p.set_defaults(f=cmd_intake)

    p = sp.add_parser("extract", help="a model reads each chosen page and writes draft formula records")
    p.add_argument("source", help="a PDF (intake runs first) or an intake folder")
    pdf_opts(p, False)
    p.add_argument("--backend", required=True, help="backend name: reads NCFACTS_EXTRACT_<NAME>_BASE_URL, _MODEL, _API_KEY")
    p.add_argument("--pages", required=True, help="PDF page ranges that state the formulas, e.g. 52,56-58")
    cite = p.add_mutually_exclusive_group(required=True)
    cite.add_argument("--ref", help="id of an open-access record in data/refs/refs.jsonl")
    cite.add_argument("--citation", help="full citation of a closed source (author, title, edition, publisher)")
    p.add_argument("--isbn", help="ISBN of a closed source")
    p.add_argument("--out", help="draft JSONL (default <name>.formulas.draft.jsonl; local, never commit it)")
    p.set_defaults(f=cmd_extract)

    p = sp.add_parser("verify", help="a second backend checks each draft record against its page")
    p.add_argument("draft", help="the draft JSONL that extract wrote")
    p.add_argument("--work", required=True, help="the intake folder of the same document")
    p.add_argument("--backend", required=True, help="backend name; another model than the extractor's")
    p.add_argument("--allow-same-model", action="store_true", help="allow the extractor's model to verify itself")
    p.add_argument("--out", help="checked JSONL (default <name>.formulas.checked.jsonl; local)")
    p.set_defaults(f=cmd_verify)

    p = sp.add_parser("audit", help="wording, page, source, private-data and format checks; exit 1 on any finding")
    p.add_argument("records", help="the checked JSONL that verify wrote")
    p.add_argument("--work", help="the intake folder of the document (needed for the wording check)")
    p.add_argument("--strict", action="store_true", help="fail when the wording check cannot run")
    p.add_argument("--refs", help="refs.jsonl for open-access sources (default: data/refs/refs.jsonl of the checkout)")
    p.add_argument("--pass-out", help="also write the records that passed every check (ready for candidates.jsonl)")
    p.set_defaults(f=cmd_audit)

    p = sp.add_parser("record", help="one recorded run: intake, extract, verify with another model, audit --strict; "
                      "writes <name>.candidates.jsonl and <name>.run.json (CamCraftLabs#187)")
    p.add_argument("source", help="a PDF (intake runs first) or an intake folder")
    pdf_opts(p, False)
    p.add_argument("--pages", required=True, help="PDF page ranges that state the formulas")
    cite = p.add_mutually_exclusive_group(required=True)
    cite.add_argument("--ref", help="id of an open-access record in data/refs/refs.jsonl")
    cite.add_argument("--citation", help="full citation of a closed source")
    p.add_argument("--isbn", help="ISBN of a closed source")
    p.add_argument("--extract-backend", required=True, help="backend name of the extracting model")
    p.add_argument("--verify-backend", required=True, help="backend name of the checking model (another model)")
    p.add_argument("--refs", help="refs.jsonl for open-access sources (default: data/refs/refs.jsonl of the checkout)")
    p.add_argument("--out-dir", required=True, help="where the candidates and the run record go")
    p.set_defaults(f=cmd_record)
    return ap


def main(argv: list[str] | None = None) -> int:
    a = parser().parse_args(argv)
    try:
        return a.f(a)
    except (BackendError, ToolError, ValueError, OSError) as e:
        _err(f"formulas-extract {a.cmd}: {e}")
        return 2
