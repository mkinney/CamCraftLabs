"""Short addresses of external tools on the Labs site: <site>/<id>/ leads to the tool's own page.

Provenance: our own code; `http-equiv=refresh` is of the HTML Living Standard (as in docs_moved.py).

    python3 -I scripts/site/short_address.py --check OUT    exit 1 when a short address is missing or leads elsewhere

A tool of the registry with a `url` and `short = true` gets one small static page, written by build_site.py. The page
sends the browser on without a script and has a link for a browser that does not go on by itself. check_site.py allows
the outside address in that one tag of that one page, and only when it is exactly the `url` of the registry.
"""

import re
import sys
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import sitelib as sl  # noqa: E402
import tool_registry  # noqa: E402

FOLDER = re.compile(r"[a-z0-9][a-z0-9-]*")


def tools(registry: dict | None = None) -> dict[str, dict]:
    """folder -> tool, for each web tool with a short address."""
    registry = tool_registry.load() if registry is None else registry
    out = {}
    for t in registry.get("tool", []):
        if not t.get("short"):
            continue
        if not t.get("web") or "url" not in t or not FOLDER.fullmatch(t["id"]):
            raise ValueError(f"{t['id']}: a short address needs web = true, a url and a plain folder name as id")
        tool_registry.external_url(t["url"])
        out[t["id"]] = t
    return out


def refresh(tool: dict) -> str:
    return f'<meta http-equiv="refresh" content="0; url={escape(tool["url"], quote=True)}">'


def link(tool: dict) -> str:
    return f'<a href="{escape(tool["url"], quote=True)}">Go to {escape(tool["label"])}</a>'


def page(tool: dict, commit: str) -> str:
    body = f"<p>{escape(tool['description'])}</p>\n<p>This tool has a page of its own. {link(tool)}</p>"
    return sl.page(tool["label"], body, commit).replace("<title>", f"{refresh(tool)}\n<title>", 1)


def write(out: Path, commit: str, registry: dict | None = None) -> list[str]:
    """Write the page of each short address into OUT. Refuses a folder that the site already has."""
    made = tools(registry)
    for folder, tool in made.items():
        (out / folder).mkdir()
        (out / folder / "index.html").write_text(page(tool, commit), encoding="utf-8")
    return list(made)


def without_refresh(rel: Path, text: str, registry: dict | None = None) -> str:
    """TEXT of the page at REL without the refresh tag that its short address must have; any other text as it is."""
    tool = tools(registry).get(rel.parts[0]) if len(rel.parts) == 2 and rel.name == "index.html" else None
    return text.replace(refresh(tool), "", 1) if tool else text


def problems(out: Path, registry: dict | None = None) -> list[str]:
    bad = []
    for folder, tool in tools(registry).items():
        file = out / folder / "index.html"
        text = file.read_text(encoding="utf-8") if file.is_file() else ""
        if text.count(refresh(tool)) != 1 or text.lower().count('http-equiv="refresh"') != 1:
            bad.append(f"{folder}/index.html: does not send the browser to {tool['url']}")
        if link(tool) not in text:
            bad.append(f"{folder}/index.html: no link to {tool['url']}")
    return bad


def main(argv: list[str]) -> int:
    if len(argv) != 2 or argv[0] != "--check":
        print(__doc__, file=sys.stderr)
        return 2
    try:
        bad = problems(Path(argv[1]))
    except (ValueError, OSError) as e:
        bad = [str(e)]
    for b in bad:
        print(f"short_address: {b}", file=sys.stderr)
    print(f"short_address: {'FAILED, ' + str(len(bad)) + ' problem(s)' if bad else 'ok'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
