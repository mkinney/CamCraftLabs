"""Test helpers: a synthetic two-page "book" of shop geometry and a fake OpenAI-compatible server.

Provenance: our own text about invented pages, written for these tests only; no real book is used.
The PDF writer is ncfacts-extract's test helper (tools/ncfacts-extract/tests/helpers.py), loaded by path.
"""

from __future__ import annotations

import importlib.util
import json
import os
import re
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
GOLDEN = os.path.join(HERE, "golden", "demo-book.draft.jsonl")

_spec = importlib.util.spec_from_file_location(
    "ncfacts_test_helpers", os.path.join(REPO, "tools", "ncfacts-extract", "tests", "helpers.py"))
_nc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_nc)
HAVE_POPPLER = _nc.HAVE_POPPLER

# The synthetic book. Wording written for these tests only.
PAGES = [
    ["DEMO BOOK OF SHOP GEOMETRY, PAGE ONE",
     "When a round arc gets cut as a row of short straight lines,",
     "the widest gap between one straight line and the arc is e = r(1 - cos(t/2)),",
     "where r is the radius of the arc and t is the angle that one line spans."],
    ["DEMO BOOK OF SHOP GEOMETRY, PAGE TWO",
     "The spindle turns at n = 1000 V / (pi D) revolutions each minute,",
     "for a surface speed V in metres each minute and a cutter of diameter D in millimetres.",
     "This page also warns the reader to wear safety glasses near the machine."],
]

# A sentence of page 1 that a careless model might copy into a field.
COPIED = "where r is the radius of the arc and t is the angle that one line spans"

# What the fake model answers for each page: good records, plus items the extractor must refuse or trim.
ANSWERS = {
    1: [{"id": "chord-gap", "name": "Largest gap between an arc and one of the straight chords that replace it",
         "relation": "e = r*(1 - cos(t/2))", "inverse": "",
         "variables": [{"sym": "r", "meaning": "arc radius", "unit": "mm"},
                       {"sym": "t", "meaning": "angle one chord spans at the centre", "unit": "rad"},
                       {"sym": "e", "meaning": "largest gap from chord to arc", "unit": "mm"}],
         "valid": "r > 0; 0 <= t <= 2*pi",
         "properties": ["e rises with t on [0, pi]", "e(0) = 0"],
         "quote": PAGES[0][2], "page": 7},  # extra fields: dropped, never written
        {"id": "chord-gap-copied", "name": "Chord gap again",
         "relation": "e = r*(1 - cos(t/2))",
         "variables": [{"sym": "r", "meaning": "radius", "unit": "mm"},
                       {"sym": "t", "meaning": "angle", "unit": "rad"},
                       {"sym": "e", "meaning": "gap", "unit": "mm"}],
         "valid": COPIED, "properties": []}],  # copies the page: refused
    2: [{"id": "spindle-from-surface-speed", "name": "Spindle speed from surface speed and cutter diameter",
         "relation": "n = 1000*V/(pi*D)", "inverse": "V = pi*D*n/1000",
         "variables": [{"sym": "n", "meaning": "spindle speed", "unit": "rev/min"},
                       {"sym": "V", "meaning": "surface speed", "unit": "m/min"},
                       {"sym": "D", "meaning": "cutter diameter", "unit": "mm"}],
         "valid": "V > 0, D > 0", "properties": ["n halves when D doubles"]},
        {"id": "spindle-latex", "name": "Spindle speed in LaTeX",
         "relation": "n = \\frac{1000 V}{\\pi D}",
         "variables": [{"sym": "n", "meaning": "spindle speed", "unit": "rev/min"}],
         "valid": "V > 0", "properties": []}],  # not our notation: refused
}


def make_pdf(path: str) -> None:
    _nc.make_pdf(path, PAGES)


def write_intake(work: str, pages=PAGES) -> None:
    """A hand-made intake folder in ncfacts-extract's layout (no PDF tools needed)."""
    from ncfacts_extract import intake
    os.makedirs(os.path.join(work, "pages"))
    os.makedirs(os.path.join(work, "raw"))
    with open(os.path.join(work, intake.INTAKE_FILE), "w", encoding="utf-8") as f:
        json.dump({"control": "demo-book", "doc": "Demo book of shop geometry", "pages": len(pages)}, f)
    for i, lines in enumerate(pages, 1):
        for p in (intake.page_path(work, i), intake.raw_path(work, i)):
            with open(p, "w", encoding="utf-8") as f:
                f.write("\n".join(lines) + "\n")


def page_of(user: str) -> int:
    m = re.search(r"^Page (\d+):", user, re.M)
    return int(m.group(1)) if m else 0


def page_text_of(user: str) -> str:
    return user.split("-----\n", 1)[1].rsplit("\n-----", 1)[0]


def echo_items(text: str) -> list[dict]:
    """Records that each copy the page into one field only, so each field's guard is tested on its own.
    The id, unit and symbol copies join the page words with '-' or '_' so they pass the shape checks."""
    ws = re.findall(r"[a-z0-9]+", text.lower())
    slug, sym = "-".join(ws), "p_" + "_".join(ws)
    base = {"id": "echo", "name": "x from y", "relation": "x = y", "inverse": "",
            "variables": [{"sym": "x", "meaning": "out", "unit": "mm"}, {"sym": "y", "meaning": "in", "unit": "mm"}],
            "valid": "always", "properties": [], "page_text": text}
    copies = [{"name": text}, {"valid": text}, {"properties": [text]}, {"id": slug},
              {"variables": [{"sym": "x", "meaning": text, "unit": "mm"}, base["variables"][1]]},
              {"variables": [{"sym": "x", "meaning": "out", "unit": slug}, base["variables"][1]]},
              {"relation": f"x = {sym}",
               "variables": [base["variables"][0], {"sym": sym, "meaning": "in", "unit": "mm"}]}]
    return [base | c for c in copies]


GOLDEN_CHECKED = os.path.join(HERE, "golden", "demo-book.candidates.jsonl")
# The fix the fake verifier makes to the spindle record: a sharper `valid` and one more property.
SPINDLE_FIX = {"valid": "V > 0 and D > 0", "properties": ["n halves when D doubles", "n rises in step with V"]}


def verify_checks(model: str, user: str) -> list[dict]:
    """What a fake verifier answers. "dropper" drops every record; "copier" "fixes" each record by
    copying a page sentence into `valid`; any other model passes chord-gap as it is, fixes the spindle
    record, and drops everything else."""
    listing = json.loads(user.split("\n")[1])
    out = []
    for item in listing:
        rid = item["record"]["id"]
        if model == "dropper":
            out.append({"n": item["n"], "verdict": "drop"})
        elif model == "copier":
            out.append({"n": item["n"], "verdict": "fixed", "fix": {"valid": COPIED}})
        elif rid == "chord-gap":
            out.append({"n": item["n"], "verdict": "yes", "fix": {}, "too_close": False})
        elif rid == "spindle-from-surface-speed":
            out.append({"n": item["n"], "verdict": "fixed", "fix": SPINDLE_FIX, "too_close": False})
        else:
            out.append({"n": item["n"], "verdict": "drop"})
    return out


class FakeModel(BaseHTTPRequestHandler):
    """An OpenAI-compatible /chat/completions server. Model "echo" copies the page into every field;
    model "broken" answers HTTP 500; any other model answers ANSWERS for the page. A verify request
    (its system prompt starts "You check formula records") gets verify_checks."""

    def log_message(self, *a):
        pass

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        if body["model"] == "broken":
            self.send_response(500)
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        user = body["messages"][1]["content"]
        if body["messages"][0]["content"].startswith("You check formula records"):
            answer = {"checks": verify_checks(body["model"], user)}
        elif body["model"] == "echo":
            answer = {"formulas": echo_items(page_text_of(user))}
        else:
            answer = {"formulas": ANSWERS.get(page_of(user), [])}
        data = json.dumps({"choices": [{"message": {"role": "assistant",
                                                    "content": json.dumps(answer)}}]}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


def start_server() -> tuple[ThreadingHTTPServer, str]:
    srv = ThreadingHTTPServer(("127.0.0.1", 0), FakeModel)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv, f"http://127.0.0.1:{srv.server_address[1]}/v1"
