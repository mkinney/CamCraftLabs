"""Render public wiki (markdown) pages into one plain-text PDF for ncfacts-extract intake.

Some public manuals are wikis (the GRBL v1.1 wiki at github.com/gnea/grbl, for example).
ncfacts-extract intake reads PDFs, so this script converts the chosen wiki pages to wrapped
text lines and writes a minimal PDF 1.4 file by hand (objects, xref table, trailer -- the
same public file structure tests/helpers.py uses). The wiki text stays on your computer:
only the local PDF goes into the work folder, and only the facts leave.

Provenance: our own converter and prompt-free reflow; the PDF 1.4 structure is public.

Usage:
    python3 demo/wiki_pdf.py <wiki-dir> --out grbl-wiki.pdf \
        --pages Grbl-v1.1-Commands.md Grbl-v1.1-Configuration.md

It prints the page mapping (PDF page -> wiki file and its source lines) so a run can be
recorded and repeated: the citation page of a fact is the PDF page this script made.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
import textwrap

WIDTH = 96  # characters per wrapped line
LINES_PER_PAGE = 56
FONT = 10
LEADING = 12
TOP, LEFT = 750, 54

_FOLD = {"\u2018": "'", "\u2019": "'", "\u201c": '"', "\u201d": '"', "\u2013": "-", "\u2014": "-",
         "\u00a0": " ", "\u00b5": "u", "\u00b0": " deg", "\u00d7": "x", "\u2026": "..."}
_RULE = re.compile(r"^\s*([-*_])\s*(?:\1\s*){2,}$")
_ALIGN_ROW = re.compile(r"^\s*\|[\s:|-]+\|\s*$")
_HEAD = re.compile(r"^\s*#{1,6}\s*")
_LIST = re.compile(r"^(\s*)[-*+]\s+")
_LINK = re.compile(r"!?\[([^\]]*)\]\([^)]*\)")
_FENCE = re.compile(r"^\s*(```|~~~)")


def convert(text: str, name: str) -> list[tuple[str, str, int]]:
    """Markdown to (line, wiki page, source line number): markup removed, nothing reworded."""
    out: list[tuple[str, str, int]] = []
    fence = False
    for n, raw in enumerate(text.splitlines(), 1):
        if _FENCE.match(raw):
            fence = not fence
            continue
        line = raw.strip()
        if not line or _RULE.match(line) or (not fence and _ALIGN_ROW.match(line)):
            continue
        if line.startswith("|"):  # a table row: cells side by side, as written
            line = " | ".join(c.strip() for c in line.strip("|").split("|"))
        elif not fence:
            line = _LINK.sub(r"\1", line)
            line = _LIST.sub(r"\1- ", line)
            line = _HEAD.sub("", line)
            line = line.replace("**", "").replace("`", "")
            line = line.lstrip("> ").rstrip()
        line = "".join(_FOLD.get(c, c) for c in line)
        for piece in textwrap.wrap(line, WIDTH) or [""]:
            out.append((piece, name, n))
    return out


def _esc(s: str) -> str:
    return s.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")


def write_pdf(path: str, lines: list[str]) -> int:
    """A minimal text PDF: LINES_PER_PAGE lines per page, Helvetica. Returns the page count."""
    pages = [lines[i:i + LINES_PER_PAGE] for i in range(0, len(lines), LINES_PER_PAGE)] or [[]]
    page_ids = [4 + 2 * i for i in range(len(pages))]
    objs = {
        1: b"<< /Type /Catalog /Pages 2 0 R >>",
        2: ("<< /Type /Pages /Kids [%s] /Count %d >>"
            % (" ".join(f"{p} 0 R" for p in page_ids), len(pages))).encode(),
        3: b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
    }
    for i, lines_i in enumerate(pages):
        body = f"BT /F1 {FONT} Tf {LEADING} TL {LEFT} {TOP} Td " + " ".join(
            f"({_esc(t)}) Tj T*" for t in lines_i) + " ET"
        stream = body.encode("latin-1", "replace")
        objs[page_ids[i]] = (f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources "
                             f"<< /Font << /F1 3 0 R >> >> /Contents {page_ids[i] + 1} 0 R >>").encode()
        objs[page_ids[i] + 1] = b"<< /Length %d >>\nstream\n" % len(stream) + stream + b"\nendstream"
    out = bytearray(b"%PDF-1.4\n")
    offsets = {}
    for k in sorted(objs):
        offsets[k] = len(out)
        out += b"%d 0 obj\n" % k + objs[k] + b"\nendobj\n"
    xref = len(out)
    size = max(objs) + 1
    out += b"xref\n0 %d\n0000000000 65535 f \n" % size
    for k in range(1, size):
        out += b"%010d 00000 n \n" % offsets[k]
    out += (b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (size, xref))
    with open(path, "wb") as f:
        f.write(out)
    return len(pages)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("wiki_dir", help="a clone of the wiki (git clone https://github.com/gnea/grbl.wiki.git)")
    ap.add_argument("--pages", nargs="+", required=True, help="wiki pages to render, in citation order")
    ap.add_argument("--out", required=True, help="the PDF to write")
    args = ap.parse_args()

    lines: list[tuple[str, str, int]] = []
    for name in args.pages:
        path = os.path.join(args.wiki_dir, name)
        if not os.path.isfile(path):
            print(f"wiki_pdf: no such wiki page: {path}", file=sys.stderr)
            return 2
        with open(path, encoding="utf-8") as f:
            lines.extend(convert(f.read(), name))
    if not lines:
        print("wiki_pdf: nothing to render", file=sys.stderr)
        return 2
    pages = write_pdf(args.out, [t for t, _, _ in lines])

    # The citation mapping: a fact's pdf_page is one of these PDF pages.
    for page in range(pages):
        chunk = lines[page * LINES_PER_PAGE:(page + 1) * LINES_PER_PAGE]
        spans: dict[str, list[int]] = {}
        for _, name, src in chunk:
            spans.setdefault(name, []).append(src)
        where = ", ".join(f"{name} lines {min(v)}-{max(v)}" for name, v in spans.items())
        print(f"  pdf page {page + 1}: {where}")
    print(f"{args.out}: {pages} PDF pages from {len(args.pages)} wiki pages, {len(lines)} text lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
