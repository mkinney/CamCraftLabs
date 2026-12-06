"""PDF page text, OCR and splitting through external programs (poppler, ocrmypdf, tesseract, qpdf).

Provenance: our own wrappers; the tools' command-line flags come from their public manual pages.
The programs are called, never linked or vendored. The original PDF is never changed: OCR writes copies.
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess

MIN_TEXT = 25  # characters on a page below which the page counts as "no text" (a scan)


class ToolError(RuntimeError):
    pass


def have(tool: str) -> bool:
    return shutil.which(tool) is not None


def _run(args: list[str], timeout: int) -> subprocess.CompletedProcess:
    if not have(args[0]):
        raise ToolError(f"{args[0]} not found on PATH (install it, see tools/ncfacts-extract/README.md)")
    try:
        return subprocess.run(args, capture_output=True, timeout=timeout, check=False)
    except subprocess.TimeoutExpired as e:
        raise ToolError(f"{args[0]} timed out after {timeout} s") from e


def page_count(pdf: str) -> int:
    r = _run(["pdfinfo", pdf], 120)
    m = re.search(r"^Pages:\s+(\d+)", r.stdout.decode("utf-8", "replace"), re.M)
    if r.returncode or not m:
        raise ToolError("pdfinfo could not read the page count: " + r.stderr.decode("utf-8", "replace")[:200])
    return int(m.group(1))


def text_pages(pdf: str, first: int | None = None, last: int | None = None, layout: bool = True) -> list[str]:
    """Text of each page, one string per page, from pdftotext. layout=True keeps the page layout (good for
    tables, but columns interleave line by line); layout=False gives reading order (columns one after another)."""
    args = ["pdftotext"] + (["-layout"] if layout else []) + ["-enc", "UTF-8"]
    if first:
        args += ["-f", str(first)]
    if last:
        args += ["-l", str(last)]
    r = _run(args + [pdf, "-"], 1800)
    if r.returncode:
        raise ToolError("pdftotext failed: " + r.stderr.decode("utf-8", "replace")[:200])
    pages = r.stdout.decode("utf-8", errors="replace").split("\f")
    if pages and not pages[-1].strip():
        pages = pages[:-1]
    return pages


def blank_pages(pages: list[str]) -> list[int]:
    """0-based indexes of pages with (almost) no text layer."""
    return [i for i, t in enumerate(pages) if len(t.strip()) < MIN_TEXT]


def ocrmypdf_copy(pdf: str, out: str, jobs: int = 0) -> None:
    """Write a searchable copy of pdf to out. Pages that already have text are skipped."""
    jobs = jobs or max(1, (os.cpu_count() or 2) // 2)
    r = _run(["ocrmypdf", "--skip-text", "--output-type", "pdf", "--jobs", str(jobs), "-q", pdf, out], 6 * 3600)
    if r.returncode not in (0, 6):  # 6: the file already has text
        raise ToolError("ocrmypdf failed: " + r.stderr.decode("utf-8", "replace")[-300:])
    if r.returncode == 6 and not os.path.exists(out):
        shutil.copyfile(pdf, out)


def tesseract_page(pdf: str, page: int, tmp: str, dpi: int = 300) -> str:
    """OCR one page: render with pdftoppm, read with tesseract."""
    stem = os.path.join(tmp, f"p{page:05d}")
    r = _run(["pdftoppm", "-f", str(page), "-l", str(page), "-r", str(dpi), "-gray", "-png", pdf, stem], 600)
    if r.returncode:
        raise ToolError("pdftoppm failed: " + r.stderr.decode("utf-8", "replace")[:200])
    pngs = sorted(f for f in os.listdir(tmp) if f.startswith(os.path.basename(stem)) and f.endswith(".png"))
    if not pngs:
        return ""
    try:
        r = _run(["tesseract", os.path.join(tmp, pngs[-1]), "-"], 600)
    finally:
        for f in pngs:
            os.remove(os.path.join(tmp, f))
    if r.returncode:
        raise ToolError("tesseract failed: " + r.stderr.decode("utf-8", "replace")[:200])
    return r.stdout.decode("utf-8", "replace")


def split(pdf: str, chunk: int, out_dir: str) -> list[tuple[int, int, str]]:
    """Split pdf into files of at most `chunk` pages with qpdf. Returns (first, last, path) per part."""
    n = page_count(pdf)
    parts = []
    for a in range(1, n + 1, chunk):
        b = min(n, a + chunk - 1)
        path = os.path.join(out_dir, f"part-{a:05d}-{b:05d}.pdf")
        r = _run(["qpdf", "--empty", "--pages", pdf, f"{a}-{b}", "--", path], 1800)
        if r.returncode not in (0, 3):  # 3: success with warnings
            raise ToolError("qpdf split failed: " + r.stderr.decode("utf-8", "replace")[:200])
        parts.append((a, b, path))
    return parts


def tool_versions() -> dict[str, str]:
    v = {}
    for t, a in (("pdftotext", "-v"), ("ocrmypdf", "--version"), ("tesseract", "--version"), ("qpdf", "--version")):
        if not have(t):
            v[t] = "missing"
            continue
        try:
            r = subprocess.run([t, a], capture_output=True, text=True, timeout=30, check=False)
        except (subprocess.TimeoutExpired, OSError):
            v[t] = "unknown"
            continue
        lines = (r.stdout + r.stderr).strip().splitlines()
        v[t] = lines[0][:60] if lines else "unknown"
    return v
