"""Mutation check of the code that one CamCraft PR changed (CamCraftLabs#55).

    python3 -I mutation/mutation_check.py --scratch-clone DIR --head SHA --out OUT [--base SHA]
        [--list-only] [--max-mutants 60] [--pr-seconds 1200]

DIR is a scratch clone of CamCraft (never the maintainer's checkout): the
script checks out SHA there and cargo-mutants edits files in place. It writes
OUT/findings.json (the shared form, CamCraftLabs#34), OUT/summary.md and
OUT/results.json. It posts nothing. cargo-mutants (MIT/Apache) runs as a
separate program. Original design; see docs/mutation-check.md."""

import argparse
import json
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import plan  # noqa: E402
import report  # noqa: E402


def run(cmd, cwd, timeout=None):
    """Runs a command; returns (code, stdout, timed_out)."""
    try:
        p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout)
        return p.returncode, p.stdout, False
    except subprocess.TimeoutExpired as e:
        out = e.stdout.decode() if isinstance(e.stdout, bytes) else (e.stdout or "")
        return -1, out, True


def git(repo, *args):
    code, out, _ = run(["git", *args], repo)
    if code != 0:
        raise SystemExit(f"git {' '.join(args)} failed in {repo}")
    return out


def read_lines(path: Path) -> list:
    return [x for x in path.read_text().splitlines() if x.strip()] if path.exists() else []


def mutant_diff(out: Path, mut) -> str:
    """The text of cargo-mutants's diff for one mutant ('' when missing)."""
    stem = mut.file.replace("/", "__")
    f = out / "mutants.out" / "diff" / f"{stem}_line_{mut.line}_col_{mut.col}.diff"
    return f.read_text() if f.exists() else ""


def check_crate(repo, crate, files, base, head, limits, out, deadline, list_only):
    """Plans and (unless list_only) runs cargo-mutants for one crate."""
    res = {
        "crate": crate, "safety": plan.is_safety(crate), "total": 0, "caught": 0,
        "timeout": 0, "unviable": 0, "missed": [], "seconds": 0, "note": "",
    }
    pkg = plan.package_name((repo / "crates" / crate / "Cargo.toml").read_text())
    if not pkg:
        res["note"] = "no package name in Cargo.toml"
        return res
    _, users, _ = run(["git", "grep", "-l", "-F", plan.PRIVATE_DATA, "HEAD", "--", f"crates/{crate}"], repo)
    if users.strip():
        res["note"] = "skipped: " + plan.private_data_reason(users)
        return res
    paths = [f[0] for f in files]
    diff = git(repo, "diff", base, head, "--", *paths)
    diff_file = out / f"{crate}.diff"
    diff_file.write_text(diff)
    lines = sum(f[1] + f[2] for f in files)
    _, listing, _ = run(["cargo", "mutants", "--list", "--in-diff", str(diff_file), "-p", pkg], repo)
    res["total"] = len([x for x in listing.splitlines() if x.strip()])
    why = plan.skip_reason(lines, res["total"], limits)
    if why:
        res["note"] = "skipped: " + why
        return res
    if list_only:
        res["note"] = "listed only"
        return res
    left = deadline - time.monotonic()
    if left < 30:
        res["note"] = "skipped: the time of this PR is used up"
        return res
    mout = out / crate
    cmd = [
        "nice", "-n", "10", "cargo", "mutants", "--in-place", "--in-diff", str(diff_file), "-p", pkg,
        "--timeout-multiplier", str(limits.timeout_multiplier),
        "--minimum-test-timeout", str(limits.min_test_timeout), "--output", str(mout),
    ]
    start = time.monotonic()
    code, _, timed_out = run(cmd, repo, timeout=left)
    res["seconds"] = round(time.monotonic() - start)
    git(repo, "checkout", "-q", "-f", "--detach", head)  # undo a half-done edit
    sub = mout / "mutants.out"
    missed = [report.parse_mutant(x) for x in read_lines(sub / "missed.txt")]
    res["missed"] = [(m, report.removed_line(mutant_diff(mout, m))) for m in missed if m]
    res["caught"] = len(read_lines(sub / "caught.txt"))
    res["timeout"] = len(read_lines(sub / "timeout.txt"))
    res["unviable"] = len(read_lines(sub / "unviable.txt"))
    done = res["caught"] + res["timeout"] + res["unviable"] + len(res["missed"])
    if timed_out:
        res["note"] = f"stopped at the time limit: {done} of {res['total']} tested"
    elif code in (2, 4):
        res["note"] = "baseline failed or cargo-mutants error (exit %d); see %s" % (code, mout)
    return res


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--scratch-clone", required=True, help="a scratch clone of CamCraft; it is modified")
    ap.add_argument("--head", required=True)
    ap.add_argument("--base", help="default: first parent of head")
    ap.add_argument("--out", required=True)
    ap.add_argument("--list-only", action="store_true", help="count the mutants; run no tests")
    d = plan.Limits()
    ap.add_argument("--max-mutants", type=int, default=d.max_mutants)
    ap.add_argument("--max-diff-lines", type=int, default=d.max_diff_lines)
    ap.add_argument("--pr-seconds", type=int, default=d.pr_seconds)
    a = ap.parse_args(argv)
    repo, out = Path(a.scratch_clone).resolve(), Path(a.out).resolve()
    out.mkdir(parents=True, exist_ok=True)
    if git(repo, "status", "--porcelain").strip():
        raise SystemExit(f"{repo} has changes; use a clean scratch clone")
    base = a.base or a.head + "^1"
    # The maintainer's models are not used: they are never checked out.
    git(repo, "sparse-checkout", "set", "--no-cone", "/*", f"!/{plan.PRIVATE_DATA}/")
    git(repo, "checkout", "-q", "-f", "--detach", a.head)
    if (repo / plan.PRIVATE_DATA).exists():
        raise SystemExit(f"{repo / plan.PRIVATE_DATA} exists; this check must not use it")
    limits = plan.Limits(a.max_mutants, a.max_diff_lines, a.pr_seconds)
    crates = plan.touched_crates(git(repo, "diff", "--numstat", base, a.head))
    deadline = time.monotonic() + limits.pr_seconds
    results = [
        check_crate(repo, c, crates[c], base, a.head, limits, out, deadline, a.list_only)
        for c in plan.order(crates)
    ]
    (out / "findings.json").write_text(json.dumps(report.report_json(results), indent=2) + "\n")
    (out / "summary.md").write_text(report.summary_table(results))
    slim = [{**r, "missed": [m[0].text for m in r["missed"]]} for r in results]
    (out / "results.json").write_text(json.dumps(slim, indent=2) + "\n")
    print((out / "summary.md").read_text())
    return 0


if __name__ == "__main__":
    sys.exit(main())
