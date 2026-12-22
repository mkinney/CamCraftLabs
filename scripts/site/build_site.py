"""Build the Labs evaluation site into one folder (CamCraftLabs#88).

Provenance: our own design. Normally run through `scripts/site/build.sh`.

    python3 -I scripts/site/build_site.py --out OUT --gh gh.json [--live [ID=]DIR ...] [--commit SHA]

--gh    issue and PR data from fetch_gh.py (the index status is computed from it)
--live  a built browser page; it is copied to <out>/<ID>/ with the banner added. Give it once for
        each page. A bare DIR is the nclint-web page (ID nclint-web).
"""

import argparse
import json
import re
import shutil
import subprocess
import sys
import tomllib
from html import escape
from pathlib import Path
from urllib.parse import quote_plus

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import sitelib as sl  # noqa: E402
import status as stt  # noqa: E402

ROOT = HERE.parent.parent
LIVE_ID = "nclint-web"


def plain(cell: str) -> str:
    """A README table cell as plain text: links keep their text, backticks go."""
    cell = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", cell)
    return cell.replace("`", "").strip()


def readme_table(text: str) -> list[list[str]]:
    """The cells of each body row of the table that follows the heading "Utilities" (no header row)."""
    rows, inside, header = [], False, False
    for line in text.splitlines():
        if line.startswith("#"):
            inside, header = line.lstrip("#").strip() == "Utilities", True
        elif inside and line.startswith("|"):
            if re.match(r"^\|\s*-", line):
                header = False
            elif not header:
                rows.append([c.strip() for c in line.strip().removeprefix("|").removesuffix("|").split(" | ")])
    return rows


def readme_rows(text: str) -> list[tuple[str, str]]:
    """(name, description) of each row of the table that follows the heading "Utilities"."""
    return [(plain(c[0]), plain(c[1])) for c in readme_table(text) if len(c) >= 3]


def commit_id(root: Path, given: str | None) -> str:
    if given:
        return given
    try:
        out = subprocess.run(
            ["git", "rev-parse", "HEAD"], cwd=root, capture_output=True, text=True, check=True
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        out = ""
    return out or "unknown"


def live_arg(value: str) -> tuple[str, Path]:
    """`ID=DIR` or a bare `DIR` (the nclint-web page) of --live."""
    page_id, sep, folder = value.partition("=")
    if not sep:
        return LIVE_ID, Path(value)
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]*", page_id):
        raise argparse.ArgumentTypeError(f"--live: bad page id {page_id!r}")
    return page_id, Path(folder)


def add_live_page(live: Path, dest: Path, commit: str) -> None:
    """Copy a built browser page and add the banner, the build commit and a link home."""
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(live, dest)
    index = dest / "index.html"
    html = index.read_text(encoding="utf-8")
    if "<main>" not in html:
        raise SystemExit(f"build_site: the {dest.name} page has no <main>; cannot add the banner")
    nav = '<p><a href="../">All tools</a></p>'
    html = html.replace("<main>", f"<main>\n{sl.banner(commit)}\n{nav}", 1)
    index.write_text(html, encoding="utf-8")
    with open(dest / "style.css", "a", encoding="utf-8") as f:
        f.write(sl.BANNER_CSS)


def issue_link(repo: str, n: int) -> str:
    return f'<a href="https://github.com/{escape(repo)}/issues/{n}">#{n}</a>'


def pr_link(repo: str, n: int) -> str:
    return f'<a href="https://github.com/{escape(repo)}/pull/{n}">#{n}</a>'


GROUPS = (
    ("check", "Check posted G-code"),
    ("facts", "Control facts"),
    ("review", "Review and project tools"),
)


# The word shown for a computed status (CamCraftLabs#457: works / pilot / planned). The rules that
# compute the status are unchanged (status.py, docs/decisions/88-evaluation-site.md).
LABELS = {"works": "works", "partial": "pilot", "planned": "planned", "unknown": "unknown"}


def open_issues_url(repo: str, terms: str | list[str]) -> str:
    """A GitHub search for the open issues whose title holds the term, or one of several terms."""
    terms = [terms] if isinstance(terms, str) else terms
    # The qualifier stands at each term: `in:title ("a" OR "b")` also matches issue bodies.
    title = " OR ".join(f'in:title "{t}"' for t in terms)
    q = quote_plus(f"is:issue is:open {title if len(terms) == 1 else f'({title})'}")
    return f"https://github.com/{escape(repo)}/issues?q={q}"


def evidence(e: dict, repo: str) -> str:
    """The issue and PR numbers behind one computed status, in one collapsed block."""
    issues = ", ".join(f"{issue_link(repo, i['number'])} ({i['state']})" for i in e["issues"]) or "none"
    prs = " ".join(pr_link(repo, n) for n in e["prs"]) or "none"
    rem = "".join(f"<li>{escape(r)}</li>" for r in e["remaining"])
    return (
        '<details class="ev"><summary>Evidence</summary>'
        f"<p>Tracked issues: {issues}<br>Merged pull requests: {prs}</p>"
        + (f'<p>Open "Done means" items:</p><ul class="rem">{rem}</ul>' if rem else "")
        + "</details>"
    )


def remains_html(e: dict, repo: str) -> str:
    """The "Work remains" phrase of one tool; empty when nothing remains. It links the search for open
    issues only when a tracked issue is open: one closed as not planned is not in that search."""
    if not e["remaining"]:
        return ""
    what = "see Evidence"
    if any(i["state"] == "open" for i in e["issues"]):
        what = f'<a href="{open_issues_url(repo, e.get("search") or e["name"])}">open issues</a>'
    return f'<p class="remains">Work remains: {what}</p>'


def index_html(entries: list[dict], repo: str, commit: str) -> str:
    """The index: the web tools only, in the three groups of the live hand-made index. A tool with
    its own `url` (CamCraftLabs#994) links out to that address; the others link to their folder."""
    head = (
        "<p>The CamCraft Labs tools that run in the browser.</p>\n"
        '<p class="docs-link"><a href="docs/">Translated docs (unofficial preview)</a>: some pages of the CamCraft '
        "user guide and the SolidCraft book in Chinese (zh-CN), German and French, machine translated and not "
        "reviewed (CamCraftLabs#768).</p>"
    )
    sections = []
    for key, title in GROUPS:
        rows = []
        for e in (e for e in entries if e["group"] == key):
            label = LABELS.get(e["status"], e["status"])
            if e.get("url"):
                name = f'<a href="{escape(e["url"])}" rel="noopener">{escape(e["name"])}</a>'
            else:
                name = f'<a href="{escape(e["id"])}/">{escape(e["name"])}</a>'
            rows.append(
                f"<tr><td>{name}</td><td>{escape(e['desc'])}</td>"
                f'<td><span class="st st-{escape(label)}">{escape(label)}</span>{remains_html(e, repo)}{evidence(e, repo)}</td></tr>'
            )
        if rows:
            sections.append(
                f"<h2>{escape(title)}</h2>\n<table><thead><tr><th>Tool</th><th>What it does</th><th>Status</th>"
                "</tr></thead>\n<tbody>\n" + "\n".join(rows) + "\n</tbody></table>"
            )
    foot = (
        '<footer class="muted"><p>Status is computed from the issues and merged pull requests, not written by '
        "hand: <strong>works</strong> when every tracked issue is done, <strong>pilot</strong> when work is "
        "merged and some remains, <strong>planned</strong> when nothing is merged yet. The rules are in "
        f'<a href="https://github.com/{escape(repo)}/blob/main/docs/decisions/88-evaluation-site.md">'
        "the decision file</a>; the issue and pull-request numbers behind each status are under "
        "<em>Evidence</em>. The command-line tools are not on this site; they are in "
        f'<a href="https://github.com/{escape(repo)}">the repository</a>.</p></footer>'
    )
    body = head + "\n".join(sections) + "\n" + foot
    return sl.page("CamCraft Labs: tools under evaluation", body, commit, depth=0)


def compute_entries(readme: str, registry: dict, data: dict) -> list[dict]:
    """One entry for each registered web tool: the tools with a README row, and the tools with their
    own web address (`url`, CamCraftLabs#994). Other tools are not listed."""
    by_row = {t["row"]: t for t in registry.get("tool", []) if "row" in t}
    rows = readme_rows(readme)
    entries = []
    for name, desc in rows:
        t = by_row.get(name)
        if t is None:
            print(f"build_site: warning: README row {name!r} has no entry in tools.toml", file=sys.stderr)
        elif t.get("web"):
            entry = {"id": t["id"], "group": t["group"], "name": name, "desc": desc, "search": t.get("search", name)}
            entries.append(entry | stt.tool_status(t["issues"], data))
    for t in registry.get("tool", []):
        if t.get("web") and t.get("url"):
            entry = {
                "id": t["id"],
                "group": t["group"],
                "name": t.get("label", t["id"]),
                "desc": t["desc"],
                "search": t.get("search", t["id"]),
                "url": t["url"],
            }
            entries.append(entry | stt.tool_status(t.get("issues", []), data))
    for m in sorted(set(by_row) - {n for n, _ in rows}):
        print(f"build_site: warning: tools.toml entry {m!r} matches no README row", file=sys.stderr)
    return entries


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--gh", required=True, type=Path)
    ap.add_argument("--live", type=live_arg, action="append", default=[])
    ap.add_argument("--commit")
    ap.add_argument("--root", type=Path, default=ROOT)
    a = ap.parse_args(argv)
    a.out = a.out.resolve()  # the tools run in the repository root
    commit = commit_id(a.root, a.commit)
    data = json.loads(a.gh.read_text(encoding="utf-8"))
    registry = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
    readme = (a.root / "README.md").read_text(encoding="utf-8")

    if a.out.exists():
        shutil.rmtree(a.out)
    a.out.mkdir(parents=True)
    (a.out / "site.css").write_text(sl.SITE_CSS, encoding="utf-8")
    # The cache rules of the server (CamCraftLabs#329), deployed with the index.
    shutil.copyfile(HERE / "htaccess", a.out / ".htaccess")
    for page_id, folder in a.live:
        add_live_page(folder, a.out / page_id, commit)
    entries = compute_entries(readme, registry, data)
    (a.out / "index.html").write_text(index_html(entries, data["repo"], commit), encoding="utf-8")
    print(f"built {a.out}: {len(entries)} web tools")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
