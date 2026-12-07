"""Surviving mutants -> findings in the shared form (CamCraftLabs#34), and the
summary table. Original design; the mutant line format is cargo-mutants's own
(public, MIT): `path:line:col: replace A with B in fn`."""

import re
from dataclasses import dataclass

TOOL = "mutation-check"
SOURCE_DOC = "cargo-mutants book, 'Using the results' (missed mutants)"

LINE_RE = re.compile(r"^(?P<file>[^:]+):(?P<line>\d+):(?P<col>\d+): (?P<what>.+)$")
COMPARE = {"==", "!=", "<", ">", "<=", ">="}
ARITH = {"+", "-", "*", "/", "%", "+=", "-=", "*=", "/=", "%="}
LOGIC = {"&&", "||"}
BOUNDARY = {frozenset(p) for p in (("<", "<="), (">", ">="))}


@dataclass(frozen=True)
class Mutant:
    file: str
    line: int
    col: int
    text: str  # what cargo-mutants did, as it prints it
    func: str  # the function it is in ("" when unknown)
    kind: str  # compare, boundary, arith, logic, return, negation, guard, arm, other
    old: str = ""
    new: str = ""


def parse_mutant(line: str):
    """One line of missed.txt -> Mutant, or None when it is not a mutant line."""
    m = LINE_RE.match(line.strip())
    if not m:
        return None
    text = m["what"]
    func = ""
    body = text
    if " in " in text:
        body, _, func = text.rpartition(" in ")
    kind, old, new = "other", "", ""
    swap = re.match(r"replace (\S+) with (\S+)$", body)
    ret = re.match(r"replace (.+) -> (.+) with (.+)$", body)
    if body.startswith("replace match guard with"):
        kind = "guard"
    elif body.startswith("delete match arm"):
        kind = "arm"
    elif body.startswith("delete "):
        kind, old = "negation", body[len("delete ") :]
    elif swap and swap[1] in COMPARE | ARITH | LOGIC:
        old, new = swap[1], swap[2]
        if {old, new} <= COMPARE:
            kind = "boundary" if frozenset((old, new)) in BOUNDARY else "compare"
        elif {old, new} <= LOGIC:
            kind = "logic"
        else:
            kind = "arith"
    elif ret:
        kind, old, new = "return", ret[1], ret[3]
        func = func or ret[1]
    return Mutant(m["file"], int(m["line"]), int(m["col"]), text, func, kind, old, new)


# kind -> (rule id, plain reason, fix, trade-off, fix is certain)
KINDS = {
    "compare": (
        "mutation.survived.comparison",
        "The tests pass when the comparison `{old}` is changed to `{new}`, so no test has an input where the two give a different answer. The limit that the comparison guards is not checked.",
        "Add a test with a value on each side of the limit, so that the two comparisons differ.",
        "A small test; it pins today's behaviour at the limit.",
        True,
    ),
    "boundary": (
        "mutation.survived.boundary",
        "The tests pass when `{old}` is changed to `{new}`: no test uses a value exactly at the limit. This is often an equivalent change (a value at the limit cannot occur), so check before you write a test.",
        "Add a test with the value exactly at the limit, and say in it which side is meant.",
        "A small test. If the exact value cannot occur, the change is equivalent: mark the line `#[mutants::skip]` with a comment that says why, which hides it from the check.",
        False,
    ),
    "arith": (
        "mutation.survived.arithmetic",
        "The tests pass when `{old}` is changed to `{new}`, so no test would notice a wrong formula here.",
        "Add a test whose expected value is worked out by hand from this formula, with inputs that make `{old}` and `{new}` differ (not zero, not one).",
        "A hand-worked value is a good pin, but it fixes the formula; write the working in a comment.",
        True,
    ),
    "logic": (
        "mutation.survived.logic",
        "The tests pass when `{old}` is changed to `{new}`: no test makes exactly one of the two conditions true, so each condition is not checked on its own.",
        "Add two tests: one where only the first condition holds, one where only the second holds.",
        "Two small tests; they pin the current truth table.",
        True,
    ),
    "return": (
        "mutation.survived.return-value",
        "The tests pass when the whole body of `{func}` is replaced by the value `{new}`, so no test checks what this function returns.",
        "Add a test that calls the function (directly or through its caller) and checks the result in a case where it is not `{new}`.",
        "The test may need a fixture; it pins the function's result.",
        True,
    ),
    "negation": (
        "mutation.survived.negation",
        "The tests pass when `{old}` is deleted, so no test notices that the sign or the condition is reversed.",
        "Add a test where the result is different with and without `{old}`.",
        "A small test.",
        True,
    ),
    "guard": (
        "mutation.survived.guard",
        "The tests pass when the guard of this `match` arm is always on or always off, so no test takes the arm for a case that the guard rules out.",
        "Add a test for a case that the guard accepts and one that it rejects.",
        "Two small tests; they pin the arm's condition.",
        True,
    ),
    "arm": (
        "mutation.survived.match-arm",
        "The tests pass when this `match` arm is deleted, so no test reaches the arm.",
        "Add a test whose input takes this arm and checks the result.",
        "A small test; if the arm is unreachable, remove it instead.",
        True,
    ),
    "other": (
        "mutation.survived.other",
        "The tests pass when the code is changed as `{text}`, so no test checks this line.",
        "Add a test that fails with this change: one whose result depends on this line.",
        "Depends on the line; the finding does not say what the line is for.",
        False,
    ),
}


def finding(mut: Mutant, safety: bool, crate: str, block=None) -> dict:
    """One surviving mutant -> one finding in the shared JSON form."""
    rule, why, fix, trade, sure = KINDS[mut.kind]
    fmt = {"old": mut.old, "new": mut.new, "func": mut.func, "text": mut.text}
    # Equivalent-looking mutants are notes: the user decides.
    severity = "costly" if safety and mut.kind not in ("boundary", "other") else "note"
    where = "a safety path" if safety else "a non-safety crate"
    suggestions = [
        {
            "fix": fix.format(**fmt),
            "trade_off": trade.format(**fmt),
            "confidence": "sure" if sure else "unsure",
        }
    ]
    return {
        "tool": TOOL,
        "rule_id": rule,
        "severity": severity,
        "what": f"No test fails when the code is changed as `{mut.text}` ({where}: `{crate}`).",
        "location": {
            "file": mut.file,
            "line": mut.line,
            "block": block,
            "detail": f"fn {mut.func}" if mut.func else None,
        },
        "why": {
            "text": why.format(**fmt),
            "measured": "0 tests fail with the change",
            "limit": "at least 1 test fails",
            "source": {"document": SOURCE_DOC, "page": None, "ncfact": None},
        },
        "suggestions": suggestions,
        "no_safe_suggestion": None,
    }


def removed_line(diff_text: str):
    """The source line that a cargo-mutants diff changed (its first `-` line)."""
    for ln in diff_text.splitlines():
        if ln.startswith("-") and not ln.startswith("---"):
            return ln[1:].strip() or None
    return None


def report_json(results: list) -> dict:
    """All results -> the Report object (schema version 1), safety first."""
    found = []
    for r in results:
        for mut, block in r["missed"]:
            found.append(finding(mut, r["safety"], r["crate"], block))
    found.sort(key=lambda f: (f["severity"] != "costly", f["location"]["file"], f["location"]["line"]))
    return {"schema_version": 1, "findings": found}


def summary_table(results: list) -> str:
    """The per-crate table (Markdown). A skipped crate shows its reason."""
    rows = [
        "| Crate | Safety | Mutants | Caught | Missed | Timeout | Unviable | Seconds | Note |",
        "|---|---|---|---|---|---|---|---|---|",
    ]
    for r in results:
        note = r.get("note") or ""
        rows.append(
            f"| {r['crate']} | {'yes' if r['safety'] else 'no'} | {r['total']} | {r['caught']} | "
            f"{len(r['missed'])} | {r['timeout']} | {r['unviable']} | {r['seconds']} | {note} |"
        )
    return "\n".join(rows) + "\n"
