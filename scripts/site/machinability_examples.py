"""Readable report pages for the SolidCraft example parts of machinability (CamCraftLabs#256).

Provenance: our own script. Each page is the output of `machinability render <part> --page`; this
script adds the line of the page (sitelib.LINES), the build commit, a title and links, and writes an index of the parts.

    python3 -I scripts/site/machinability_examples.py --out OUT --cli MACHINABILITY [--commit SHA]
                                                      [--from-designs]

--out           the folder to write (the site build gives <site>/machinability/examples)
--cli           the built `machinability` program
--from-designs  read each part from its SolidCraft design `tools/solidcraft-parts/designs/<name>.sc`
                (needs SolidCraft headless and the STEP reader; see docs/machinability.md). Without
                it each part is read from the stored output of that design,
                `data/machinability/solidcraft/<name>.brep.json`, which CI checks against the
                design's expected findings. The site build uses the stored output, so it needs no
                SolidCraft; both give the same page (MACHINABILITY_SOLIDCRAFT_TESTS=1 test).

The pages are made again on every site build, so they always show the rules of that commit.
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

ROOT = HERE.parent.parent
DESIGNS = "tools/solidcraft-parts/designs"
STORED = "data/machinability/solidcraft"
REPO_BLOB = "https://github.com/mkinney/CamCraftLabs/blob/main"

# The example parts, in the order of the test-part table of docs/machinability.md, with what each is
# meant to show. A test keeps this list equal to the designs in DESIGNS.
PARTS = (
    ("clean", "A plain block with nothing to flag: the score a part gets when every check passes."),
    ("sharp_corner", "A square pocket: four inside corners with no radius, which a round cutter cannot cut."),
    ("undercut", "A closed T-slot: faces that no tool direction of a 3-axis mill reaches."),
    ("deep_slot", "A slot 3 mm wide and 20 mm deep: too deep for its width, with deep inside radii."),
    ("thin_wall", "A rib 1 mm thick and 15 mm high: a wall that bends away from the cutter."),
    ("deep_hole", "A blind hole of 4 mm, 24 mm deep with a flat bottom: deeper than a plain drill likes."),
    ("odd_hole", "A 6.3 mm hole on a 20 degree ramp: not a common drill size, started on a slanted face."),
    ("three_setups", "Features on three sides: the part has to be clamped three times (+Z, -Y, +X)."),
    ("small_features", "Engraving 0.6 mm wide: grooves narrower than the smallest tool."),
    ("thin_tube", "A tube with a 0.5 mm wall, 20 mm high: a round wall too thin to cut."),
    (
        "slot_plate",
        "A 4 mm plate with 18 through-slots and square corners: 72 sharp inside corners for Apply fix, "
        "and the plate is a thin wall on its side.",
    ),
    (
        "loft_boss",
        "A lofted boss from a rounded rectangle up to a circle: the top reaches its freeform (B-spline) "
        "walls, but they are finished in 3D with a ball end mill in many small passes, a costly cycle.",
    ),
    (
        "loft_overhang",
        "A lofted boss that widens upwards: its freeform (B-spline) walls lean out over the block. The "
        "block top is cut from the top, the walls from the four sides (five setups, each named with its "
        "faces and its vise faces, and a lollipop cutter or a rotary axis suggested first), no tool "
        "from the top reaches the part of the block top under the overhang, and the walls are finished "
        "in 3D in many small passes.",
    ),
    (
        "spline_logo",
        "A raised logo whose outline is a fit-point spline: freeform (B-spline) walls straight along the "
        "tool, cut by the side of an end mill, with nothing to flag.",
    ),
    (
        "edge_round",
        "A stepped block with outside rounds and a chamfer on its top edges: the 1/8 in round is a note "
        "(a stock corner-rounding end mill, one pass per edge), the R7 round is costly (3D finishing "
        "with many passes), and the 45 degree chamfer is no finding: a MACH-EDGE-CHAMFER tool line, "
        "a 90 degree chamfer mill in one pass.",
    ),
    (
        "machinability_demo",
        "The demo part of CamCraftLabs#267: one 120 x 80 x 40 block with every kind of finding - a sharp pocket, "
        "a closed T-slot, a deep narrow slot, deep and odd-size holes, a 0.6 mm wall, a 1.2 mm slot and a 0.5 mm "
        "tube wall - beside features that are fine; the page loads this design from its second example button.",
    ),
    (
        "drafted_rib",
        "A floor with two ribs crossing at its centre, every side drafted 3 degrees: the drafted ribs are "
        "measured along their 20 mm height and are no false thin wall (CamCraftLabs#308); the 3 degree "
        "faces are odd-angle notes.",
    ),
)

# The parts are made to show one problem each with the six sides allowed (three_setups needs three
# sides), as data/machinability/expected.json; the default is the top only since CamCraftLabs#261.
SETTINGS = ["--directions", "6"]

SVG_NS = 'xmlns="http://www.w3.org/2000/svg"'
HERE_LINE = "machinability/examples"  # the entry of these pages in sitelib.LINES
PAGE_CSS = sl.BANNER_CSS + ".labs-nav{margin:0 0 1em}.shows{font-size:1.05em}"


def source(name: str, from_designs: bool) -> str:
    """The input of one part, relative to the repository root."""
    return f"{DESIGNS}/{name}.sc" if from_designs else f"{STORED}/{name}.brep.json"


def run_cli(cli: str, args: list[str]) -> str:
    """Run the machinability program in the repository root (so no path outside it shows)."""
    r = subprocess.run([cli, *args], cwd=ROOT, capture_output=True, text=True, check=False)
    if r.returncode != 0:
        raise RuntimeError(f"machinability {' '.join(args)} failed: {r.stderr.strip()}")
    return r.stdout


def replace_once(html: str, old: str, new: str, what: str) -> str:
    if html.count(old) != 1:
        raise RuntimeError(f"the page of `render --page` has no single {what}; the page form changed")
    return html.replace(old, new, 1)


def part_page(page: str, name: str, shows: str, src: str, commit: str, from_designs: bool) -> str:
    """The page of `render --page` with the site banner, a title, what the part shows and links."""
    file = escape(src)
    page = replace_once(
        page,
        f"<title>machinability: {file}</title>",
        f"<title>machinability example: {escape(name)} - CamCraft Labs</title>",
        "title",
    )
    page = replace_once(page, "</head>", f"<style>{PAGE_CSS}</style></head>", "head")
    page = replace_once(page, "</body>", f"{sl.build_line(commit)}\n</body>", "end")
    # An SVG inside an HTML page needs no namespace attribute; without it the page names no other host.
    page = page.replace(f" {SVG_NS}", "")
    design = f"{DESIGNS}/{name}.sc"
    how = (
        "read from the design through SolidCraft headless"
        if from_designs
        else f'read from the stored output of the design (<a href="{REPO_BLOB}/{STORED}/{escape(name)}.brep.json">'
        f"<code>{escape(name)}.brep.json</code></a>, the STEP that SolidCraft writes from it, read by the STEP reader)"
    )
    intro = (
        f"{sl.banner(HERE_LINE)}"
        '<p class="labs-nav"><a href="./">All examples</a> &middot; <a href="../">machinability page</a>'
        ' &middot; <a href="../../">All tools</a></p>\n'
        f"<h1>Machinability of the example part {escape(name)}</h1>\n"
        f'<p class="shows">{escape(shows)}</p>\n'
        f'<p class="dim">Made with <code>machinability render &lt;part&gt; --page</code> from the SolidCraft design '
        f'<a href="{REPO_BLOB}/{design}"><code>{escape(name)}.sc</code></a>, {how}, with the six sides allowed '
        "(<code>--directions 6</code>; the default is the top only) and the other default settings. "
        "The page is made again on every build of the site, so it follows the current rules.</p>"
    )
    marker = "\0heading\0"
    page = replace_once(page, f"<h1>Machinability of {file}</h1>", marker, "heading")
    # The rest names the input only in the labels of the pictures: the part name reads better there,
    # and the page is the same whichever input it was made from.
    return page.replace(file, escape(name)).replace(marker, intro)


def index_page(rows: list[dict], commit: str, from_designs: bool) -> str:
    body = [
        '<p><a href="../">machinability page</a> (check your own STEP file in the browser)</p>',
        f"<p>The {len(rows)} SolidCraft test parts of machinability, each made to show one kind of problem. "
        "Each page has the score, two pictures with the findings marked, the setups, and every finding "
        "with its reason, its source and the fixes. The parts are SolidCraft designs in "
        f'<a href="{REPO_BLOB}/{DESIGNS}"><code>{DESIGNS}</code></a>; the settings are the six sides '
        "(<code>--directions 6</code>; the default is the top only) and the defaults for the rest "
        "(smallest tool radius 3 mm, aluminium 6061).</p>",
        '<table><tr><th>Part</th><th>Meant to show</th><th>Score</th><th>Verdict</th><th>Findings</th></tr>',
    ]
    for r in rows:
        body.append(
            f'<tr><td><a href="{escape(r["name"])}.html">{escape(r["name"])}</a></td><td>{escape(r["shows"])}</td>'
            f'<td>{r["score"]:.0f}</td><td>{escape(r["verdict"])}</td><td>{escape(r["summary"])}</td></tr>'
        )
    body.append("</table>")
    made = "the designs through SolidCraft headless" if from_designs else "the stored output of the designs"
    body.append(
        f'<p class="muted">Made from {made} with <code>scripts/site/machinability_examples.py</code> on every '
        "build of the site, so the pages follow the current rules. Findings are advice, not a guarantee.</p>"
    )
    return sl.page("machinability: example reports", "\n".join(body), commit, depth=2, here=HERE_LINE)


def build(out: Path, cli: str, commit: str, from_designs: bool = False) -> list[dict]:
    """Write one page per part and the index into OUT. Returns the index rows."""
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for name, shows in PARTS:
        src = source(name, from_designs)
        a = json.loads(run_cli(cli, ["analyze", src, "--format", "json", *SETTINGS]))
        page = part_page(run_cli(cli, ["render", src, "--page", *SETTINGS]), name, shows, src, commit, from_designs)
        (out / f"{name}.html").write_text(page, encoding="utf-8")
        rows.append(
            {
                "name": name,
                "shows": shows,
                "score": a["score"],
                "verdict": a["verdict"],
                "findings": len(a["report"]["findings"]),
                # Repeated findings are one problem (CamCraftLabs#263): "2 problems in 73 places".
                "summary": a["problems"],
            }
        )
    (out / "index.html").write_text(index_page(rows, commit, from_designs), encoding="utf-8")
    return rows


def design_names() -> list[str]:
    return sorted(p.stem for p in (ROOT / DESIGNS).glob("*.sc"))


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--cli", required=True)
    ap.add_argument("--commit", default="")
    ap.add_argument("--from-designs", action="store_true")
    a = ap.parse_args(argv)
    commit = a.commit or subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True, check=False
    ).stdout.strip() or "unknown"
    if not re.fullmatch(r"[0-9a-f]{7,40}|unknown", commit):
        print(f"machinability_examples: bad commit {commit!r}", file=sys.stderr)
        return 2
    try:
        rows = build(a.out, str(Path(a.cli).resolve()), commit, a.from_designs)
    except (RuntimeError, OSError, ValueError, KeyError) as e:
        print(f"machinability_examples: {e}", file=sys.stderr)
        return 1
    print(f"machinability_examples: {len(rows)} part pages and the index in {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
