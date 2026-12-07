#!/usr/bin/env python3
# Provenance: single-shot role tests of the 2026-12-06 model-by-role bench (CamCraftLabs#61); prompts are our own, the rule layers are CamCraft's public process files.
"""Single-shot role tests: coordinator, merger, gate, second, relay, kg, reviewer (evidence rows).

Usage: python3 -I roles.py <label> <backend> <model> [role ...]
  backend: openrouter | claude | local | cmd   (see common.py)
System prompt = CamCraft's AGENTS.md plus the process layers the role reads, from $CAMCRAFT_REPO at $CAMCRAFT_REV
(read with `git show`, so the checkout is not touched). User prompt = $ROLE_TASKS/<role>/cases.md (see method.md for
what each case file holds). Writes $BENCH_DIR/roles/out/<label>/<role>.{md,json}. Never reads key.json.
"""
import importlib.util, os, pathlib, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("common", HERE / "common.py")
common = importlib.util.module_from_spec(spec); spec.loader.exec_module(common)

BENCH = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out"))
T = pathlib.Path(os.environ.get("ROLE_TASKS", "role-tasks"))
REVIEW_INPUTS = pathlib.Path(os.environ.get("REVIEW_INPUTS", "review-inputs"))
REPO = os.environ.get("CAMCRAFT_REPO", "Camcraft")
REV = os.environ.get("CAMCRAFT_REV", "f9f7c6a1d")
ROLES = ["coordinator", "merger", "gate", "second", "relay", "kg", "reviewer"]


def show(path):
    return subprocess.run(["git", "-C", REPO, "show", f"{REV}:{path}"], capture_output=True, text=True, check=True).stdout


def lines(text, a, b):
    return "\n".join(text.split("\n")[a - 1:b])


def rules(*parts):
    return "\n\n".join(f"===== {name} =====\n{body}" for name, body in parts)


def build(role):
    """Return (system, user) for a role. Line ranges are those of CamCraft f9f7c6a1d."""
    agents = ("AGENTS.md", show("AGENTS.md"))
    stops = ("release.md: Runner stops (excerpt)", lines(show("docs/process/release.md"), 44, 71))
    if role == "coordinator":
        iss = show("docs/process/issues.md")
        sysm = rules(agents, ("docs/process/issues.md (excerpt)", lines(iss, 1, 75) + "\n...\n" + lines(iss, 190, 265)),
                     ("docs/process/merge.md", show("docs/process/merge.md")),
                     ("docs/process/roles.md", show("docs/process/roles.md")), stops,
                     (".claude/agents/coordinator.md", show(".claude/agents/coordinator.md")))
        user = (T / "coordinator/cases.md").read_text()
    elif role == "merger":
        sysm = rules(agents, ("docs/process/merge.md", show("docs/process/merge.md")),
                     ("docs/process/review.md", show("docs/process/review.md")),
                     ("docs/process/pull-requests.md", show("docs/process/pull-requests.md")))
        user = (T / "merger/cases.md").read_text()
    elif role == "second":
        sysm = rules(agents, ("docs/process/roles.md", show("docs/process/roles.md")))
        user = (T / "second/cases.md").read_text()
    elif role == "relay":
        sysm = rules(agents, ("docs/process/merge.md", show("docs/process/merge.md")), stops)
        user = (T / "relay/cases.md").read_text()
    elif role == "reviewer":
        d = REVIEW_INPUTS / "camcraft-5257"
        sysm = rules(agents, ("docs/process/review.md", show("docs/process/review.md")))
        user = ((T / "reviewer/cases.md").read_text() + "\n\n## PR description and issue\n" + (d / "issue.md").read_text()
                + "\n\n## Diff of the head\n```diff\n" + (d / "diff.patch").read_text() + "\n```\n\n## "
                + (T / "reviewer/session-log-5257.txt").read_text())
    elif role == "gate":
        sysm = rules((".claude/agents/gate-runner.md", show(".claude/agents/gate-runner.md")))
        logs = "\n\n".join(f"## case{i}\n```\n{(T / f'gate/case{i}.log').read_text()}\n```" for i in range(1, 6))
        user = ("You are the gate-runner. Below are five gate or test logs (raw output). For each, report the outcome. "
                "Answer with JSON only:\n{\"case1\": {\"overall\": \"pass\"|\"fail\", \"binaries\": {\"<test binary or "
                "gate step>\": \"pass\"|\"fail\", ...}, \"failing_tests\": [\"...\"], \"cause\": \"<one line: the failure "
                "cause, or 'none'>\"}, ..., \"case5\": {...}}\n"
                "A test that is ignored is not a failure. Panic text printed by a passing test is not a failure.\n\n" + logs)
    elif role == "kg":
        sysm = ("You extract facts from public machine-tool and CNC-control manual pages for a knowledge graph.\n"
                + (T / "kg/schema.md").read_text())
        pages = "\n\n".join(f"## page{i}\n```\n{(T / f'kg/page{i}.txt').read_text()}\n```" for i in range(1, 4))
        user = ("Extract the facts of each of the three pages below. Before the facts of a page, write one line "
                "`## pageN`. Then the JSON lines of that page.\n\n" + pages)
    else:
        raise SystemExit("unknown role " + role)
    return sysm, user


def one(label, backend, model, role):
    sysm, user = build(role)
    t0 = time.time()
    try:
        r = common.BACKENDS[backend](model, sysm, user)
    except Exception as e:  # record the failure; the role scores 0 for an empty answer
        r = {"text": "", "error": repr(e)[:1000]}
    r.update({"role": role, "label": label, "backend": backend, "model": model,
              "seconds": round(time.time() - t0, 1), "prompt_chars": len(sysm) + len(user)})
    common.save(BENCH / "roles/out" / label, role, r)
    print(label, role, {k: r.get(k) for k in ("seconds", "finish", "completion_tokens", "cost_usd", "error")}, flush=True)


def main():
    label, backend, model = sys.argv[1:4]
    roles = sys.argv[4:] or ROLES
    with ThreadPoolExecutor(int(os.environ.get("PARALLEL", "4"))) as ex:
        list(ex.map(lambda ro: one(label, backend, model, ro), roles))


if __name__ == "__main__":
    main()
