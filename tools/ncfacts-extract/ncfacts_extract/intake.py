"""Intake: one local PDF -> per-page text files in a local work folder, with OCR for scanned pages.

Provenance: our own pipeline (page text, OCR copy when a share of pages has no text, page-count check),
using public tools as external programs. The work folder holds page text and must never be committed.
"""

from __future__ import annotations

import datetime as dt
import hashlib
import json
import os
import tempfile

from ncfacts_extract import pdftext

INTAKE_FILE = "intake.json"


def sha256(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 22), b""):
            h.update(b)
    return h.hexdigest()


def page_path(work: str, page: int) -> str:
    return os.path.join(work, "pages", f"p{page:05d}.txt")


def raw_path(work: str, page: int) -> str:
    """Reading-order text of a page (pdftotext without -layout). Only the audit uses it: in layout text a
    sentence in one column is cut up by the other column's words on the same lines."""
    return os.path.join(work, "raw", f"p{page:05d}.txt")


def read_page(work: str, page: int, raw: bool = False) -> str:
    p = raw_path(work, page) if raw else page_path(work, page)
    if not os.path.exists(p):
        return ""
    with open(p, encoding="utf-8") as f:
        return f.read()


def load(work: str) -> dict:
    path = os.path.join(work, INTAKE_FILE)
    if not os.path.exists(path):
        raise FileNotFoundError(f"{work} is not an intake folder (no {INTAKE_FILE}); run `ncfacts-extract intake` first")
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def _texts(pdf: str, n: int, what: str) -> tuple[list[str], list[str]]:
    """Layout text and reading-order text of each page; both must have n pages."""
    pages, raw = pdftext.text_pages(pdf), pdftext.text_pages(pdf, layout=False)
    if len(pages) != n or len(raw) != n:  # never accept text with a different page count
        raise pdftext.ToolError(f"{what}: pdftotext gave {len(pages)}/{len(raw)} pages, expected {n}")
    return pages, raw


def _ocr(pdf: str, pages: list[str], raw: list[str], blank: list[int], split: int, tmp: str,
         log) -> tuple[list[str], list[str], str]:
    """Return (pages, raw, method). Prefers ocrmypdf (optionally per split part); falls back to tesseract."""
    if pdftext.have("ocrmypdf"):
        parts = pdftext.split(pdf, split, tmp) if split and len(pages) > split else [(1, len(pages), pdf)]
        new: list[str] = []
        new_raw: list[str] = []
        for a, b, part in parts:
            out = os.path.join(tmp, f"ocr-{a:05d}.pdf")
            log(f"ocrmypdf pages {a}-{b}")
            pdftext.ocrmypdf_copy(part, out)
            got, got_raw = _texts(out, b - a + 1, f"OCR copy of pages {a}-{b}")
            new += got
            new_raw += got_raw
        return new, new_raw, "ocrmypdf" + (f" split {split}" if len(parts) > 1 else "")
    if pdftext.have("tesseract") and pdftext.have("pdftoppm"):
        out, out_raw = list(pages), list(raw)
        for i in blank:
            log(f"tesseract page {i + 1}")
            out[i] = out_raw[i] = pdftext.tesseract_page(pdf, i + 1, tmp)
        return out, out_raw, "tesseract"
    log("warning: pages without text, but neither ocrmypdf nor tesseract is installed; continuing without OCR")
    return pages, raw, "none (tools missing)"


def run(pdf: str, work: str, control: str, doc: str = "", edition: str = "", ocr: str = "auto",
        split: int = 0, log=print) -> dict:
    """Intake pdf into work. ocr: auto (when >= 10% of pages lack text), always, never."""
    if not os.path.isfile(pdf):
        raise FileNotFoundError(f"no such file: {pdf}")
    os.makedirs(os.path.join(work, "pages"), exist_ok=True)
    os.makedirs(os.path.join(work, "raw"), exist_ok=True)
    n = pdftext.page_count(pdf)
    pages, raw = _texts(pdf, n, "the PDF")
    blank = pdftext.blank_pages(pages)
    want = ocr == "always" or (ocr == "auto" and blank and len(blank) >= max(1, n // 10))
    method = "none"
    if want:
        with tempfile.TemporaryDirectory(prefix="ncfacts-extract-") as tmp:
            pages, raw, method = _ocr(pdf, pages, raw, blank, split, tmp, log)
    for i, (t, r) in enumerate(zip(pages, raw), 1):
        with open(page_path(work, i), "w", encoding="utf-8") as f:
            f.write(t)
        with open(raw_path(work, i), "w", encoding="utf-8") as f:
            f.write(r)
    info = {
        "control": control, "doc": doc, "edition": edition,
        "file_name": os.path.basename(pdf),  # the name only: no local path leaves this machine
        "sha256": sha256(pdf), "pages": n, "blank_before_ocr": len(blank),
        "blank_after_ocr": len(pdftext.blank_pages(pages)), "ocr": method,
        "tools": pdftext.tool_versions(), "date": dt.date.today().isoformat(),
    }
    with open(os.path.join(work, INTAKE_FILE), "w", encoding="utf-8") as f:
        json.dump(info, f, indent=2, sort_keys=True)
    return info
