"""Build the page of the SolidCraft plugins, /plugins/ (CamCraftLabs#1258). Provenance: our own code and design.

    python3 -I scripts/site/plugins_page.py OUT --commit SHA --gh gh.json    after build_site.py
    python3 -I scripts/site/plugins_page.py --check OUT                      exit 1 when a plugin or a link is missing

Each plugin with a release folder (release/solidcraft-<name>/) has one file plugins.d/<name>.toml: what it does, who it
is for, why it asks for each permission, what the install steps of its README say beyond the shared ones, and the words
of its strip of three pictures (strips.py). A plugin that is released from the repository of its own tool has no release
folder here: its file has `repo`, `changes` (the path of its changelog) and `early`, the notice in place of the pictures.
Its `guide` is linked for the SolidCraft version that it needs, when the release has no listing to read that from.

Version, date, permissions and the oldest SolidCraft version are never written by hand. fetch_gh.py reads them from the
plugin's repository: its latest release, and the solidcraft-workshop.json at that release's tag, which the release makes
from the package's own plugin.json. What cannot be read, or does not fit the release, is left out of the page.
"""

import json
import re
import sys
import tomllib
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import home  # noqa: E402
import sitelib as sl  # noqa: E402
import strips  # noqa: E402
import tool_registry  # noqa: E402

ROOT = HERE.parent.parent
SITE = "plugins"
CSS = "plugins.css"
VERSION = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+")
DAY = re.compile(r"([0-9]{4}-[0-9]{2}-[0-9]{2})T[0-9:.]+Z")
PERMISSION = re.compile(r"[A-Za-z0-9_.:-]{1,80}")
SOURCE = re.compile(r"https://github\.com/mkinney/[A-Za-z0-9._/-]+")
TOP = """<p>Free plugins for SolidCraft, the CAD program. This is true for all of them:</p>
<ul class="plugins-all">
<li>Free and open source, under the Apache-2.0 licence.</li>
<li>Independent: not made, reviewed or endorsed by the makers of SolidCraft, Tangency Labs.</li>
<li>A check and not a promise: a result can be wrong, so look at it yourself before you make a part.</li>
<li>They run inside SolidCraft's plugin sandbox, need no account and send nothing over the network.</li>
</ul>"""
# What the READMEs say about the install of every plugin.
INSTALL = """<h2 id="install">Good to know when you install</h2>
<p>SolidCraft shows what a plugin asks for, also its memory, before it installs it: read that screen. You can also
download the release's .zip (do not unzip it) and use <b>Install plugin…</b> on the same page; the Mac App Store build
of SolidCraft installs only this way.</p>"""
BANNER_END = "</strong> Build commit"
BANNER_NOTE = "</strong> This is about the website; the plugins below have releases of their own. Build commit"


class PluginsError(Exception):
    pass


def entries(folder: Path = HERE / "plugins.d", root: Path = ROOT) -> list[dict]:
    """The entries of plugins.d/, in their `order`: exactly one for each plugin with a release folder."""
    out = []
    for path in sorted(folder.glob("*.toml")):
        e = tomllib.loads(path.read_text(encoding="utf-8"))
        if not all(isinstance(e.get(k), str) and e[k].strip() for k in ("name", "what", "who", "source", "after")):
            raise PluginsError(f"plugins.d/{path.name}: needs name, what, who, source and after")
        if not SOURCE.fullmatch(e["source"]):
            raise PluginsError(f"plugins.d/{path.name}: source is not a repository of the project: {e['source']}")
        if ("repo" in e) != all(isinstance(e.get(k), str) and e[k].strip() for k in ("early", "changes")):
            raise PluginsError(f"plugins.d/{path.name}: repo, early and changes go together")
        if "guide" in e and not SOURCE.fullmatch(str(e["guide"]).partition("#")[0]):
            raise PluginsError(f"plugins.d/{path.name}: guide is not in a repository of the project: {e['guide']}")
        out.append(e | {"id": path.stem})
    have, want = sorted(e["id"] for e in out), home.plugin_names(root)
    if have != want:
        raise PluginsError(f"plugins.d has {', '.join(have) or 'nothing'}; the release folders are {', '.join(want)}")
    return sorted(out, key=lambda e: (e.get("order", 0), e["name"]))


def facts(raw: object) -> dict:
    """What the release data of one plugin (fetch_gh.py) says for sure: tag, version, day, needs, permissions. A value
    that is missing or odd is left out; the listing counts only when it is the listing of the released version."""
    raw = raw if isinstance(raw, dict) else {}
    tag = raw.get("tag")
    if not isinstance(tag, str) or not VERSION.fullmatch(tag.removeprefix("v")):
        return {}
    out: dict = {"tag": tag, "version": tag.removeprefix("v")}
    if m := DAY.fullmatch(str(raw.get("published"))):
        out["day"] = m.group(1)
    listing = raw.get("listing")
    if not isinstance(listing, dict) or listing.get("version") != out["version"]:
        return out
    if VERSION.fullmatch(str(listing.get("min_app_version"))):
        out["needs"] = listing["min_app_version"]
    asked = listing.get("permissions")
    if isinstance(asked, list) and all(isinstance(p, str) and PERMISSION.fullmatch(p) for p in asked):
        out["permissions"] = asked
    return out


def facts_html(f: dict) -> str:
    parts = []
    if "version" in f:
        parts.append(f"Version {f['version']}")
    if "day" in f:
        parts.append(f'released <time datetime="{f["day"]}">{f["day"]}</time>')
    if "needs" in f:
        parts.append(f"needs SolidCraft {f['needs']} or later")
    return f'<p class="plugin-facts">{" · ".join(parts)}</p>\n' if parts else ""


def asks_html(e: dict, f: dict) -> str:
    """The permissions of the release and why; nothing when they are not known. One that the entry gives no reason for
    is shown by its own name, so a new permission is never hidden. A reason with `permissions = []` is for what the
    listing cannot name (a capability, the memory), and is always said."""
    if "permissions" not in f:
        return ""
    left = list(f["permissions"])
    if not left:
        return f"<p><b>Asks for:</b> no permission. {escape(e.get('none', ''))}</p>\n"
    said = []
    for ask in e.get("asks", []):
        if all(p in left for p in ask["permissions"]):
            said.append(escape(ask["text"]))
            left = [p for p in left if p not in ask["permissions"]]
    said += [f"<code>{escape(p)}</code> (see the plugin's README)" for p in left]
    return f"<p><b>Asks for:</b> {'; '.join(said)}.</p>\n"


def install_html(e: dict, repo: str, f: dict) -> str:
    """The steps of the README. The folder is a permission, so its step shows only when the release asks for it."""
    folder = ""
    if e.get("folder") and any(p.startswith("files:") for p in f.get("permissions", [])):
        folder = (" For the folder, choose an empty one of your own, for example "
                  f"<code>Documents/SolidCraft/{escape(e['folder'])}</code>.")
    needs = ""
    if e.get("guide") and "needs" not in f:
        needs = f' <a href="{escape(e["guide"], quote=True)}">Its guide</a> says which SolidCraft version it needs.'
    return ("<p><b>Install:</b> in SolidCraft open <b>Preferences &gt; Plugins</b>, choose <b>Install from URL…</b>, "
            f"paste <code>{escape(repo)}</code>, then <b>Review package</b> and <b>Install</b>.{folder} "
            f"{escape(e['after'])}{needs}</p>\n")


def links(e: dict, repo: str, f: dict, tools: dict) -> list[tuple[str, str]]:
    base = f"https://github.com/{repo}"
    out = []
    if e.get("web"):
        if e["web"] not in tools:
            raise PluginsError(f"plugins.d/{e['id']}.toml: no web tool {e['web']!r} in the site registry")
        href = home.tool_href(tools[e["web"]])
        out.append((href if href.startswith("https://") else f"../{href}", "Try it in your browser"))
    out.append((f"{base}/releases/tag/{f['tag']}" if "tag" in f else f"{base}/releases/latest", "Release and download"))
    return out + [(e["source"], "Source"), (f"{base}/blob/main/{e.get('changes', 'CHANGELOG.md')}", "Changes"),
                  (f"{base}/issues/new/choose", "Report a problem")]


def section(e: dict, raw: object, tools: dict, root: Path = ROOT) -> str:
    repo, f, key = home.plugin_repo(e["id"], root), facts(raw), escape(e["id"], quote=True)
    items = "".join(f'<li><a href="{escape(href, quote=True)}">{escape(text)}</a></li>'
                    for href, text in links(e, repo, f, tools))
    who = e["who"][0].lower() + e["who"][1:]
    top = f'<p class="plugin-early">{escape(e["early"])}</p>' if "early" in e else strips.html(e["id"], "strips/", lazy=True)
    return (f'<section class="plugin" id="{key}">\n'
            f'<h2>{escape(e["name"])}</h2>\n{facts_html(f)}{top}\n'
            f'<p>{escape(e["what"])}</p>\n'
            f'<p><b>For:</b> {escape(who)}</p>\n{asks_html(e, f)}{install_html(e, repo, f)}'
            f'<ul class="plugin-links">{items}</ul>\n</section>')


def render(plugins: dict, commit: str, root: Path = ROOT) -> str:
    """The page. PLUGINS: owner/repo -> the release data that fetch_gh.py read."""
    tools = {t["id"]: t for t in tool_registry.load().get("tool", []) if t.get("web")}
    items = entries(root=root)
    jump = " ".join(f'<a href="#{escape(e["id"])}">{escape(e["name"])}</a>' for e in items)
    body = "\n".join([TOP, f'<p class="plugins-jump">{jump}</p>',
                      *(section(e, plugins.get(home.plugin_repo(e["id"], root)), tools, root) for e in items), INSTALL])
    html = sl.page("SolidCraft plugins", body, commit)
    # The site's banner stays (check_site.py wants it) and says that it is about this website.
    html = html.replace(BANNER_END, BANNER_NOTE, 1)
    html = html.replace("</head>", f'\n<link rel="stylesheet" href="{CSS}"></head>', 1)
    return html.replace("<body>", '<body class="plugins-page">', 1)


def write(out: Path, plugins: dict, commit: str, root: Path = ROOT) -> int:
    html = render(plugins, commit, root)
    folder = out / SITE
    folder.mkdir(parents=True, exist_ok=True)
    names = home.plugin_names(root)
    own = home.own_plugins(root)
    strips.copy(out, [n for n in names if n not in own])
    (folder / CSS).write_text((HERE / CSS).read_text(encoding="utf-8") + strips.css(), encoding="utf-8")
    (folder / "index.html").write_text(html, encoding="utf-8")
    return len(names)


def problems(out: Path, root: Path = ROOT) -> list[str]:
    """What the built page lacks: a plugin's section, its picture or one of its links; and the home page's link."""
    page = out / SITE / "index.html"
    if not page.is_file():
        return [f"{SITE}/index.html: missing"]
    html, bad = page.read_text(encoding="utf-8"), []
    changes = {e["id"]: e.get("changes", "CHANGELOG.md") for e in entries(root=root)}
    own = home.own_plugins(root)
    for name in home.plugin_names(root):
        m = re.search(rf'<section class="plugin" id="{re.escape(name)}">.*?</section>', html, re.S)
        if not m:
            bad.append(f"{SITE}/index.html: no section for the plugin {name}")
            continue
        base = f"https://github.com/{home.plugin_repo(name, root)}"
        for want in (f"{base}/releases/", f"{base}/blob/main/{changes[name]}", f"{base}/issues/new/choose"):
            if f'href="{want}' not in m.group(0):
                bad.append(f"{SITE}/index.html: {name} has no link to {want}")
        if name in own:  # an early version has a notice and no pictures
            if 'class="plugin-early"' not in m.group(0):
                bad.append(f"{SITE}/index.html: {name} does not say that it is an early version")
            continue
        pictures = re.findall(rf'src="(strips/{re.escape(name)}/[^"]+)"', m.group(0))
        if len(pictures) != 3 or not all((out / SITE / p).is_file() for p in pictures):
            bad.append(f"{SITE}/index.html: {name} does not have its three pictures")
    # The part after the shared top bar, which links the page everywhere.
    if f'href="{SITE}/"' not in (out / "index.html").read_text(encoding="utf-8").split("</nav>")[-1]:
        bad.append(f"index.html: the home page does not link {SITE}/")
    return bad


def main(argv: list[str]) -> int:
    try:
        if len(argv) == 2 and argv[0] == "--check":
            bad = problems(Path(argv[1]))
            for b in bad:
                print(f"plugins: {b}", file=sys.stderr)
            print(f"plugins: {'FAILED, ' + str(len(bad)) + ' problem(s)' if bad else 'ok'}")
            return 1 if bad else 0
        if len(argv) == 5 and argv[1] == "--commit" and argv[3] == "--gh":
            data = json.loads(Path(argv[4]).read_text(encoding="utf-8"))
            print(f"plugins: {write(Path(argv[0]), data.get('plugins', {}), argv[2])} plugins")
            return 0
    except (PluginsError, strips.StripError, home.HomeError, ValueError, KeyError, OSError) as e:
        print(f"plugins: {e}", file=sys.stderr)
        return 1
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
