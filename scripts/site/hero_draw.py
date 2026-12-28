"""The drawings of the page pictures (CamCraftLabs#1490): the cusp sketch, the small text pictures and the
part picture of a `render --page` output. Provenance: our own design; plain circle geometry, and the SVG
that the tools make. heroes.py puts them into the pages.
"""

import re
from html import escape, unescape
from math import sqrt

# The small text pictures of the home page: one unit is one pixel, so 12 px type stays 12 px.
THUMB_W = 150
THUMB_CHARS = 18  # characters of 12 px monospace (at most 7.6 px each) that fit beside the margins
THUMB_LINES = 2


class HeroError(Exception):
    pass


# --- the cusp sketch ------------------------------------------------------------------------------

SCALE = 16.0  # units per mm
BALL_TOP = 26.0  # the height of the ball centres in the picture; the words stand above it


def sketch_svg(r: float, s: float, h: float, small: bool = False) -> str:
    """Two passes of a ball end mill on a flat floor, and the material between them, in one scale. The
    balls stand on the floor (the centre is R above it), so they cross at the computed height h. `small`:
    for the home page, with the one word h in large type."""
    k = SCALE
    rk, half = r * k, s * k / 2
    cy = BALL_TOP
    floor = cy + rk
    top = floor - h * k  # the computed cusp
    x1 = rk + 8.0
    x2 = x1 + 2 * half
    mid = x1 + half
    w = x2 + rk + 8.0
    low = floor + 30.0
    crossing = cy + sqrt(rk * rk - half * half)
    if abs(crossing - top) > 0.01 * k:
        raise HeroError(f"the balls cross {(floor - crossing) / k:g} mm above the floor, not {h:g} mm")

    def ball(x: float) -> str:  # the lower half of the ball, closed at the height of its centre
        return f'<path class="labs-hero-ball" d="M {x - rk:g} {cy:g} A {rk:g} {rk:g} 0 0 0 {x + rk:g} {cy:g} Z"/>\n'

    # The material that the passes leave: the same circles, from cusp to cusp, one pass on each side.
    arc = f"A {rk:g} {rk:g} 0 0 0"
    left = (f'<path class="labs-hero-stock" d="M {x1 - half:g} {low:g} L {x1 - half:g} {top:g} {arc} {mid:g} {top:g} '
            f'{arc} {x2 + half:g} {top:g} L {x2 + half:g} {low:g} Z"/>\n')
    mark = f'<line class="labs-hero-dim" x1="{mid:g}" y1="{floor:g}" x2="{mid:g}" y2="{top:g}" stroke-width="3"/>\n'
    size = "labs-hero-big" if small else "labs-hero-word"
    words = f'<text class="{size}" x="{mid:g}" y="{low - 7:g}">h = {h:g} mm</text>\n'
    if not small:
        words += (
            f'<line class="labs-hero-size" x1="{x1 - rk:g}" y1="{cy:g}" x2="{x1:g}" y2="{cy:g}"/>\n'
            f'<text class="{size}" x="{x1 - rk / 2:g}" y="{cy - 9:g}">R = {r:g} mm</text>\n'
            f'<line class="labs-hero-size" x1="{x1:g}" y1="{cy:g}" x2="{x2:g}" y2="{cy:g}"/>\n'
            f'<text class="{size}" x="{mid:g}" y="{cy - 9:g}">s = {s:g} mm</text>\n'
            f'<circle class="labs-hero-dot" cx="{x1:g}" cy="{cy:g}" r="3"/>'
            f'<circle class="labs-hero-dot" cx="{x2:g}" cy="{cy:g}" r="3"/>\n'
        )
    return (
        f'<svg class="{"labs-thumb" if small else "labs-hero-sketch"}" viewBox="0 0 {w:g} {low + 2:g}" role="img" '
        f'aria-label="The cross-section of two ball passes {s:g} mm apart: the cusp between them '
        f'stands {h:g} mm above the floor.">\n{left}{ball(x1)}{ball(x2)}{mark}{words}</svg>'
    )


# --- the small text pictures ------------------------------------------------------------------------

def wrap(text: str) -> list[str]:
    """TEXT in at most THUMB_LINES lines of whole words; the mark ... where words are left out."""
    lines, words = [""], text.split()
    for n, word in enumerate(words):
        longer = f"{lines[-1]} {word}".strip()
        if len(longer) <= THUMB_CHARS:
            lines[-1] = longer
        elif len(lines) < THUMB_LINES and len(word) <= THUMB_CHARS:
            lines.append(word)
        else:
            while lines[-1] and len(lines[-1]) + 4 > THUMB_CHARS:
                lines[-1] = lines[-1].rpartition(" ")[0]
            lines[-1] = f"{lines[-1]} ...".strip()
            break
    return lines


def text_thumb(code: str, finding: str, label: str) -> str:
    """A block of a program, and the finding under it in the colour of an error."""
    rows = [("", t) for t in wrap(code)] + [("labs-thumb-bad", t) for t in wrap(finding)]
    y, out = 4, []
    for i, (kind, text) in enumerate(rows):
        y += 16 + (6 if kind and not rows[i - 1][0] else 0)
        out.append(f'<text{f" class={chr(34)}{kind}{chr(34)}" if kind else ""} x="6" y="{y}">{escape(text)}</text>\n')
    return (f'<svg class="labs-thumb" viewBox="0 0 {THUMB_W} {y + 8}" role="img" '
            f'aria-label="{escape(label, quote=True)}">\n{"".join(out)}</svg>')


# --- the part picture ---------------------------------------------------------------------------------

DOT_TITLE = re.compile(r"<g><title>\d+ [A-Z0-9-]+: ([^<]*)</title>")


def part_svg(page: str, label_from: str, name: str) -> str:
    """The first SVG of a `render --page` output, cut to the part, with its input named as a person names it."""
    m = re.search(r"<svg\b.*?</svg>", page, re.S)
    if not m:
        raise HeroError("the render output has no SVG; the page form changed")
    svg = m.group(0)
    if label_from not in svg:
        raise HeroError(f"the SVG does not name its input {label_from!r}; the page form changed")
    points = [tuple(map(float, p.split(","))) for ps in re.findall(r'<polygon points="([^"]+)"', svg) for p in ps.split()]
    points += [(float(x), float(y)) for x, y in re.findall(r'<circle cx="([\d.-]+)" cy="([\d.-]+)"', svg)]
    if not points:
        raise HeroError("the SVG draws no part; the page form changed")
    (x0, y0), (x1, y1) = (tuple(f(p[i] for p in points) for i in (0, 1)) for f in (min, max))
    pad = 14  # a dot of the picture has the radius 11 with its ring
    box = f"{x0 - pad:.0f} {y0 - pad:.0f} {x1 - x0 + 2 * pad:.0f} {y1 - y0 + 2 * pad:.0f}"
    tag = re.match(r"<svg\b[^>]*>", svg)  # only the opening tag: the picture's own rect keeps its size
    head = re.sub(r"\s(width|height|viewBox)=\"[^\"]*\"", "", tag.group(0))
    # An SVG inside an HTML page needs no namespace attribute; without it the page names no other host.
    head = head.replace(' xmlns="http://www.w3.org/2000/svg"', "").replace("<svg", f'<svg class="labs-hero-svg" viewBox="{box}"', 1)
    return (head + svg[tag.end():]).replace(label_from, name)


def headings(svg: str) -> list[str]:
    """What the tool found, in its own words: the heading of each kind of finding that the picture marks."""
    found = list(dict.fromkeys(unescape(t).split(": ")[0] for t in DOT_TITLE.findall(svg)))
    if not found:
        raise HeroError("the picture of the part marks no finding; the example or the page form changed")
    return found
