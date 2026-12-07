"""Drive the whole CLI against a fake OpenAI-compatible server and write the verified file.

The CI end-to-end step (CamCraftLabs#6): run this, then load the file it wrote with the Rust
loader:  NCFRACTS_EXTRACT_E2E_FILE=<out> cargo test -p ncfacts --test extract_bridge
The manual is the synthetic two-page demo control (tests/helpers.py); the models are fake, so
the run is deterministic. Provenance: our own test driver.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from ncfacts_extract import adapter  # noqa: E402
from tests.helpers import HAVE_POPPLER, make_pdf  # noqa: E402
from tests.test_cli import run_cli, start_server  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True, help="where to write the verified ncfacts v0 file")
    args = ap.parse_args()
    if not HAVE_POPPLER:
        print("e2e: needs pdftotext and pdfinfo (poppler)", file=sys.stderr)
        return 2

    srv, url = start_server()
    env = {"NCFACTS_EXTRACT_LOCAL_BASE_URL": url, "NCFACTS_EXTRACT_LOCAL_MODEL": "small-local",
           "NCFACTS_EXTRACT_API_BASE_URL": url, "NCFACTS_EXTRACT_API_MODEL": "big-hosted"}
    os.environ.update(env)
    tmp = tempfile.mkdtemp(prefix="ncfacts-e2e-")
    try:
        pdf, work = os.path.join(tmp, "demo.pdf"), os.path.join(tmp, "work")
        make_pdf(pdf)
        cwd = os.getcwd()
        os.chdir(tmp)  # the default output name (<control>.jsonl) is relative to the working directory
        try:
            code, _, err = run_cli("extract", pdf, "--control", "demo-1", "--doc", "DEMO-1 notes",
                                   "--work", work, "--ocr", "never", "--backend", "local")
            if code != 0:
                print(f"e2e: extract failed: {err}", file=sys.stderr)
                return 2
            code, _, err = run_cli("verify", "demo-1.facts.jsonl", "--work", work, "--backend", "api")
            if code != 0:
                print(f"e2e: verify failed: {err}", file=sys.stderr)
                return 2
            code, out, err = run_cli("audit", "demo-1.jsonl", "--work", work, "--strict")
            if code != 0:
                print(f"e2e: audit failed ({code}): {out}{err}", file=sys.stderr)
                return 2
        finally:
            os.chdir(cwd)
        facts = list(adapter.read_jsonl(os.path.join(tmp, "demo-1.jsonl")))
        shutil.copyfile(os.path.join(tmp, "demo-1.jsonl"), args.out)
    finally:
        srv.shutdown()
        srv.server_close()
        shutil.rmtree(tmp, ignore_errors=True)
    print(f"e2e: {len(facts)} verified ncfacts v0 facts, audit clean -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
