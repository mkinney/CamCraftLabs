#!/usr/bin/env python3
# Provenance: PR review replay of the 2026-12-06 model-by-role bench (CamCraftLabs#61); prompt and format are our own.
"""Reviewer test: send the rules extract, the issue/PR text and the diff of the reviewed head; save the answer.

Usage: python3 -I review.py <label> <backend> <model> [pr ...]
  backend: openrouter | claude | local | cmd   (see common.py)
Reads   $REVIEW_INPUTS/<pr>/{rules.md,issue.md,diff.patch[,diff.trimmed.patch]} (built as inputs.md says).
Writes  $BENCH_DIR/review/<label>/<pr>.{md,json}.  Never reads the answer key.
A retry of an empty answer is a second run with label <label>-retry and EXTRA_JSON set to a lower effort.
"""
import importlib.util, os, pathlib, sys, time
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("common", HERE / "common.py")
common = importlib.util.module_from_spec(spec); spec.loader.exec_module(common)

BENCH = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out"))
INPUTS = pathlib.Path(os.environ.get("REVIEW_INPUTS", "review-inputs"))

SYSTEM = (
    "You are a strict, careful code reviewer for this repository. Review ONLY the given diff against the "
    "issue and the repository rules. Report real problems only; do not invent issues, do not restate the diff. "
    "Output format, exactly:\n"
    "VERDICT: clean | needs changes\n"
    "Then one line per finding:\n"
    "BLOCKER | path:line | statement\n"
    "SHOULD-FIX | path:line | statement\n"
    "NIT | path:line | statement\n"
    "Use path '-' for findings about the PR description or missing files. If there are no findings, write "
    "'NO FINDINGS'. At most 12 findings, most severe first."
)


def build_user(d: pathlib.Path) -> str:
    diff = d / "diff.trimmed.patch"
    if not diff.exists():
        diff = d / "diff.patch"
    return "\n\n".join([
        "## Repository review rules (extract)\n" + (d / "rules.md").read_text(),
        "## Issue and PR description\n" + (d / "issue.md").read_text(),
        "## Diff of the reviewed head\n```diff\n" + diff.read_text() + "\n```",
        "Review this diff now, in the output format given.",
    ])


def one(label, backend, model, outdir, pr):
    user = build_user(INPUTS / pr)
    t0 = time.time()
    try:
        r = common.BACKENDS[backend](model, SYSTEM, user)
    except Exception as e:  # record the failure; the PR counts as unanswered
        r = {"text": "", "error": repr(e)[:1000]}
    r.update({"pr": pr, "label": label, "backend": backend, "model": model, "seconds": round(time.time() - t0, 1)})
    common.save(outdir, pr, r)
    print(label, pr, {k: r.get(k) for k in ("seconds", "finish", "completion_tokens", "cost_usd", "error")}, flush=True)


def main():
    label, backend, model = sys.argv[1:4]
    prs = sys.argv[4:] or sorted(p.name for p in INPUTS.iterdir() if p.is_dir())
    outdir = BENCH / "review" / label
    with ThreadPoolExecutor(int(os.environ.get("PARALLEL", "1"))) as ex:
        list(ex.map(lambda pr: one(label, backend, model, outdir, pr), prs))


if __name__ == "__main__":
    main()
