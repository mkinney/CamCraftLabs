"""Drive extract, verify and audit against a fake OpenAI-compatible server and write the records that
passed, in candidates form.

The CI end-to-end step (CamCraftLabs#186): run this, then check the file it wrote with the Rust
candidates test:  FORMULAS_EXTRACT_E2E_FILE=<out> cargo test -p formulas --test candidates
The book is the synthetic two-page PDF of tests/helpers.py; the models are fake, so the run is
deterministic apart from the date. Provenance: our own test driver.
"""

from __future__ import annotations

import argparse
import os
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from tests.helpers import HAVE_POPPLER, make_pdf, start_server  # noqa: E402
from tests.test_extract import CITATION, run_cli  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True, help="where to write the records that passed verify and audit")
    args = ap.parse_args()
    if not HAVE_POPPLER:
        print("e2e: needs pdftotext and pdfinfo (poppler)", file=sys.stderr)
        return 2
    srv, url = start_server()
    os.environ.update({"NCFACTS_EXTRACT_LOCAL_BASE_URL": url, "NCFACTS_EXTRACT_LOCAL_MODEL": "small-local",
                       "NCFACTS_EXTRACT_API_BASE_URL": url, "NCFACTS_EXTRACT_API_MODEL": "big-hosted"})
    tmp = tempfile.mkdtemp(prefix="formulas-e2e-")
    try:
        pdf, work = os.path.join(tmp, "demo-book.pdf"), os.path.join(tmp, "work")
        draft, checked, passed = (os.path.join(tmp, n) for n in ("d.jsonl", "c.jsonl", "p.jsonl"))
        make_pdf(pdf)
        steps = [("extract", pdf, "--name", "demo-book", "--doc", "Demo book of shop geometry", "--work", work,
                  "--ocr", "never", "--backend", "local", "--pages", "1-2", "--citation", CITATION, "--out", draft),
                 ("verify", draft, "--work", work, "--backend", "api", "--out", checked),
                 ("audit", checked, "--work", work, "--strict", "--pass-out", passed)]
        for step in steps:
            code, err = run_cli(*step)
            if code != 0:
                print(f"e2e: {step[0]} failed ({code}): {err}", file=sys.stderr)
                return 2
        with open(passed, encoding="utf-8") as f:
            n = sum(1 for line in f if line.strip())
        if not n:
            print("e2e: no record passed verify and audit", file=sys.stderr)
            return 2
        shutil.copyfile(passed, args.out)
    finally:
        srv.shutdown()
        srv.server_close()
        shutil.rmtree(tmp, ignore_errors=True)
    print(f"e2e: {n} records passed verify and audit -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
