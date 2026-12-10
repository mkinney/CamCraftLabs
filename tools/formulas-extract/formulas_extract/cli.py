"""formulas-extract command line: intake and extract (a local draft of formula records).

Provenance: our own CLI (CamCraftLabs#134, CamCraftLabs#185), beside ncfacts-extract, whose intake,
pdftext and backend modules it calls. Exit codes: 0 ok, 2 usage or run error (including extract when
every chosen page failed).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

from formulas_extract import __version__, extract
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
    with open(out, "w", encoding="utf-8") as f:
        for r in records:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    _err(f"extract: {summary} -> {out} (a local draft: check each record against its page, never commit it)")
    return 0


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
    return ap


def main(argv: list[str] | None = None) -> int:
    a = parser().parse_args(argv)
    try:
        return a.f(a)
    except (BackendError, ToolError, ValueError, OSError) as e:
        _err(f"formulas-extract {a.cmd}: {e}")
        return 2
