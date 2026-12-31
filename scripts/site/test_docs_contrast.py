"""Contrast of the work-in-progress banner of the docs previews (CamCraftLabs#768) in light and dark mode.

Provenance: our own test. Contrast ratio and relative luminance as WCAG 2.1 defines them (success
criterion 1.4.3, 4.5:1 for normal text; public W3C text). A small cascade picks the declarations that
win (media query, specificity, order) from the stylesheets that a built page links, in their order.
"""

import re
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_lib as dl  # noqa: E402
import docs_site as ds  # noqa: E402
import sitelib as sl  # noqa: E402
import topbar  # noqa: E402

INHERITED = {"color"}


def rules(css: str, dark: bool) -> list[tuple[str, list[tuple[str, str]]]]:
    """(selector, declarations) of CSS, in order, for a wide screen in light or DARK system mode."""
    css = re.sub(r"/\*.*?\*/", "", css, flags=re.S)
    out, i = [], 0
    while (j := css.find("{", i)) >= 0:
        prelude = css[i:j].strip()
        if prelude.startswith("@"):
            depth, k = 1, j + 1
            while depth:
                depth += {"{": 1, "}": -1}.get(css[k], 0)
                k += 1
            media = prelude.replace(" ", "")
            if media in ("@media(prefers-color-scheme:dark)", "@media(prefers-color-scheme:light)"):
                if dark == media.endswith("dark)"):
                    out += rules(css[j + 1:k - 1], dark)
            i = k
            continue
        k = css.index("}", j)
        decls = [tuple(x.strip() for x in d.split(":", 1)) for d in css[j + 1:k].split(";") if ":" in d]
        out.append((prelude, decls))
        i = k + 1
    return out


def split_outside(s: str, sep: str) -> list[str]:
    parts, depth, cur = [], 0, ""
    for c in s:
        depth += {"(": 1, "[": 1, ")": -1, "]": -1}.get(c, 0)
        if c == sep and depth == 0:
            parts.append(cur)
            cur = ""
        else:
            cur += c
    return parts + [cur]


def simple(compound: str) -> list[str]:
    """The simple selectors of a compound selector (`a.b[c="d"]:not(x)`)."""
    out, i = [], 0
    while i < len(compound):
        m = re.match(r'[a-z*][\w-]*|[.#][\w-]+|\[[^\]]*\]|:[\w-]+', compound[i:])
        if not m:
            raise ValueError(f"cannot read {compound!r}")
        token, i = m.group(0), i + m.end()
        if token.startswith(":") and i < len(compound) and compound[i] == "(":
            depth, k = 1, i + 1
            while depth:
                depth += {"(": 1, ")": -1}.get(compound[k], 0)
                k += 1
            token, i = token + compound[i:k], k
        out.append(token)
    return out


def matches(compound: str, chain: list[dict], n: int) -> bool:
    el = chain[n]
    for s in simple(compound):
        if s.startswith("."):
            ok = s[1:] in el.get("class", "").split()
        elif s.startswith("["):
            m = re.fullmatch(r'\[([\w-]+)(?:([*^]?=)"([^"]*)")?\]', s)
            name, op, value = m.group(1), m.group(2), m.group(3)
            have = el.get(name)
            ok = have is not None and (op is None or (op == "=" and have == value) or
                                       (op == "^=" and have.startswith(value)) or (op == "*=" and value in have))
        elif s == ":root":
            ok = n == 0
        elif s.startswith(":not("):
            ok = not matches(s[5:-1], chain, n)
        elif s.startswith(":lang("):
            lang = next((c["lang"] for c in reversed(chain[: n + 1]) if "lang" in c), "")
            ok = lang == s[6:-1] or lang.startswith(s[6:-1] + "-")
        elif s.startswith(":"):
            ok = False  # :hover, :focus-visible: not in a resting page
        else:
            ok = s in ("*", el["tag"])
        if not ok:
            return False
    return True


def compounds(selector: str) -> list[str]:
    """The compound selectors and `>` of SELECTOR (spaces inside `[...]` stay)."""
    return [p for p in split_outside(re.sub(r"\s*>\s*", " > ", re.sub(r"\s+", " ", selector.strip())), " ") if p]


def selector_matches(selector: str, chain: list[dict], n: int) -> bool:
    parts = compounds(selector)
    if not matches(parts[-1], chain, n):
        return False
    rest = parts[:-1]
    if not rest:
        return True
    if rest[-1] == ">":
        return n > 0 and selector_matches(" ".join(rest[:-1]), chain, n - 1)
    return any(selector_matches(" ".join(rest), chain, k) for k in range(n))


def specificity(selector: str) -> tuple[int, int, int]:
    a = b = c = 0
    for compound in (c for c in compounds(selector) if c != ">"):
        for s in simple(compound):
            if s.startswith(":not("):
                a2, b2, c2 = specificity(s[5:-1])
                a, b, c = a + a2, b + b2, c + c2
            elif s.startswith("#"):
                a += 1
            elif s[0] in ".[:":
                b += 1
            elif s != "*":
                c += 1
    return a, b, c


def computed(sheet: list, chain: list[dict]) -> list[dict]:
    """The computed `color`, `background-color` and custom properties of each element of CHAIN."""
    out = []
    for n in range(len(chain)):
        won: dict[str, tuple] = {}
        for order, (selectors, decls) in enumerate(sheet):
            for sel in split_outside(selectors, ","):
                if not selector_matches(sel, chain, n):
                    continue
                for prop, value in decls:
                    prop = "background-color" if prop == "background" else prop
                    key = ("!important" in value, specificity(sel), order)
                    if prop not in won or key >= won[prop][0]:
                        won[prop] = (key, value.replace("!important", "").strip())
        parent = out[-1] if out else {}
        props = {k: v for k, v in parent.items() if k.startswith("--") or k in INHERITED}
        props.setdefault("color", "#000000")
        props.pop("background-color", None)
        for prop in sorted(won, key=lambda p: not p.startswith("--")):  # custom properties first
            props[prop] = resolve(won[prop][1], props)
        out.append(props)
    return out


def resolve(value: str, props: dict) -> str:
    while m := re.search(r"var\((--[\w-]+)(?:,\s*([^)]*))?\)", value):
        value = value[: m.start()] + props.get(m.group(1), m.group(2) or "") + value[m.end():]
    return value


def luminance(hex_colour: str) -> float:
    h = hex_colour.lstrip("#")
    if len(h) == 3:
        h = "".join(c * 2 for c in h)
    rgb = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    r, g, b = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a: str, b: str) -> float:
    hi, lo = sorted((luminance(a), luminance(b)), reverse=True)
    return (hi + 0.05) / (lo + 0.05)


def stylesheets() -> list[str]:
    """The stylesheets of a built translated page, in the order that the page links them."""
    here = "docs/camcraft/de/a"
    html = topbar.inject(dl.shell("de", "t", "https://x.example/", here, "<p>x</p>", "abc1234"), Path(here, "index.html"), [])
    self_files = {"site.css": sl.SITE_CSS, f"{dl.SITE}/docs.css": ds.CSS,
                  topbar.CSS_NAME: (HERE / "topbar.css").read_text(encoding="utf-8")}
    links = re.findall(r'<link rel="stylesheet" href="([^"]+)">', html)
    return [self_files[re.sub(r"^(\.\./)*", "", h)] for h in links]


class BannerContrastTests(unittest.TestCase):
    MODES = {  # (system dark, data-theme on <html>)
        "light": (False, None), "system dark": (True, None), "chosen dark": (False, "dark"),
        "chosen light on a dark system": (True, "light"),
    }

    def test_the_page_links_the_three_stylesheets(self):
        self.assertEqual(len(stylesheets()), 3)
        html = dl.shell("de", "t", "", "docs/x", "", "abc1234")
        self.assertIn('<main class="docs">', html)
        self.assertIn('<div class="docs-wip" role="note">', dl.banner_html(["x"], [], "docs/x"))

    def test_banner_text_and_link_are_at_least_4_5_to_1_in_each_mode(self):
        css = "\n".join(stylesheets())
        for mode, (dark, theme) in self.MODES.items():
            root = {"tag": "html", "lang": "de", "data-labs-page": ""} | ({"data-theme": theme} if theme else {})
            chain = [root, {"tag": "body"}, {"tag": "main", "class": "docs"},
                     {"tag": "div", "class": "docs-wip", "role": "note"}, {"tag": "p", "lang": "de"},
                     {"tag": "a", "href": "https://x.example/"}]
            got = computed(rules(css, dark), chain)
            background = next(e["background-color"] for e in reversed(got) if e.get("background-color"))
            for what, colour in (("text", got[4]["color"]), ("link", got[5]["color"])):
                with self.subTest(mode=mode, what=what, colour=colour, background=background):
                    self.assertGreaterEqual(contrast(colour, background), 4.5)


if __name__ == "__main__":
    unittest.main()
