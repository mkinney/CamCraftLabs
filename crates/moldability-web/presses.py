"""The list of injection presses (CamCraftLabs#1672): the table of the moldability page and of the plugin's README.

    python3 -I crates/moldability-web/presses.py page <index.html>     put the table in the built page (build.sh)
    python3 -I crates/moldability-web/presses.py readme [--check]      write it in the README, or see that it is current

Every number, condition and source is read from data/mold/machines and data/mold/sources; nothing is filled in here.
A value that no source gives is "not known". Provenance: our own code; the unit factors are exact (1 in = 25.4 mm,
1 oz = 28.349523125 g).
"""

import json
import re
import sys
from decimal import ROUND_HALF_UP, Decimal
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
DATA = ROOT / "data" / "mold"
README = ROOT / "release" / "solidcraft-moldability" / "repo" / "README.md"
PAGE_MARK = "<!-- PRESSES: build.sh puts the table of presses.py here -->"
README_START = "<!-- presses: made by crates/moldability-web/presses.py readme -->\n"
README_END = "<!-- /presses -->\n"
NOT_KNOWN = "not known"
COLUMNS = ("Shot", "Clamp", "Largest mold", "Nozzle or sprue seat", "Source")

INCH = Decimal("25.4")
OUNCE = Decimal("28.349523125")
# unit of the data: (as shown, factor to the other unit, the other unit, its decimals)
UNITS = {
    "in": ("in", INCH, "mm", 1),
    "mm": ("mm", 1 / INCH, "in", 2),
    "in2": ("in²", INCH**2 / 100, "cm²", 1),
    "in3": ("in³", INCH**3 / 1000, "cm³", 1),
    "cm3": ("cm³", 1000 / INCH**3, "in³", 2),
    "oz": ("oz", OUNCE, "g", 1),
    "g": ("g", 1 / OUNCE, "oz", 1),
}
# (key, name under "More", word before its number in the table). The first one that a record has stands in the
# table; the others stand under "More".
NOZZLE = (
    ("nozzle", "Nozzle", ""),
    ("nozzle_radius", "Nozzle radius", "radius "),
    ("sprue_seat", "Sprue seat", "seat "),
    ("barrel_thread", "Barrel", ""),
    ("orifice", "Nozzle opening", "opening "),
    ("sprue", "Sprue", "sprue "),
)
MORE = (
    ("shot_web", "Shot in another source"),
    ("clamp_nozzle", "Clamp"),
    ("air", "Air"),
    ("projected_area", "Largest part area"),
    ("parting_area", "Largest part area"),
    ("mold_height", "Mold height"),
    ("seat_depth", "Seat depth"),
    ("mold_thread", "Mold thread"),
    ("injection_pressure", "Injection pressure"),
    ("injection_pressure_g55t", "Injection pressure"),
    ("injection_pressure_g125t", "Injection pressure"),
)
BOX = ("mold_box_a", "mold_box_b", "mold_box_c")
PLAN = ("mold_plan_a", "mold_plan_b")


def number(x, places=None):
    """12000 -> 12,000 and 2.50 -> 2.5; with `places`, rounded (half up) to at most that many decimals."""
    if places is not None:
        x = x.quantize(Decimal(1).scaleb(-places), ROUND_HALF_UP)
    text = f"{x:,f}"
    return text.rstrip("0").rstrip(".") if "." in text else text


def known(values, key):
    """The value when a checked source gives it (as `known` of crates/mold/src/fit.rs), else None."""
    v = values.get(key)
    return v if v and v["checked"] and not v.get("open") else None


def words(text, values, lengths=True):
    """The words of a record: units as signs, no key names, and each length in inches also in mm."""
    keys = "|".join(map(re.escape, values))
    text = re.sub(rf"\s*\((?:{keys})\)", "", text)
    text = re.sub(r" deg\b", "°", text).replace(" in3", " in³")

    def both(m):
        top, _, bottom = m[1].partition("/")
        return f"{m[0]} ({number(Decimal(top) / Decimal(bottom or 1) * INCH, 1)} mm)"

    return re.sub(r"(\d+/\d+|\d+(?:\.\d+)?) in\b(?!³)", both, text) if lengths else text


def size(v):
    """The number or range of a value in its own unit and in the other one; None for words only."""
    ends = [v[k] for k in ("min", "max") if v.get(k)]
    if not ends:
        return None
    before = "" if "max" in v else "at least "
    sign, factor, other, places = UNITS.get(v["unit"], (v["unit"], None, None, None))
    own = f"{before}{' to '.join(map(number, ends))} {sign}"
    return own if factor is None else f"{own} ({' to '.join(number(x * factor, places) for x in ends)} {other})"


def shown(v, values, lengths=True):
    """A value with the condition or note that its record has."""
    text = words(v["text"], values, lengths) if v.get("text") else None
    amount = size(v)
    if not amount or not text:
        return amount or text
    # Words that say the number themselves ("1/8 in (3.2 mm) sprue under ...") need it only once.
    said = re.search(r"\d+/\d+ in \(([\d.]+) mm\)", text)
    if said and "min" not in v and v["unit"] == "in" and said[1] == number(v["max"] * INCH, 1):
        return text
    return f"{amount}; {text}"


def sides(vs):
    """The sides of a mold in their own unit and in the other one, with W, H, D or L where the source names them."""
    unit, factor, other, places = UNITS[vs[0]["unit"]]
    letters = [re.match(r"[WHDL]\b", v.get("text") or "") for v in vs]
    own = " x ".join(number(v["max"]) + (f" {m[0]}" if m else "") for v, m in zip(vs, letters))
    return f"{own} {unit} ({' x '.join(number(v['max'] * factor, places) for v in vs)} {other})"


def mold_size(values):
    """(text, the keys used, what of it `mold check` can check: as `size` of crates/mold/src/fit_checks.rs)."""
    plan = [known(values, k) for k in PLAN]
    box = [known(values, k) for k in BOX]
    if all(plan):
        stack = known(values, "mold_stack")
        if stack:
            return f"{sides(plan)}; height {size(stack)}", (*PLAN, "mold_stack"), "mold size"
        return f"{sides(plan)}; height {NOT_KNOWN}", PLAN, "mold size without its height"
    if all(box):
        notes = [v["text"].split("; ", 1)[1] for v in box if "; " in v.get("text", "")]
        return "; ".join([sides(box), *notes]), BOX, "mold size"
    height = known(values, "mold_height")
    if height:
        return f"height {shown(height, values)}; length and width {NOT_KNOWN}", ("mold_height",), None
    return NOT_KNOWN, (), None


def checks(values, mold_checked):
    """What `mold check` can hold a part against on this press, and what it cannot."""
    shot, clamp = known(values, "shot"), known(values, "clamp")
    yes, no = [], []
    if shot and shot.get("unit") in ("in3", "cm3"):
        yes.append("shot")
    else:
        no.append("shot (the source gives a weight, not a volume)" if shot else "shot")
    (yes if clamp and clamp.get("unit") == "t" and "max" in clamp else no).append("clamp")
    if any(known(values, k) for k in ("projected_area", "parting_area")):
        yes.append("part area")
    if mold_checked:
        yes.append(mold_checked)
    else:
        no.append("mold size")
    return yes, no


def names(cite):
    """The pages of a source as [(name, address)]; a book or a manual has no address in the data."""
    if "https://" not in cite:
        return [(cite.removesuffix(", no printed pages"), None)]
    parts = re.split(r"(https://[^\s,;)]+)", cite)
    return [(re.sub(r"^,?\s*(?:with\s+)?|,\s*$", "", parts[i]), parts[i + 1]) for i in range(0, len(parts) - 1, 2)]


def place(page):
    if not page[0].isdigit():
        return page
    return f"{'pages' if re.search('[-,]', page) else 'page'} {page}"


def press(ident, record, sources):
    """One press: its cells, what stands under "More", and its sources."""
    values = record["values"]
    mold, mold_keys, mold_checked = mold_size(values)
    cells = [shown(known(values, k), values) if known(values, k) else NOT_KNOWN for k in ("shot", "clamp")]
    cells += [mold, NOT_KNOWN]
    used = {"shot": "shot", "clamp": "clamp", **dict.fromkeys(mold_keys, "mold")}
    for key, _, before in NOZZLE:
        v = known(values, key)
        if v:
            cells[3] = (before if size(v) else "") + shown(v, values, "thread" not in key)
            used[key] = "nozzle"
            break
    main = [k for k in used if known(values, k)]
    more = []
    for key, label in (*MORE, *(n[:2] for n in NOZZLE)):
        v = known(values, key)
        # A sprue seat in words only has sizes in inches alone; its seat_depth has the number.
        if v and key not in used and (size(v) or key != "sprue_seat"):
            more.append((label, shown(v, values, "thread" not in key)))
            used[key] = label.lower()
    cited = {}
    for key, label in used.items():
        v = known(values, key)
        if v:
            at = cited.setdefault(v["src"], {}).setdefault(v["page"], [])
            if label not in at:
                at.append(label)
    checked, unchecked = checks(values, mold_checked)
    at_pages = [(src, [(labels, place(p)) for p, labels in at.items()]) for src, at in cited.items()]
    return {
        "id": ident,
        "name": record["name"],
        "cells": cells,
        "more": more,
        "checked": checked,
        "unchecked": unchecked,
        "main": [n for src in dict.fromkeys(values[k]["src"] for k in main) for n in names(sources[src]["cite"])],
        "cited": [(names(sources[src]["cite"]), places) for src, places in at_pages],
    }


def presses():
    """Every press of the data, by name."""

    def load(path):
        return json.loads(path.read_text(encoding="utf-8"), parse_float=Decimal, parse_int=Decimal)

    sources = {p.stem: load(p) for p in (DATA / "sources").glob("*.json")}
    rows = [press(p.stem, load(p), sources) for p in (DATA / "machines").glob("*.json")]
    return sorted(rows, key=lambda r: (r["name"].lower(), r["id"]))


def html_link(name):
    text, address = map(escape, (name[0], name[1] or ""))
    return f'<a href="{address}" rel="noopener noreferrer" translate="no">{text}</a>' if address else f'<span translate="no">{text}</span>'


# What a cell can hold beside numbers and needs no translation: units, the letters of a size, and signs.
PLAIN = re.compile(r"(?:in|cm)[²³]|\b(?:in|mm|oz|g|t|psi|bar|x|[WHDL])\b|[\d\s.,;()/°-]")


def words_html(text, apart="; "):
    """Each piece with words as <span data-t>, which the page shows in its language (CamCraftLabs#1676)."""
    pieces = [(f"<span data-t>{escape(p)}</span>" if PLAIN.sub("", p) else escape(p)) for p in text.split(apart)]
    return apart.join(pieces)


def line_html(label, text):
    return f"<li>{words_html(label)}: {text}</li>"


def html_press(r):
    ident, name = escape(r["id"]), escape(r["name"])
    lines = [
        f'<tbody id="press-{ident}" role="rowgroup">',
        '<tr role="row">',
        f'<th scope="row" role="rowheader"><span class="press-name">{name}</span>',
        f'<a class="press-use" data-code="all" data-press="{ident}" href="?press={ident}#presses" aria-label="Use this press: {name}">Use this press</a>',
        '<a class="press-go" href="#machine" hidden>Go to the settings</a></th>',
    ]
    # One source in the table; every source, with its pages, stands under "More".
    source = html_link(r["main"][0]) if r["main"] else words_html("none yet")
    if len(r["main"]) > 1:
        source += ", " + words_html(f"and {len(r['main']) - 1} more")
    for label, cell in zip(COLUMNS, [*map(words_html, r["cells"]), source]):
        unknown = ' class="unknown"' if cell == words_html(NOT_KNOWN) else ""
        fixed = "" if "<" in cell else ' translate="no"'
        lines.append(f'<td role="cell" data-label="{label}"{unknown}><span{fixed}>{cell}</span></td>')
    lines += ["</tr>", '<tr class="more" role="row"><td colspan="6" role="cell"><details><summary>More</summary>', "<ul>"]
    lines.append(line_html("Checked on this press", words_html(", ".join(r["checked"]) or "nothing yet", ", ") + "."))
    if r["unchecked"]:
        lines.append(line_html("Not checked", ", ".join(words_html(x, "\0") for x in r["unchecked"]) + "."))
    lines += [line_html(label, words_html(text)) for label, text in r["more"]]
    for ns, at in r["cited"]:
        where = "; ".join(f"{words_html(', '.join(labels), ', ')}: {words_html(page)}" for labels, page in at)
        lines.append(line_html("Source", f"{', '.join(map(html_link, ns))} ({where})"))
    return "\n".join([*lines, "</ul></details></td></tr>", "</tbody>"])


def html_table(rows):
    # The roles keep it a table for a screen reader where a phone shows cards (display: block).
    head = "".join(f'<th scope="col" role="columnheader">{c}</th>' for c in ("Press", *COLUMNS))
    return "\n".join([
        '<table id="press-list" class="presses" role="table" aria-label="Injection presses">',
        f'<thead role="rowgroup"><tr role="row">{head}</tr></thead>',
        *map(html_press, rows),
        "</table>",
    ])


def markdown_table(rows):
    def cell(text):
        return text.replace("|", "\\|")

    def link(name):
        return f"[{cell(name[0])}]({name[1]})" if name[1] else cell(name[0])

    lines = ["| " + " | ".join(("Press", *COLUMNS)) + " |", "|---" * 6 + "|"]
    for r in rows:
        source = "; ".join(map(link, r["main"])) or "none yet"
        lines.append("| " + " | ".join([cell(r["name"]), *map(cell, r["cells"]), source]) + " |")
    return "\n".join(lines) + "\n"


def once(text, mark, where):
    if text.count(mark) != 1:
        raise SystemExit(f"presses.py: {where} must have {mark.strip()} once")


def main(argv):
    if len(argv) == 2 and argv[0] == "page":
        page = Path(argv[1])
        text = page.read_text(encoding="utf-8")
        once(text, PAGE_MARK, page.name)
        page.write_text(text.replace(PAGE_MARK, html_table(presses())), encoding="utf-8")
    elif argv in (["readme"], ["readme", "--check"]):
        old = README.read_text(encoding="utf-8")
        once(old, README_START, "README.md")
        once(old, README_END, "README.md")
        head, rest = old.split(README_START)
        new = head + README_START + markdown_table(presses()) + README_END + rest.split(README_END)[1]
        if "--check" not in argv:
            README.write_text(new, encoding="utf-8")
        elif new != old:
            raise SystemExit("The README's list of presses is not that of data/mold. Run: presses.py readme")
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
