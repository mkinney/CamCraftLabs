"""Parity of the machinability SolidCraft plugin with the CLI on their defaults
(CamCraftLabs#309), run by `plugin_ci.py parity`. Split from plugin_ci.py to keep each file
short. Original code.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from plugin_ci import first_json, run, summary  # noqa: E402

# The parts whose plugin rating with no settings must be the CLI's with no flags: the demo part
# of CamCraftLabs#267 and the owner's slot plate.
PARITY_PARTS = ["machinability_demo", "slot_plate"]


def parity_expect(analysis):
    """The plugin's reply with no settings must hold the CLI's whole result with no flags: the
    summary and each finding's rule and severity, in the CLI's order, and the deductions."""
    s = summary(analysis)
    s["findings"] = [{"rule_id": f["rule_id"], "severity": f["severity"]}
                     for f in analysis["report"]["findings"]]
    if "deductions" in analysis:
        s["deductions"] = [{"rule_id": d["rule_id"], "count": d["count"], "points": d["points"]}
                           for d in analysis["deductions"]]
    return s


def parity_case(name, expect):
    return {
        "entry": "rate",
        "description": f"Parity (CamCraftLabs#309): {name} rated with no settings gives the CLI's result with no flags",
        "design": f"parity-{name}.sc",
        "params": {},
        "expect": {"reply": {"result": expect}},
    }


def make_parity_cases(scripts, cli, solidcraft, tests):
    for name in PARITY_PARTS:
        design = os.path.join(tests, f"parity-{name}.sc")
        run([solidcraft, "run", os.path.join(scripts, f"{name}.json"), "--save", design])
        expect = parity_expect(first_json(run([cli, "analyze", design, "--format", "json"])))
        with open(os.path.join(tests, f"parity-{name}.json"), "w", encoding="utf-8") as f:
            json.dump(parity_case(name, expect), f, indent=2)
        print(f"{name}: CLI defaults: {expect['rules']} setups {expect['setups']} score {expect['score']}")
    return []
