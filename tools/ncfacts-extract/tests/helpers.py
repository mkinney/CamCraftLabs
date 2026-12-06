"""Test helpers: a tiny synthetic two-page "manual" PDF and fake backends.

Provenance: our own text about an invented control ("Demo-1"); the PDF is written by hand from the
public PDF 1.4 file structure (objects, xref table, trailer). No real manual is used.
"""

from __future__ import annotations

import json
import re
import shutil

# An invented control. Wording written for these tests only.
PAGES = [
    ["DEMO-1 CONTROL PROGRAMMING NOTES",
     "G83 is the peck drilling cycle in modal group 09.",
     "The Q word gives the depth of each peck as an incremental positive value.",
     "G80 cancels any active canned cycle and returns to rapid mode."],
    ["DEMO-1 PARAMETERS AND DWELL",
     "Parameter 1201 bit 0 selects how a number without a decimal point is read.",
     "G04 needs a P word that holds the dwell time in milliseconds.",
     "A dwell longer than 99999 milliseconds raises alarm 104."],
]

HAVE_POPPLER = bool(shutil.which("pdftotext") and shutil.which("pdfinfo"))


def _esc(s: str) -> str:
    return s.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")


# A two-column page: the left sentence runs over two lines while the right column fills the same lines.
COLUMN_LEFT = ["The spindle override switch has no effect while",
               "a rigid tapping cycle is active on this control."]
COLUMN_RIGHT = ["Alarm 210 tells the operator",
                "that the feed is out of range."]


def _block(x: int, lines: list[str]) -> str:
    return f"BT /F1 11 Tf 14 TL {x} 720 Td " + " ".join(f"({_esc(t)}) Tj T*" for t in lines) + " ET"


def make_pdf(path: str, pages: list[list[str]] = PAGES, right: list[list[str]] | None = None) -> None:
    """Write a minimal text PDF: one page per list, one line per string (Helvetica 11 pt).
    right: optional second column per page, set at the same heights as the first."""
    n = len(pages)
    page_ids = [4 + 2 * i for i in range(n)]
    objs = {
        1: b"<< /Type /Catalog /Pages 2 0 R >>",
        2: ("<< /Type /Pages /Kids [%s] /Count %d >>" % (" ".join(f"{p} 0 R" for p in page_ids), n)).encode(),
        3: b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
    }
    for i, lines in enumerate(pages):
        body = _block(72, lines) + (" " + _block(340, right[i]) if right and right[i] else "")
        stream = body.encode("latin-1")
        objs[page_ids[i]] = (f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R"
                             f" >> >> /Contents {page_ids[i] + 1} 0 R >>").encode()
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
    out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (size, xref)
    with open(path, "wb") as f:
        f.write(out)


# What a well-behaved extractor answers for each page of PAGES (our own words, not the page's).
EXTRACT_ANSWERS = {
    1: [{"subject": "G83", "predicate": "is_a", "object": "peck drilling cycle"},
        {"subject": "G83", "predicate": "in_modal_group", "object": "09"},
        {"subject": "G83 Q", "predicate": "word_meaning", "object": "incremental depth per peck",
         "note": "always given as a positive number"},
        {"subject": "G80", "predicate": "cancels", "object": "canned cycle"}],
    2: [{"subject": "G04 P", "predicate": "unit_of", "object": "ms"},
        {"subject": "P1201#0", "predicate": "parameter_controls", "object": "reading of numbers without a point"},
        {"subject": "G04", "predicate": "alarm_if", "object": "dwell over 99999 ms", "note": "alarm 104"},
        {"subject": "G04", "predicate": "not_a_predicate", "object": "x"}],
}


def page_of(user: str) -> int:
    m = re.search(r"^Page (\d+):", user, re.M)
    return int(m.group(1)) if m else 0


class FakeBackend:
    """Answers like a model would, from a function of (system, user)."""

    def __init__(self, ident: str, answer):
        self.ident, self.answer, self.calls = ident, answer, []

    def complete(self, system: str, user: str) -> str:
        self.calls.append((system, user))
        return self.answer(system, user)


def fake_extractor(ident: str = "fake-a@test") -> FakeBackend:
    return FakeBackend(ident, lambda s, u: "```json\n" + json.dumps({"facts": EXTRACT_ANSWERS.get(page_of(u), [])})
                       + "\n```")


def fake_verifier(ident: str = "fake-b@test", rule=None) -> FakeBackend:
    """rule(fact dict) -> check dict without id; default: every fact passes."""
    rule = rule or (lambda f: {"verdict": "yes"})

    def answer(system: str, user: str) -> str:
        listing = json.loads(user.split("Facts:\n", 1)[1].split("\n\n", 1)[0])
        return json.dumps({"checks": [{"id": f["id"], **rule(f)} for f in listing]})
    return FakeBackend(ident, answer)
