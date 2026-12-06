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

from kgf import pdftext

INTAKE_FILE = "intake.json"


def sha256(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 22), b""):
            h.update(b)
    return h.hexdigest()


def page_path(work: str, page: int) -> str:
    return os.path.join(work, "pages", f"p{page:05d}.txt")


def read_page(work: str, page: int) -> str:
    p = page_path(work, page)
    if not os.path.exists(p):
        return ""
    with open(p, encoding="utf-8") as f:
        return f.read()


def load(work: str) -> dict:
    path = os.path.join(work, INTAKE_FILE)
    if not os.path.exists(path):
        raise FileNotFoundError(f"{work} is not an intake folder (no {INTAKE_FILE}); run `kgf intake` first")
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def _ocr(pdf: str, pages: list[str], blank: list[int], split: int, tmp: str, log) -> tuple[list[str], str]:
    """Return (pages, method). Prefers ocrmypdf (optionally per split part); falls back to tesseract per page."""
    if pdftext.have("ocrmypdf"):
        parts = pdftext.split(pdf, split, tmp) if split and len(pages) > split else [(1, len(pages), pdf)]
        new: list[str] = []
        for a, b, part in parts:
            out = os.path.join(tmp, f"ocr-{a:05d}.pdf")
            log(f"ocrmypdf pages {a}-{b}")
            pdftext.ocrmypdf_copy(part, out)
            got = pdftext.text_pages(out)
            if len(got) != b - a + 1:  # never accept a copy with a different page count
                raise pdftext.ToolError(f"OCR copy of pages {a}-{b} has {len(got)} pages")
            new += got
        return new, "ocrmypdf" + (f" split {split}" if len(parts) > 1 else "")
    if pdftext.have("tesseract") and pdftext.have("pdftoppm"):
        out = list(pages)
        for i in blank:
            log(f"tesseract page {i + 1}")
            out[i] = pdftext.tesseract_page(pdf, i + 1, tmp)
        return out, "tesseract"
    log("warning: pages without text, but neither ocrmypdf nor tesseract is installed; continuing without OCR")
    return pages, "none (tools missing)"


def run(pdf: str, work: str, control: str, doc: str = "", edition: str = "", ocr: str = "auto",
        split: int = 0, log=print) -> dict:
    """Intake pdf into work. ocr: auto (when >= 10% of pages lack text), always, never."""
    if not os.path.isfile(pdf):
        raise FileNotFoundError(f"no such file: {pdf}")
    os.makedirs(os.path.join(work, "pages"), exist_ok=True)
    pages = pdftext.text_pages(pdf)
    n = pdftext.page_count(pdf)
    if len(pages) != n:
        raise pdftext.ToolError(f"pdftotext gave {len(pages)} pages, pdfinfo says {n}")
    blank = pdftext.blank_pages(pages)
    want = ocr == "always" or (ocr == "auto" and blank and len(blank) >= max(1, n // 10))
    method = "none"
    if want:
        with tempfile.TemporaryDirectory(prefix="kgf-") as tmp:
            pages, method = _ocr(pdf, pages, blank, split, tmp, log)
    for i, t in enumerate(pages, 1):
        with open(page_path(work, i), "w", encoding="utf-8") as f:
            f.write(t)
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
