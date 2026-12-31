"""Page shell and helpers of the evaluation site (CamCraftLabs#88).

Provenance: our own design. Static HTML: no external request, no font, no cookie; the one script
is the shared top bar's (topbar.py adds it, and 'self' to the CSP, at the end of the build;
CamCraftLabs#427). LINES has the one line that each page says about itself, and every page ends with its
build commit (CamCraftLabs#1614). check_site.py checks both.
"""

import re
from html import escape
from pathlib import PurePosixPath

LABS = "https://github.com/mkinney/CamCraftLabs"
CHECK = "Results can be wrong, so check them."
EARLY = f"An early version. {CHECK}"


def _released(name: str, repo: str) -> str:
    """The line of a page whose tool is also a released plugin. No version: it would get old."""
    return (f'The <a href="https://github.com/mkinney/{repo}/releases/latest">{name} plugin</a> for SolidCraft is released. '
            f"This page runs the newest code, which can be ahead of the release. {CHECK}")


_EXAMPLES = f"Made with the newest code, which can be ahead of the released plugin. {CHECK}"
# What each page says about itself: folder -> its line (HTML), or "" for a page that is no tool or has a notice in its
# own words. A folder below takes the line of the nearest folder above it, but never that of the home page or
# an empty one (only docs/ has pages of its own below it): a new page needs an entry here, else check_site.py fails.
LINES = {
    "": f"Free tools that still grow. {CHECK}",
    "nclint-web": EARLY,
    "postcheck-web": EARLY,
    "formulas-web": EARLY,
    "machinability": _released("Machinability", "solidcraft-machinability"),
    "machinability/examples": _EXAMPLES,
    "moldability": _released("Moldability", "solidcraft-moldability"),
    "moldability/examples": _EXAMPLES,
    "support": "",
    "plugins": "",
    "status": "",
    "docs": "",
}
# The notice that a page without a line must have in its own words (docs_check.py and glossary_page.py check docs/).
OWN_WORDS = {"support": "A tier is not a safety certificate."}
CSP = "default-src 'none'; style-src 'self'; img-src 'self'; form-action 'none'; base-uri 'none'"

# Appended to the style sheet of every page, also to the copied browser pages. The colours are those of
# topbar.css, which follow the theme on every page, also on one with a theme switch of its own
# (CamCraftLabs#1513). The light ones stand in for a page without the bar.
BANNER_CSS = """
.labs-banner{border:2px solid var(--labs-note-border,#7a4b00);background:var(--labs-note-bg,#fff4dc);color:var(--labs-text,#1b1b1b);padding:.5rem .8rem;margin:0 0 1rem;font:14px/1.4 system-ui,sans-serif}
.labs-build{color:var(--labs-muted,#555);margin:1.5rem 0 .5rem;font:12px/1.4 system-ui,sans-serif}
.labs-build code{font-family:ui-monospace,monospace}
"""

SITE_CSS = (
    """
body{font:15px/1.45 system-ui,sans-serif;margin:1.5rem auto;max-width:72rem;padding:0 1rem;color:#1b1b1b}
table{border-collapse:collapse;width:100%}th,td{border:1px solid #bbb;padding:.35rem .5rem;vertical-align:top;text-align:left}
th{background:#eee}pre{background:#f4f4f4;border:1px solid #ccc;padding:.6rem;overflow:auto;font-size:13px}
code{font-family:ui-monospace,monospace}.muted{color:#555}
.st{font-weight:700;padding:0 .4rem;border-radius:.2rem;border:1px solid #666}
.st-works{background:#d4f0d4}.st-pilot,.st-prototype,.st-alpha{background:#fff0b3}.st-planned{background:#e6e6e6}.st-unknown{background:#f6c8c8}
ul.rem{margin:.2rem 0;padding-left:1.1rem}h2{margin-top:1.6rem}
p.remains{margin:.3rem 0 0}details.ev{margin-top:.3rem;font-size:13px}details.ev summary{cursor:pointer;color:var(--labs-muted,#555)}
details.ev p{margin:.3rem 0}footer{margin-top:2rem;border-top:1px solid #ccc;padding-top:.6rem;font-size:13px}
.home-page{max-width:48rem;overflow-wrap:break-word}p.lead{font-size:1.05rem}
.home-top{display:flex;align-items:center;gap:1.5rem}.home-top img{flex:none;width:280px;height:auto}
@media (max-width:40rem){.home-top{display:block}.home-top img{display:block;width:260px;max-width:100%;margin:0 auto}}
.tool-list{list-style:none;padding:0;margin:.4rem 0 0}.tool-list li{margin:0 0 .9rem}
a.tool{font-weight:700;font-size:1.05rem;display:inline-block;padding:.3rem 0}.what{display:block}
.ver{font-size:13px;color:var(--labs-muted,#555);margin-left:.3rem}a.st{font-size:12px;margin-left:.4rem;text-decoration:none}
@media (max-width:40rem){a.tool{min-width:44px;padding:.7rem 0}.tool-list li{margin:0 0 .5rem}}
"""
    + BANNER_CSS
)


def folder_of(here: str) -> str | None:
    """The entry of LINES for the folder HERE ("" is the site root), or None when no entry covers it."""
    if here in LINES:
        return here
    above = (str(p) for p in PurePosixPath(here).parents)
    return next((p for p in above if LINES.get(p) or p == "docs"), None)  # docs/: docs_check.py reads its pages


def banner(here: str) -> str:
    """The line of the page in the folder HERE as HTML; nothing for a page without one."""
    line = LINES[here]
    return f'<p class="labs-banner">{line}</p>\n' if line else ""


def build_line(commit: str) -> str:
    """The end of every page: the build commit, short, with a link that holds it whole (the deploy reads that)."""
    if not re.fullmatch(r"[0-9a-f]{7,40}", commit):  # "unknown": check_site.py refuses the page
        return f'<p class="labs-build" lang="en" dir="ltr">Build commit: {escape(commit)}</p>'
    return (f'<p class="labs-build" lang="en" dir="ltr">Build commit: <a href="{LABS}/commit/{commit}">'
            f"<code>{commit[:8]}</code></a></p>")


def page(title: str, body: str, commit: str, depth: int = 1, here: str | None = None) -> str:
    """One page. `depth`: the number of folders below the site root (for the style link); `here`: its entry in
    LINES, or None for a page without a line."""
    css = "../" * depth + "site.css"
    home = "../" * depth or "./"
    nav = f'<p><a href="{home}">All tools</a></p>' if depth else ""
    return (
        "<!doctype html>\n"
        f'<html lang="en"><head><meta charset="utf-8">\n'
        f'<meta name="viewport" content="width=device-width, initial-scale=1">\n'
        f'<meta http-equiv="Content-Security-Policy" content="{CSP}">\n'
        f"<title>{escape(title)} - CamCraft Labs</title>\n"
        f'<link rel="stylesheet" href="{css}"></head>\n<body>\n'
        f"{'' if here is None else banner(here)}{nav}<h1>{escape(title)}</h1>\n{body}\n{build_line(commit)}\n</body></html>\n"
    )
