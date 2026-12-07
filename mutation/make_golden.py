"""Regenerates fixtures/report.json from the seeded cases of test_mutation.py.
Run after a change of the finding form, then read the diff:

    python3 -I mutation/make_golden.py
"""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import report
import test_mutation as t

t.GOLDEN.parent.mkdir(exist_ok=True)
t.GOLDEN.write_text(json.dumps(report.report_json(t.results()), indent=2) + "\n")
print("wrote", t.GOLDEN)
