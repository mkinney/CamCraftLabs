"""Readable report pages for the mold test parts (CamCraftLabs#428).

Provenance: our own script, after machinability_examples.py (CamCraftLabs#256). Each page is the
output of `mold render <part> --page`; this script adds the line of the page (sitelib.LINES), the build commit, a title and links, and
writes an index of the cases.

    python3 -I scripts/site/moldability_examples.py --out OUT --cli MOLD [--commit SHA]

--out   the folder to write (the site build gives <site>/moldability/examples)
--cli   the built `mold` program

The cases are those of data/mold/expected.json: a stored part (data/mold/parts/<part>.brep.json) and
its settings. The pages are made again on every site build, so they show the rules of that commit.
"""

import argparse
import json
import re
import subprocess
import sys
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import sitelib as sl  # noqa: E402
from machinability_examples import PAGE_CSS, REPO_BLOB, SVG_NS, replace_once  # noqa: E402

ROOT = HERE.parent.parent
PARTS = "data/mold/parts"
EXPECTED = "data/mold/expected.json"

# What each case is meant to show, in the order of the index. A test keeps the names equal to the
# cases of expected.json.
SHOWS = (
    ("clean", "A plate with 2 degrees of draft all round: nothing to flag."),
    ("textured", "The clean plate with a 0.05 mm deep texture: a texture needs more draft than a smooth face."),
    ("draft", "An open box with straight walls: no draft, so it drags and sticks when the mold opens."),
    ("undercut", "The open box with a window in one side: the mold cannot pull out of the window."),
    ("slide", "The same box with a slide that leaves the window sideways: the part can be made, at the cost of a slide."),
    ("strip", "A square tube with a low bead round it: an undercut small enough to push off in polypropylene."),
    ("wall", "An open box with walls of 0.5 mm: too thin for the plastic to fill."),
    ("wall_uniform", "A plate that steps from 3 mm to 2 mm: the wall changes too fast."),
    ("thick", "A 2 mm plate with a solid block on it: a thick section that sinks or leaves a void."),
    ("rib", "A plate with a rib as thick as the plate and 12 mm high: a rib too thick and too tall."),
    ("boss", "A plate with a boss round a small hole: the wall of the boss is too thick."),
    ("hole_edge", "A plate with a hole 4 mm from its edge: the weld line behind the hole sits in a web narrower than the hole."),
    ("cast-clean", "The clean plate poured in aluminium in a permanent mold: the notes that every casting gets."),
    ("cast-boss", "The boss in aluminium in a permanent mold: a small cored hole, and sections that need a feeder."),
    ("cast-undercut", "The box with a window in bronze: the same undercut holds the casting in its mold."),
    ("cast-thick-zamak", "The thick block poured in Zamak 3 by gravity: the block needs a feeder."),
    ("cast-rib", "The plate with a rib as thick as itself in aluminium: the metal freezes last where the rib joins, and can shrink inside."),
    ("cast-draft-sand", "The straight box in a sand mold: no draft, so the pattern breaks the sand."),
    ("cast-core-sand", "The straight box cast on its side in a sand mold: the hollow needs a sand core, and the metal lifts it."),
    ("cast-wall-plaster", "The box with 0.5 mm walls in a plaster mold: the metal freezes before it fills the wall."),
)

FLAGS = {
    "pull": "--pull",
    "process": "--process",
    "material": "--material",
    "texture_depth": "--texture",
    "side_actions": "--side-action",
}


HERE_LINE = "moldability/examples"  # the entry of these pages in sitelib.LINES


def cases() -> dict[str, dict]:
    return json.loads((ROOT / EXPECTED).read_text(encoding="utf-8"))["parts"]


def flags(settings: dict) -> list[str]:
    """The command-line flags of a case's settings; a setting with no flag is an error."""
    out = []
    for key, value in settings.items():
        out += [FLAGS[key], str(value)]
    return out


def run_cli(cli: str, args: list[str]) -> str:
    """Run the mold program in the repository root (so no path outside it shows)."""
    r = subprocess.run([cli, *args], cwd=ROOT, capture_output=True, text=True, check=False)
    if r.returncode != 0:
        raise RuntimeError(f"mold {' '.join(args)} failed: {r.stderr.strip()}")
    return r.stdout


def case_page(page: str, name: str, shows: str, part: str, args: list[str], commit: str) -> str:
    """The page of `mold render --page` with the site banner, a title, what the case shows and links."""
    file = f"{part}.brep.json"
    title = f"<title>moldability example: {escape(name)} - CamCraft Labs</title>"
    page = replace_once(page, f"<title>mold: {file}</title>", title, "title")
    page = replace_once(page, "</head>", f"<style>{PAGE_CSS}</style></head>", "head")
    page = replace_once(page, "</body>", f"{sl.build_line(commit)}\n</body>", "end")
    # An SVG inside an HTML page needs no namespace attribute; without it the page names no other host.
    page = page.replace(f" {SVG_NS}", "")
    how = f" with <code>{escape(' '.join(args))}</code>" if args else " with the default settings"
    intro = (
        f"{sl.banner(HERE_LINE)}"
        '<p class="labs-nav"><a href="./">All examples</a> &middot; <a href="../">moldability page</a>'
        ' &middot; <a href="../../">All tools</a></p>\n'
        f"<h1>Mold check of the example {escape(name)}</h1>\n"
        f'<p class="shows">{escape(shows)}</p>\n'
        f'<p class="dim">Made with <code>mold render &lt;part&gt; --page</code> from the test part '
        f'<a href="{REPO_BLOB}/{PARTS}/{part}.step"><code>{part}.step</code></a>{how}. '
        "The page is made again on every build of the site, so it follows the current rules.</p>"
    )
    marker = "\0heading\0"
    page = replace_once(page, f"<h1>Mold check of {file}</h1>", marker, "heading")
    return page.replace(file, part).replace(marker, intro)


def index_page(rows: list[dict], commit: str) -> str:
    body = [
        '<p><a href="../">moldability page</a> (check your own STEP or STL file or SolidCraft design in the browser)</p>',
        f"<p>The {len(rows)} test cases of the mold checks, each made to show one kind of problem, for injection "
        "molding and for gravity casting. Each page has the part with the findings marked, and every "
        "finding with a close-up, a sketch, its reason, its sources and the fixes.</p>",
        "<table><tr><th>Case</th><th>Meant to show</th><th>Settings</th><th>Findings</th></tr>",
    ]
    for r in rows:
        settings = f"<code>{escape(' '.join(r['flags']))}</code>" if r["flags"] else "default"
        body.append(
            f'<tr><td><a href="{escape(r["name"])}.html">{escape(r["name"])}</a></td><td>{escape(r["shows"])}</td>'
            f'<td>{settings}</td><td>{escape(r["summary"])}</td></tr>'
        )
    body.append("</table>")
    body.append(
        '<p class="muted">Made with <code>scripts/site/moldability_examples.py</code> on every build of the site. '
        "The default settings are injection molding in polypropylene with the pull up. Findings are advice, "
        "not a guarantee.</p>"
    )
    return sl.page("moldability: example reports", "\n".join(body), commit, depth=2, here=HERE_LINE)


def summary_of(page: str) -> str:
    """The count of problems that a page's heading gives."""
    m = re.search(r"<h2>Findings: ([^<]+)</h2>", page)
    if m:
        return m.group(1)
    if "<p>No findings.</p>" in page:
        return "no findings"
    raise RuntimeError("the page of `mold render --page` has no count of findings; the page form changed")


def build(out: Path, cli: str, commit: str) -> list[dict]:
    """Write one page per case and the index into OUT. Returns the index rows."""
    out.mkdir(parents=True, exist_ok=True)
    known = cases()
    rows = []
    for name, shows in SHOWS:
        case = known[name]
        part = case.get("part", name)
        args = flags(case.get("settings", {}))
        page = run_cli(cli, ["render", f"{PARTS}/{part}.brep.json", "--page", *args])
        (out / f"{name}.html").write_text(case_page(page, name, shows, part, args, commit), encoding="utf-8")
        rows.append({"name": name, "shows": shows, "flags": args, "summary": summary_of(page)})
    (out / "index.html").write_text(index_page(rows, commit), encoding="utf-8")
    return rows


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--cli", required=True)
    ap.add_argument("--commit", default="")
    a = ap.parse_args(argv)
    commit = a.commit or subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True, check=False
    ).stdout.strip() or "unknown"
    if not re.fullmatch(r"[0-9a-f]{7,40}|unknown", commit):
        print(f"moldability_examples: bad commit {commit!r}", file=sys.stderr)
        return 2
    try:
        rows = build(a.out, str(Path(a.cli).resolve()), commit)
    except (RuntimeError, OSError, ValueError, KeyError) as e:
        print(f"moldability_examples: {e}", file=sys.stderr)
        return 1
    print(f"moldability_examples: {len(rows)} case pages and the index in {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
