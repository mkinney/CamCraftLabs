"""Lists what the deploy step copies, one item per line (CamCraftLabs#89).

Provenance: our own script.

    python3 -I scripts/site/items.py SITE_DIR [TOOL]

No TOOL: each web tool folder of tools.toml that the build made (in the order of tools.toml), then
"index" last, so a page is on the server before the index links it. With TOOL: that folder, then
"index" (a manual run for one tool). The index item carries the shared site.css and the cache rules,
and a tool's pages name site.css by its content hash (CamCraftLabs#329: `examples/index.html` links
`../../site.css?v=...`), so it must go up with the tool, or a browser would keep the old site.css
under the new address. TOOL must be a tool with `web = true` and a folder in SITE_DIR.
Exit 2 with a message for anything else.
"""

import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent


def web_tools() -> list[str]:
    """The ids of the web tools that have a page on this site. A tool with its own `url`
    (CamCraftLabs#994) has no folder here, so it is not a deploy item."""
    reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
    return [t["id"] for t in reg.get("tool", []) if t.get("web") and not t.get("url")]


def items(site: Path, tool: str = "") -> list[str]:
    web = web_tools()
    if tool:
        if tool not in web:
            raise ValueError(f"'{tool}' is not a web tool of tools.toml (web tools: {', '.join(web)})")
        if not (site / tool / "index.html").is_file():
            raise ValueError(f"{site} has no page for '{tool}'")
        return [tool, "index"]
    built = [t for t in web if (site / t / "index.html").is_file()]
    missing = [t for t in web if t not in built]
    if missing:
        raise ValueError(f"the build made no page for: {', '.join(missing)}")
    return [*built, "index"]


def main() -> int:
    if len(sys.argv) not in (2, 3):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        out = items(Path(sys.argv[1]), sys.argv[2] if len(sys.argv) == 3 else "")
    except (ValueError, OSError) as e:
        print(f"items: {e}", file=sys.stderr)
        return 2
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
