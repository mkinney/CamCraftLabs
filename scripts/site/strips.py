"""The strip of three pictures that says what a SolidCraft plugin does: on the page /plugins/ and at the top of the
page /machinability/. Provenance: our own code; the form is that of nc2sc's web page.

The words are the `[[strip]]` entries of plugins.d/<name>.toml, the pictures are in strips/<name>/ (strips/README.md says
where each comes from). plugins_page.py copies them to <out>/plugins/strips/, one copy for all pages.
"""

import shutil
import tomllib
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
PICTURES = HERE / "strips"
ENTRIES = HERE / "plugins.d"
FOLDER = "plugins/strips"  # on the site
CSS = PICTURES / "strip.css"
MOST = 40_000  # bytes of one picture
KEYS = {"picture", "text", "alt"}


class StripError(Exception):
    pass


def steps(name: str, entries: Path = ENTRIES, pictures: Path = PICTURES) -> list[dict]:
    """The three steps of the strip of the plugin NAME, each with its picture there."""
    path = entries / f"{name}.toml"
    out = tomllib.loads(path.read_text(encoding="utf-8")).get("strip", [])
    if len(out) != 3 or any(set(s) != KEYS or not all(isinstance(v, str) and v.strip() for v in s.values()) for s in out):
        raise StripError(f"plugins.d/{path.name}: needs three [[strip]] entries, each with picture, text and alt")
    for s in out:
        picture = pictures / name / s["picture"]
        if picture.suffix not in (".webp", ".svg") or not picture.is_file():
            raise StripError(f"plugins.d/{path.name}: no picture strips/{name}/{s['picture']}")
        if picture.stat().st_size >= MOST:
            raise StripError(f"strips/{name}/{s['picture']}: {picture.stat().st_size} bytes, less than {MOST} wanted")
    return out


def html(name: str, folder: str, lazy: bool = False) -> str:
    """The strip. FOLDER: the way from the page to <out>/plugins/strips/."""
    load = ' loading="lazy"' if lazy else ""
    items = "".join(
        f'<li><img src="{folder}{escape(name, quote=True)}/{escape(s["picture"], quote=True)}" width="320" height="200"{load} '
        f'alt="{escape(s["alt"], quote=True)}"><span>{escape(s["text"])}</span></li>\n' for s in steps(name))
    return f'<ol class="labs-strip">\n{items}</ol>'


def css() -> str:
    return CSS.read_text(encoding="utf-8")


def copy(out: Path, names: list[str]) -> None:
    """The pictures of the strips of NAMES, for all pages of the site."""
    for name in names:
        folder = out / FOLDER / name
        folder.mkdir(parents=True, exist_ok=True)
        for s in steps(name):
            shutil.copyfile(PICTURES / name / s["picture"], folder / s["picture"])
