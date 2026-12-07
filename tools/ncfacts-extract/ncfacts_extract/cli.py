"""ncfacts-extract command line: intake, extract, verify, audit.

Provenance: our own CLI (CamCraftLabs#6). Exit codes: 0 ok, 1 audit findings, 2 usage or run error
(including extract when every page failed, and verify when nothing passed and some facts could not be checked).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

from ncfacts_extract import __version__, adapter, audit, extract, intake, verify
from ncfacts_extract.backend import BackendError, from_env
from ncfacts_extract.pdftext import ToolError

DEFAULT_WORK = "ncfacts-extract-work"


def _err(*a) -> None:
    print(*a, file=sys.stderr)


def _control(s: str) -> str:
    if not re.fullmatch(r"[a-z0-9][a-z0-9._-]*", s):
        raise argparse.ArgumentTypeError("control id: lower-case letters, digits, '.', '_' and '-' only")
    return s


def _work(a) -> str:
    return a.work or os.path.join(DEFAULT_WORK, a.control)


def cmd_intake(a) -> int:
    info = intake.run(a.pdf, _work(a), a.control, a.doc, a.edition, a.ocr, a.split, log=_err)
    _err(f"intake: {info['pages']} pages, {info['blank_after_ocr']} without text, OCR: {info['ocr']} -> {_work(a)}")
    return 0


def cmd_extract(a) -> int:
    if os.path.isdir(a.source):
        work = a.source
    else:
        if not a.control:
            raise ValueError("--control is required when the source is a PDF")
        work = _work(a)
        intake.run(a.source, work, a.control, a.doc, a.edition, a.ocr, a.split, log=_err)
    control = intake.load(work)["control"]
    out = a.out or f"{control}.facts.jsonl"
    facts, stats = extract.run(work, from_env(a.backend), a.pages, log=_err)
    if stats["pages"] and stats["failed_pages"] == stats["pages"]:
        _err(f"ncfacts-extract extract: every page failed, nothing written: {extract.summary(stats)}")
        return 2
    adapter.write_draft(out, facts)
    _err(f"extract: {extract.summary(stats)} -> {out} (a local draft; verify writes the ncfacts file)")
    return 0


def _verify_out(a, items) -> str:
    if a.out:
        return a.out
    controls = {f.control for f in items}
    if len(controls) == 1:  # the name the loader and the merge want: <control>.jsonl
        return f"{controls.pop()}.jsonl"
    return re.sub(r"(\.facts)?\.jsonl$", "", a.facts) + ".verified.jsonl"


def cmd_verify(a) -> int:
    items = list(adapter.read_any(a.facts))
    out = _verify_out(a, items)
    if os.path.abspath(out) == os.path.abspath(a.facts):
        raise ValueError("--out must differ from the input file")
    passed, stats = verify.run(a.work, items, from_env(a.backend), a.allow_same_model, log=_err)
    if not passed and stats.get("unchecked", 0):
        _err(f"ncfacts-extract verify: nothing passed and some facts could not be checked, nothing written: {json.dumps(stats, sort_keys=True)}")
        return 2
    adapter.write_jsonl(out, passed)
    _err(f"verify: {json.dumps(stats, sort_keys=True)} -> {out}")
    return 0


def cmd_audit(a) -> int:
    findings, stats, passed = audit.run(a.facts, a.work)
    for f in findings:
        print(json.dumps(f.as_dict(), ensure_ascii=False))
    if a.pass_out:
        adapter.write_jsonl(a.pass_out, passed)
    if not stats["wording_checked"]:
        _err("audit: wording check NOT run (give --work with the intake folder of the manual)")
    _err(f"audit: {json.dumps(stats, sort_keys=True)}")
    return 1 if findings or (a.strict and not stats["wording_checked"]) else 0


def parser() -> argparse.ArgumentParser:
    ap = argparse.ArgumentParser(prog="ncfacts-extract", description="Turn your own control manuals into ncfacts, locally. "
                                 "Facts only: never share pages, page text or the manual.")
    ap.add_argument("--version", action="version", version=f"ncfacts-extract {__version__}")
    sp = ap.add_subparsers(dest="cmd", required=True)

    def pdf_opts(p, control_required):
        p.add_argument("--control", type=_control, required=control_required, help="control id, e.g. demo-1-mill")
        p.add_argument("--doc", default="", help="document number or short title (cited in each fact)")
        p.add_argument("--edition", default="", help="edition or revision of the document")
        p.add_argument("--work", help=f"local work folder (default {DEFAULT_WORK}/<control>); never commit it")
        p.add_argument("--ocr", choices=["auto", "always", "never"], default="auto")
        p.add_argument("--split", type=int, default=0, metavar="N", help="OCR large scans in parts of N pages")

    p = sp.add_parser("intake", help="page text (and OCR for scans) into a local work folder")
    p.add_argument("pdf")
    pdf_opts(p, True)
    p.set_defaults(f=cmd_intake)

    p = sp.add_parser("extract", help="a model reads each page and writes facts with the page cited "
                                 "(a local draft; verify turns it into an ncfacts file)")
    p.add_argument("source", help="a PDF (intake runs first) or an intake folder")
    pdf_opts(p, False)
    p.add_argument("--backend", required=True, help="backend name: reads NCFACTS_EXTRACT_<NAME>_BASE_URL, _MODEL, _API_KEY")
    p.add_argument("--pages", default="", help="page ranges, e.g. 12-40,55 (default: all)")
    p.add_argument("--out", help="draft JSONL (default <control>.facts.jsonl; local, never commit it)")
    p.set_defaults(f=cmd_extract)

    p = sp.add_parser("verify", help="a second backend checks each fact against its page; the output is "
                                 "ncfacts v0, named <control>.jsonl")
    p.add_argument("facts")
    p.add_argument("--work", required=True, help="the intake folder of the same manual")
    p.add_argument("--backend", required=True)
    p.add_argument("--allow-same-model", action="store_true", help="allow the extractor's model to verify itself")
    p.add_argument("--out", help="output ncfacts JSONL (default <control>.jsonl, the name the loader wants)")
    p.set_defaults(f=cmd_verify)

    p = sp.add_parser("audit", help="wording, clean-room and private-data checks; exit 1 on any finding")
    p.add_argument("facts")
    p.add_argument("--work", help="the intake folder of the manual (needed for the wording check)")
    p.add_argument("--strict", action="store_true", help="fail when the wording check cannot run")
    p.add_argument("--pass-out", help="also write the facts that passed every check to this file")
    p.set_defaults(f=cmd_audit)
    return ap


def main(argv: list[str] | None = None) -> int:
    a = parser().parse_args(argv)
    try:
        return a.f(a)
    except (BackendError, ToolError, ValueError, OSError) as e:
        _err(f"ncfacts-extract {a.cmd}: {e}")
        return 2
