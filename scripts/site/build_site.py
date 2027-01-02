"""Build the Labs evaluation site into one folder (CamCraftLabs#88).

Provenance: our own design. Normally run through `scripts/site/build.sh`.

    python3 -I scripts/site/build_site.py --out OUT --gh gh.json [--live [ID=]DIR ...] [--commit SHA]

--gh    issue and PR data from fetch_gh.py (the index status is computed from it)
--live  a built browser page; it is copied to <out>/<ID>/ with its line (sitelib.LINES) added. Give it once for
        each page. A bare DIR is the nclint-web page (ID nclint-web).
"""

import argparse
import json
import re
import shutil
import subprocess
import sys
from html import escape
from pathlib import Path
from urllib.parse import quote_plus

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import home  # noqa: E402
import tool_registry  # noqa: E402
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


def top_of_page(tool: str) -> str:
    """What the site puts at the top of a browser page: its line and a link home."""
    return f'{sl.banner(tool)}<p><a href="../">All tools</a></p>'


def add_live_page(live: Path, dest: Path, commit: str) -> None:
    """Copy a built browser page and add its line, a link home and, at the end, the build commit."""
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(live, dest)
    index = dest / "index.html"
    html = index.read_text(encoding="utf-8")
    if "<main>" not in html or "</main>" not in html:
        raise SystemExit(f"build_site: the {dest.name} page has no <main>; cannot add its line")
    html = html.replace("<main>", f"<main>\n{top_of_page(dest.name)}", 1)
    top, end = html.rsplit("</main>", 1)
    html = f"{top}{sl.build_line(commit)}\n</main>{end}"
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


def own_repository(repo: str, own: dict) -> str:
    """The evidence of a tool that lives in a repository of its own: its latest release and the number of its
    merged pull requests, as fetch_gh.py read them. What was not read is not said."""
    base = f"https://github.com/{escape(repo)}"
    rows = [f'Repository: <a href="{base}">{escape(repo)}</a>']
    tag, day = str(own.get("tag", "")), str(own.get("published", ""))[:10]
    if home.TAG.fullmatch(tag):
        when = f" ({day})" if re.fullmatch(r"\d{4}-\d{2}-\d{2}", day) else ""
        rows.append(f'Latest release: <a href="{base}/releases/tag/{tag}">{tag}</a>{when}')
    if isinstance(own.get("merged"), int):
        rows.append(f'Merged pull requests: <a href="{base}/pulls?q=is%3Apr+is%3Amerged">{own["merged"]}</a>')
    return f'<details class="ev"><summary>Evidence</summary><p>{"<br>".join(rows)}</p></details>'


def evidence(e: dict, repo: str) -> str:
    """The issue and PR numbers behind one computed status, in one collapsed block."""
    if "repo" in e:
        return own_repository(e["repo"], e.get("own") or {})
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


def status_html(entries: list[dict], repo: str, commit: str) -> str:
    """status/: the computed status of each web tool and the issue and PR numbers behind it
    (CamCraftLabs#997 moved them off the home page). The rules are unchanged (status.py)."""
    head = (
        "<p>The status of each CamCraft Labs web tool, and what it is computed from. "
        'For what each tool does, see <a href="../">the home page</a>.</p>'
    )
    sections = []
    for key, title in GROUPS:
        rows = []
        for e in (e for e in entries if e["group"] == key):
            label = LABELS.get(e["status"], e["status"])
            rows.append(
                f'<tr id="{escape(e["id"])}"><td><a href="{escape(e.get("url", "../" + e["id"] + "/"), quote=True)}">{escape(e["name"])}</a></td><td>{escape(e["desc"])}</td>'
                f'<td><span class="st st-{escape(label)}">{escape(label)}</span>{remains_html(e, repo)}{evidence(e, repo)}</td></tr>'
            )
        if rows:
            sections.append(
                f"<h2>{escape(title)}</h2>\n<table><thead><tr><th>Tool</th><th>What it does</th><th>Status</th>"
                "</tr></thead>\n<tbody>\n" + "\n".join(rows) + "\n</tbody></table>"
            )
    foot = (
        '<footer class="muted"><p>Status is computed from the issues and merged pull requests: '
        "<strong>works</strong> when every tracked issue is done, <strong>pilot</strong> when work is "
        "merged and some remains, <strong>planned</strong> when nothing is merged yet. A person sets the word for "
        "the support page, a <strong>prototype</strong>, and for a tool that has a repository of its own: "
        "<strong>alpha</strong> is an early version to try out, not for real work. The rules are in "
        f'<a href="https://github.com/{escape(repo)}/blob/main/docs/decisions/88-evaluation-site.md">'
        "the decision file</a>; the issue and pull-request numbers behind each status are under "
        "<em>Evidence</em>. The command-line tools are not on this site; they are in "
        f'<a href="https://github.com/{escape(repo)}">the repository</a>.</p></footer>'
    )
    body = head + "\n".join(sections) + "\n" + foot
    return sl.page("Tool status and evidence", body, commit, depth=1, here="status")


def set_state(tool: dict, data: dict) -> dict:
    """The computed status of one tool, with the word that a person set for it (tools.toml, `state`)."""
    out = stt.tool_status(tool["issues"], data)
    if "state" in tool:
        out["status"] = tool["state"]
    if "repo" in tool:
        out |= {"repo": tool["repo"], "own": data.get("tools", {}).get(tool["repo"])}
    return out


def compute_entries(readme: str, registry: dict, data: dict) -> list[dict]:
    """One entry for each registered web tool that has a README row. Other tools are not listed."""
    by_row = {t["row"]: t for t in registry.get("tool", [])}
    rows = readme_rows(readme)
    entries = []
    for name, desc in rows:
        t = by_row.get(name)
        if t is None:
            print(f"build_site: warning: README row {name!r} has no entry in tools.toml", file=sys.stderr)
        elif t.get("web"):
            entry = {"id": t["id"], "group": t["group"], "name": name, "desc": desc, "search": t.get("search", name), **({"url": tool_registry.external_url(t["url"])} if "url" in t else {})}
            entries.append(entry | set_state(t, data))
    for t in registry.get("tool", []):
        if ("url" in t or "repo" in t) and t.get("web") and t["row"] not in {n for n, _ in rows}:
            entries.append({"id": t["id"], "group": t["group"], "name": t["row"],
                            "desc": t["description"], "search": t.get("search", t["row"]),
                            **({"url": tool_registry.external_url(t["url"])} if "url" in t else {})}
                           | set_state(t, data))
    for m in sorted(set(by_row) - {n for n, _ in rows} - {t["row"] for t in registry.get("tool", []) if "url" in t or "repo" in t}):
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
    registry = tool_registry.load()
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
    (a.out / "status").mkdir()
    (a.out / "status" / "index.html").write_text(status_html(entries, data["repo"], commit), encoding="utf-8")
    statuses = {e["id"]: e["status"] for e in entries}
    page = home.render(home.entries(), registry, statuses, data.get("releases", {}), home.docs(a.root),
                       data["repo"], commit, a.root)
    (a.out / "index.html").write_text(page, encoding="utf-8")
    shutil.copyfile(home.DRAWING, a.out / home.PICTURE)
    print(f"built {a.out}: {len(entries)} web tools")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
