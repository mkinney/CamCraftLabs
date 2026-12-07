"""Report pages: a command-line tool run on this repository's own example inputs (CamCraftLabs#88).

Provenance: our own design. Each page shows the exact command (run from the repository root),
the exit code and the output, and the commit that built it. Inputs are files of this repository
only. A tool that needs a container, a network or a CamCraft checkout has no report page here.
"""

import re
import subprocess
import tempfile
from html import escape
from pathlib import Path

import sitelib as sl

BIN = "target/release"
EXAMPLE = "crates/nclint-web/web/example.nc"
MACHINE = "tormach-770mx"
TIMEOUT = 180


class ReportError(Exception):
    pass


def run(root: Path, argv: list[str]) -> tuple[int, str]:
    """Run one command in the repository root. Exit codes 0 and 1 are results (1 = findings);
    anything else is a failed build."""
    try:
        p = subprocess.run(
            argv, cwd=root, capture_output=True, text=True, timeout=TIMEOUT, stdin=subprocess.DEVNULL
        )
    except (OSError, subprocess.TimeoutExpired) as e:
        raise ReportError(f"{' '.join(argv)}: {e}") from e
    if p.returncode not in (0, 1):
        raise ReportError(f"{' '.join(argv)}: exit {p.returncode}\n{p.stderr[-2000:]}")
    return p.returncode, p.stdout + p.stderr


def section(title: str, shown: str, code: int, out: str) -> str:
    return (
        f"<h2>{escape(title)}</h2>\n<p><code>{escape(shown)}</code> "
        f'<span class="muted">(exit code {code})</span></p>\n{sl.pre(out.rstrip() or "(no output)")}\n'
    )


def nc_lint(root: Path, commit: str) -> str:
    sets = sorted(p.name for p in (root / "rules").glob("*.toml"))
    if not sets:
        raise ReportError("rules/ holds no rule set")
    parts = [
        "<p>The example program of the nc-lint web page (it has seeded faults), checked with each "
        "rule set in <code>rules/</code>. Each line shows the line number, the severity, the rule "
        "id and the source (manual and page) of the rule.</p>",
        f"<p>Built from commit <code>{escape(commit)}</code>. The commands run from the repository root.</p>",
    ]
    for name in sets:
        argv = [f"{BIN}/nc-lint", "lint", "--rules", f"rules/{name}", EXAMPLE]
        code, out = run(root, argv)
        parts.append(section(name.removesuffix(".toml"), " ".join(argv), code, out))
    return "\n".join(parts)


def nc_sim(root: Path, commit: str) -> str:
    a = [f"{BIN}/nc-sim", EXAMPLE, "--machine", MACHINE]
    b = [f"{BIN}/nc-sim", "rules", "--machine", MACHINE]
    parts = [f"<p>Built from commit <code>{escape(commit)}</code>. The commands run from the repository root.</p>"]
    for title, argv in (("The example program on the machine", a), ("The codes that the facts refuse", b)):
        code, out = run(root, argv)
        parts.append(section(title, " ".join(argv), code, out))
    return "\n".join(parts)


def without_catalog(text: str) -> str:
    """The case file with its [[catalog]] blocks removed: they need a CamCraft checkout."""
    blocks = re.split(r"(?m)^(?=\[\[)", text)
    return "".join(b for b in blocks if not b.startswith("[[catalog]]"))


def offset_check(root: Path, commit: str, out_dir: Path) -> str:
    cases = without_catalog((root / "lane" / "offset-check.toml").read_text(encoding="utf-8"))
    (out_dir / "cases.toml").write_text(cases, encoding="utf-8")
    with tempfile.TemporaryDirectory() as tmp:
        argv = [f"{BIN}/offset-check", "run", "--cases", str(out_dir / "cases.toml"), "--out", tmp]
        code, out = run(root, argv)
    shown = f"{BIN}/offset-check run --cases cases.toml --out offset-check-out"
    intro = (
        "<p>The generated hard cases and the seeded faults of <code>lane/offset-check.toml</code>. "
        "The CamCraft catalog case is left out (it needs a CamCraft checkout), so the page runs "
        '<a href="cases.toml">this copy of the case file</a>. Exit code 0 means that every case '
        "agrees and every seeded fault is caught.</p>"
        f"<p>Built from commit <code>{escape(commit)}</code>.</p>"
    )
    return intro + section("Report", shown, code, out)


def ncfacts(root: Path, commit: str) -> str:
    # A set merged with itself gives the claims and the coverage of each control.
    argv = [f"{BIN}/ncfacts", "merge", "data/ncfacts", "data/ncfacts", "--thin", "10"]
    code, out = run(root, argv)
    intro = (
        "<p>The control facts of <code>data/ncfacts/</code>: claims, subjects and predicates for each "
        "control. <code>THIN</code> marks a control with fewer than 10 claims. The tool merges the "
        "set with itself, so every claim matches and the coverage list is the summary.</p>"
        f"<p>Built from commit <code>{escape(commit)}</code>. The command runs from the repository root.</p>"
    )
    return intro + section("Summary", " ".join(argv), code, out)


# page id -> (title, builder). The cargo packages that must be built first: see build.sh.
REPORTS = {
    "nc-lint": ("nc-lint: rule sets on the example program", nc_lint),
    "nc-sim": ("nc-sim: the example program on the Tormach 770MX", nc_sim),
    "offset-check": ("offset-check: hard cases and seeded faults", offset_check),
    "ncfacts": ("ncfacts: control facts summary", ncfacts),
}


def build_all(root: Path, out: Path, commit: str) -> list[str]:
    done = []
    for tool_id, (title, fn) in REPORTS.items():
        d = out / tool_id
        d.mkdir(parents=True, exist_ok=True)
        body = fn(root, commit, d) if tool_id == "offset-check" else fn(root, commit)
        (d / "index.html").write_text(sl.page(title, body, commit), encoding="utf-8")
        done.append(tool_id)
    return done
