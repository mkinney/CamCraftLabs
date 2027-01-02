"""The picture at the top of each tool page, and the small picture beside each tool of the home
page (CamCraftLabs#1490). Provenance: our own design; every picture is the real output of the
tool itself, made by a script at each build of the site, never a drawing of a result the tool
did not give. One page shows stored pictures instead (below).

    python3 -I scripts/site/heroes.py OUT --machinability BIN --mold BIN --nc-lint BIN \
        --postcheck-hero BIN --formulas-hero BIN
    python3 -I scripts/site/heroes.py --check OUT    exit 1 when a picture is missing

The nc-lint picture is the output of the `nc-lint` command on the seeded example the page loads;
the post checker and formulas pictures are the JSON that those pages read, from the same crates
(the site-hero-postcheck and site-hero-formulas commands run their rlibs); the two part pictures
are the SVG that `machinability render --page` and `mold render --page` make, with the findings
marked. The page of machinability has the strip of its plugin instead (strips.py): the part, its finding and the part
after the fix. Those pictures are stored (strips/README.md); its SVG is the small picture of the home page.
build.sh runs this after topbar.py and before versions.py.

The picture stands between the lead and the form that starts the tool. What the page says between them (the
examples, the privacy box) goes below the first control, so that a phone shows that control on its first
screen (hero-phone-test.mjs measures it).
"""

import argparse
import json
import re
import subprocess
import sys
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path
import strips  # noqa: E402
from hero_draw import DOT_TITLE, HeroError, headings, part_svg, sketch_svg, text_thumb  # noqa: E402

CSS_NAME = "labs-hero.css"
# The tool pages that get a picture, in the order of the top bar.
TOOLES = ("nclint-web", "postcheck-web", "formulas-web", "machinability", "moldability")
# The seeded examples the two program pages load with their button, and the control each is for.
NCLINT_EXAMPLE = "crates/nclint-web/web/example.nc"
NCLINT_CONTROL = "fanuc-0if-mc"
POSTCHECK_EXAMPLE = "crates/postcheck-web/web/example.nc"
POSTCHECK_CONTROL = "tormach-pathpilot"
# The part pictures: the example part each shows. Its marked faces must be in sight from the corner view.
MACH_PART = "data/machinability/solidcraft/sharp_corner.brep.json"
MACH_NAME = "sharp_corner"
MOLD_PART = "data/mold/parts/undercut.brep.json"
# What the check finds in it, and what its picture shows. The page of moldability has a language list, so these words
# have translations (CamCraftLabs#1704): the headings are the titles of these rules, which every plugin catalog has.
MOLD_RULES = ("MOLD-UNDERCUT", "MOLD-DRAFT", "MOLD-CORNER")
MOLD_LABEL = "A box with a window in one wall, seen from a corner, with its problem faces in colour."
MOLD_CAPTION = ("The mold check of an example part: the faces with no draft and the undercut are in colour. "
                "Made by the mold command on every build of the site.")
# The tool pages with the strip of their plugin. Moldability keeps its picture: the strip ends with a mold, and only the
# plugin makes molds, the page does not.
STRIPS = ("machinability",)
# The formulas picture: one formula, its sizes and the sketch drawn from them.
FORMULA_ID = "scallop-height"
FORMULA_VALUES = {"R": 5, "s": 6}
PART_RE = r"<svg\b.*?</svg>"  # the SVG of a hero that the home page copies as its small picture


def run(cmd: list[str], ok: tuple[int, ...] = (0,)) -> str:
    """One command's output. The nc-lint call passes ok=(0, 1): nc-lint exits 1 by design when a
    rule fires, and the picture is exactly that finding."""
    r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, check=False)
    if r.returncode not in ok:
        raise HeroError(f"{' '.join(cmd[:1])} failed: {(r.stderr or r.stdout).strip()[:300]}")
    return r.stdout


def figure(inner: str, label: str, caption: str) -> str:
    return (f'<figure class="labs-hero" role="img" aria-label="{escape(label, quote=True)}">\n'
            f"{inner}\n<figcaption>{escape(caption)}</figcaption>\n</figure>")


# --- nc-lint: the line with the mistake and the finding under it -------------------------------

def nclint_hero(report: dict) -> str:
    found = report["findings"][0]
    line, block = found["location"]["line"], found["location"]["block"]
    source = found["why"]["source"]
    cite = f"{source['document']} p.{source['page']}"
    inner = (
        f'<div class="labs-hero-line"><span class="labs-hero-no">{line}</span>{escape(block)}</div>\n'
        '<div class="labs-hero-find"><span class="labs-hero-sev">Will fail</span> '
        f"{escape(found['what'])} <span class=\"labs-hero-cite\">({escape(cite)})</span></div>"
    )
    return figure(
        inner,
        f"nc-lint with the Fanuc 0i-F MF rules on its seeded example: line {line} has a mistake, and the "
        "finding is under it, with the manual and the page.",
        "nc-lint with the Fanuc 0i-F MF rules on the example the page loads: the line with the "
        "mistake, and the finding under it with the manual and page. Made by the nc-lint command "
        "on every build of the site.")


# --- the post checker: the block the control refuses, with the page of the manual ---------------

def postcheck_hero(report: dict) -> str:
    errors = [f for f in report["findings"] if f["severity"] == "error"]
    if not errors:
        raise HeroError("the post checker example has no error finding; the example changed")
    f = errors[0]
    cite = f"{f['cite']['source']} p.{f['cite']['page']}"
    inner = (
        f'<div class="labs-hero-line"><span class="labs-hero-no">{f["line"]}</span>{escape(f["block"])}</div>\n'
        '<div class="labs-hero-find"><span class="labs-hero-sev">error</span> '
        f"{escape(f['message'])} <span class=\"labs-hero-cite\">({escape(cite)})</span></div>"
    )
    return figure(
        inner,
        "The post checker with the Tormach PathPilot rules on its seeded example: a block the control "
        "refuses, and the finding under it with the page of the manual.",
        "The post checker with the Tormach PathPilot rules on the example the page loads: a "
        "block the control refuses, with the page of its manual. Made on every build of the site.")


# --- formulas: one formula with its small sketch (cusp height) ----------------------------------

def formulas_hero(info: dict, compute: dict) -> str:
    if not compute.get("ok"):
        raise HeroError(f"the formulas did not compute: {compute.get('error')}")
    h = next(x["value"] for x in compute["results"] if x["sym"] == "h")
    r, s = FORMULA_VALUES["R"], FORMULA_VALUES["s"]
    text = (
        '<div class="labs-hero-formula-text">\n'
        f'<p class="labs-hero-title">{escape(info["title"])}</p>\n'
        f'<p class="labs-hero-relation"><code>{escape(info["relation"])}</code></p>\n'
        f"<p class=\"labs-hero-calc\">R = {r:g} mm, s = {s:g} mm &#8594; h = {h:g} mm</p>\n"
        f'<p class="labs-hero-cite">{escape(info["source"])}, p.{escape(str(info["page"]))}</p>\n'
        "</div>"
    )
    return figure(
        f'<div class="labs-hero-formula">\n{text}\n{sketch_svg(r, s, h)}\n</div>',
        f"The cusp height formula, its result for R = {r:g} mm and s = {s:g} mm, and a sketch of "
        "the two passes drawn from those sizes.",
        f"Cusp height: the formula, the result the page computes for R = {r:g} mm and s = {s:g} mm, and "
        "a sketch drawn from those sizes. Made on every build of the site.")


def formulas_thumb(compute: dict) -> str:
    h = next(x["value"] for x in compute["results"] if x["sym"] == "h")
    return sketch_svg(FORMULA_VALUES["R"], FORMULA_VALUES["s"], h, small=True)


# --- the two part pictures: the SVG the tools make, with the findings marked ---------------------

def part_hero(page: str, label_from: str, name: str, label: str, caption: str) -> str:
    """The first SVG of a `render --page` output, and beside it what the tool found, in the tool's words."""
    svg = part_svg(page, label_from, name)
    return part_figure(svg, headings(svg), label, caption)


def part_figure(svg: str, found: list[str], label: str, caption: str) -> str:
    """The picture SVG with the words LABEL, and the headings FOUND beside it. No role="img" on the whole: the picture
    says its own words, and the list and the caption are text. A mark of the picture says its heading and not the
    details of the finding, so each text here is one that the page can show in another language."""
    svg = re.sub(r'(<svg\b[^>]*\baria-label=")[^"]*', lambda m: m.group(1) + escape(label, quote=True), svg, count=1)
    svg = DOT_TITLE.sub(lambda m: f"<g><title>{m.group(1).split(': ')[0]}</title>", svg)
    items = "".join(f"<li>{escape(x)}</li>" for x in found)
    return (f'<figure class="labs-hero">\n<div class="labs-hero-row">\n{svg}\n<div class="labs-hero-say">'
            f'<p class="labs-hero-title">The check found:</p>\n<ul>{items}</ul></div>\n</div>\n'
            f"<figcaption>{escape(caption)}</figcaption>\n</figure>")


def machinability_hero(cli: str) -> str:
    page = run([cli, "render", MACH_PART, "--page", "--directions", "6"])
    return part_hero(
        page, MACH_PART, f"the example part {MACH_NAME}",
        f"Machinability of the example part {MACH_NAME}, a block with a square pocket, with its problem "
        "faces in colour.",
        f"Machinability of the example part {MACH_NAME}, a block with a square pocket: the problem faces "
        "are in colour. Made by the machinability command on every build of the site.")


def mold_found() -> list[str]:
    """The titles of MOLD_RULES."""
    rules = ROOT / "data/mold/rules"
    return [json.loads((rules / f"{rule}.json").read_text(encoding="utf-8"))["title"] for rule in MOLD_RULES]


def moldability_hero(cli: str) -> str:
    svg = part_svg(run([cli, "render", MOLD_PART, "--page"]), "undercut.brep.json", "the example part")
    if headings(svg) != mold_found():
        raise HeroError(f"the mold check finds {headings(svg)} in {MOLD_PART}: put these rules into MOLD_RULES")
    return part_figure(svg, mold_found(), MOLD_LABEL, MOLD_CAPTION)


def strip_hero(name: str) -> str:
    """The strip of the plugin NAME. No role="img" here: each picture says its own words."""
    return (f'<figure class="labs-hero">\n{strips.html(name, "../plugins/strips/")}\n<figcaption>An example part of ours, '
            "with the real finding of this check and its real fix.</figcaption>\n</figure>")


# --- the small pictures of the home page ----------------------------------------------------------

def nclint_thumb(report: dict) -> str:
    f = report["findings"][0]
    return text_thumb(f["location"]["block"], f["what"],
                      "A line of a program with a mistake, and the finding of nc-lint under it.")


def postcheck_thumb(report: dict) -> str:
    f = next(x for x in report["findings"] if x["severity"] == "error")
    return text_thumb(f["block"], f["message"],
                      "A block the control refuses, and the finding of the post checker under it.")


def inner_svg(hero: str, pattern: str) -> str:
    """The one SVG inside a hero that matches PATTERN."""
    m = re.search(pattern, hero, re.S)
    if m is None:
        raise HeroError("the hero has no SVG to copy to the home page")
    return m.group(0)


# --- putting the pictures into the pages -----------------------------------------------------------

HERO_FIG = re.compile(r'<figure class="labs-hero".*?</figure>\n?', re.S)
THUMB = re.compile(r'<svg class="labs-thumb".*?</svg>', re.S)


def inject(page: str, hero: str, what: str) -> str:
    """The hero right before the first <section> of the page (the form that starts the tool).
    A hero already in the page is replaced, so a second build does not double it."""
    page = HERO_FIG.sub("", page)
    i = page.find("<section")
    if i < 0:
        raise HeroError(f"{what}: the page has no <section>; the page form changed")
    return page[:i] + hero + "\n" + page[i:]


def start_first(page: str, what: str) -> str:
    """The blocks between the lead and the first <section> go into that section: below the box for a
    file, or to its end where the page takes no file. Run before inject; a second run finds none."""
    page = HERO_FIG.sub("", page)
    lead = re.search(r'<p class="lead">.*?</p>\n?', page, re.S)
    i = page.find("<section")
    if lead is None or i < lead.end():
        raise HeroError(f"{what}: no lead before the first <section>; the page form changed")
    blocks, form = page[lead.end():i].strip(), page[i:]
    if not blocks:
        return page
    drop = re.search(r'<div id="drop".*?</div>\n?', form, re.S)
    end = form.index("</section>")
    if drop and drop.end() <= end:
        if drop.group(0).count("<div") != 1:
            raise HeroError(f"{what}: the box for a file has a box inside; the page form changed")
        end = drop.end()
    return page[:lead.end()] + "\n" + form[:end] + blocks + "\n" + form[end:]


def home_thumb(html: str, href: str, thumb: str) -> str:
    """The small picture at the start of the tool's line (earlier ones are stripped once, in build)."""
    old = f'<li><a class="tool" href="{href}"'
    if html.count(old) != 1:
        raise HeroError(f"index.html: no single link {href}; the home page form changed")
    return html.replace(old, f'<li>{thumb}<a class="tool" href="{href}"', 1)


def link_css(html: str, up: str = "") -> str:
    """The one link to the shared style, relative to the page (the tool pages live one folder down)."""
    tag = f'<link rel="stylesheet" href="{up}{CSS_NAME}">'
    return html if tag in html else html.replace("</head>", f"{tag}\n</head>", 1)


def build(out: Path, bins: dict) -> None:
    nc = json.loads(run([bins["nc_lint"], "lint", "--control", NCLINT_CONTROL, "--format", "json",
                         NCLINT_EXAMPLE], ok=(0, 1)))
    post = json.loads(run([bins["postcheck_hero"], "postcheck", "--control", POSTCHECK_CONTROL,
                           "--program", POSTCHECK_EXAMPLE]))
    form = json.loads(run([bins["formulas_hero"], "formulas", "--id", FORMULA_ID,
                           "--values", json.dumps(FORMULA_VALUES)]))
    heroes = {
        "nclint-web": nclint_hero(nc),
        "postcheck-web": postcheck_hero(post),
        "formulas-web": formulas_hero(form["info"], form["compute"]),
        "machinability": machinability_hero(bins["machinability"]),
        "moldability": moldability_hero(bins["mold"]),
    }
    strips.copy(out, list(STRIPS))
    tops = heroes | {name: strip_hero(name) for name in STRIPS}
    for tool in TOOLES:
        page_file = out / tool / "index.html"
        page = page_file.read_text(encoding="utf-8")
        page_file.write_text(link_css(inject(start_first(page, tool), tops[tool], tool), "../"), encoding="utf-8")
    # The home page: the small picture beside each of these tools.
    thumbs = {
        "nclint-web": nclint_thumb(nc),
        "postcheck-web": postcheck_thumb(post),
        "formulas-web": formulas_thumb(form["compute"]),
        "machinability": part_thumb(heroes["machinability"]),
        "moldability": part_thumb(heroes["moldability"]),
    }
    home = out / "index.html"
    html = THUMB.sub("", link_css(home.read_text(encoding="utf-8")))
    for tool in TOOLES:
        html = home_thumb(html, f"{tool}/", thumbs[tool])
    home.write_text(html, encoding="utf-8")
    (out / CSS_NAME).write_text(strips.css() + (HERE / "hero.css").read_text(encoding="utf-8"), encoding="utf-8")


def part_thumb(hero: str) -> str:
    """The part picture at home size: the same SVG; hero.css leaves out its numbers."""
    return inner_svg(hero, PART_RE).replace('class="labs-hero-svg"', 'class="labs-thumb"', 1)


def check(out: Path) -> list[str]:
    """What is missing: a page without its picture, the home page without a small picture, or the style."""
    bad = []
    if not (out / CSS_NAME).is_file():
        bad.append(f"{out}: no {CSS_NAME}")
    for tool in TOOLES:
        page = out / tool / "index.html"
        text = page.read_text(encoding="utf-8") if page.is_file() else ""
        if text.count('class="labs-hero"') != 1:
            bad.append(f"{tool}/index.html: no picture at the top")
        if f'href="../{CSS_NAME}"' not in text:
            bad.append(f"{tool}/index.html: no link to {CSS_NAME}")
    link = f'<link rel="stylesheet" href="{CSS_NAME}">'
    home = out / "index.html"
    html = home.read_text(encoding="utf-8") if home.is_file() else ""
    if link not in html:
        bad.append(f"index.html: no link to {CSS_NAME}")
    for tool in TOOLES:
        if html.count(f'<a class="tool" href="{tool}/"') != 1:
            bad.append(f"index.html: no link to {tool}")
    n = html.count('class="labs-thumb"')
    if n != len(TOOLES):
        bad.append(f"index.html: {n} small pictures, {len(TOOLES)} wanted")
    return bad


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("out", type=Path)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--machinability")
    ap.add_argument("--mold")
    ap.add_argument("--nc-lint", dest="nc_lint")
    ap.add_argument("--postcheck-hero", dest="postcheck_hero")
    ap.add_argument("--formulas-hero", dest="formulas_hero")
    a = ap.parse_args(argv)
    try:
        if a.check:
            bad = check(a.out)
        else:
            bins = {"machinability": a.machinability, "mold": a.mold, "nc_lint": a.nc_lint,
                    "postcheck_hero": a.postcheck_hero, "formulas_hero": a.formulas_hero}
            if not all(bins.values()):
                raise HeroError("build mode needs --machinability, --mold, --nc-lint, "
                                "--postcheck-hero and --formulas-hero")
            build(a.out, bins)
            bad = check(a.out)
    except (HeroError, strips.StripError, OSError, ValueError, KeyError, json.JSONDecodeError) as e:
        print(f"heroes: {e}", file=sys.stderr)
        return 1
    for b in bad:
        print(f"heroes: {b}", file=sys.stderr)
    print(f"heroes: {'FAILED, ' + str(len(bad)) + ' problem(s)' if bad else 'ok'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
