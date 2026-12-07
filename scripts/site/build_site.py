"""Build the Labs evaluation site into one folder (CamCraftLabs#88).

Provenance: our own design. Normally run through `scripts/site/build.sh`.

    python3 -I scripts/site/build_site.py --out OUT --gh gh.json [--live DIR] [--commit SHA]

--gh    issue and PR data from fetch_gh.py (the index status is computed from it)
--live  the built nclint-web folder; it is copied to <out>/nclint-web/ with the banner added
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

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import reports  # noqa: E402
import sitelib as sl  # noqa: E402
import status as stt  # noqa: E402

ROOT = HERE.parent.parent
LIVE_ID = "nclint-web"


def plain(cell: str) -> str:
    """A README table cell as plain text: links keep their text, backticks go."""
    cell = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", cell)
    return cell.replace("`", "").strip()


def readme_rows(text: str) -> list[tuple[str, str]]:
    """(name, description) of each row of the table that follows the heading "Utilities"."""
    rows, inside = [], False
    for line in text.splitlines():
        if line.startswith("#"):
            inside = line.lstrip("#").strip() == "Utilities"
        elif inside and line.startswith("|") and not re.match(r"^\|\s*-", line) and "Utility" not in line[:12]:
            cells = [c.strip() for c in line.strip().strip("|").split(" | ")]
            if len(cells) >= 3:
                rows.append((plain(cells[0]), plain(cells[1])))
    return rows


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


def add_live_page(live: Path, dest: Path, commit: str) -> None:
    """Copy the built nclint-web page and add the banner, the build commit and a link home."""
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(live, dest)
    index = dest / "index.html"
    html = index.read_text(encoding="utf-8")
    if "<main>" not in html:
        raise SystemExit("build_site: the nclint-web page has no <main>; cannot add the banner")
    nav = '<p><a href="../">All tools</a></p>'
    html = html.replace("<main>", f"<main>\n{sl.banner(commit)}\n{nav}", 1)
    index.write_text(html, encoding="utf-8")
    with open(dest / "style.css", "a", encoding="utf-8") as f:
        f.write(sl.BANNER_CSS)


def issue_link(repo: str, n: int) -> str:
    return f'<a href="https://github.com/{escape(repo)}/issues/{n}">#{n}</a>'


def pr_link(repo: str, n: int) -> str:
    return f'<a href="https://github.com/{escape(repo)}/pull/{n}">#{n}</a>'


def index_html(entries: list[dict], repo: str, commit: str, pages: set[str]) -> str:
    counts = {s: sum(1 for e in entries if e["status"] == s) for s in ("works", "partial", "planned", "unknown")}
    head = (
        f"<p>One row for each tool in the repository. Status is computed from the issues and merged pull "
        f"requests, not written by hand: <strong>{counts['works']}</strong> works, "
        f"<strong>{counts['partial']}</strong> partial, <strong>{counts['planned']}</strong> planned"
        + (f", <strong>{counts['unknown']}</strong> unknown" if counts["unknown"] else "")
        + '. The rules are in <a href="https://github.com/'
        + escape(repo)
        + '/blob/main/docs/decisions/88-evaluation-site.md">the decision file</a>.</p>'
    )
    rows = []
    for e in entries:
        name = escape(e["name"])
        if e["id"] in pages:
            name = f'<a href="{escape(e["id"])}/">{name}</a>'
        issues = " ".join(issue_link(repo, i["number"]) for i in e["issues"]) or "-"
        prs = " ".join(pr_link(repo, n) for n in e["prs"]) or "none"
        rem = (
            '<ul class="rem">' + "".join(f"<li>{escape(r)}</li>" for r in e["remaining"]) + "</ul>"
            if e["remaining"]
            else "nothing open"
        )
        rows.append(
            f"<tr><td>{name}</td><td>{escape(e['desc'])}</td>"
            f'<td><span class="st st-{e["status"]}">{e["status"]}</span></td>'
            f"<td>Issues: {issues}<br>Merged: {prs}</td><td>{rem}</td></tr>"
        )
    table = (
        "<table><thead><tr><th>Tool</th><th>What it does</th><th>Status</th>"
        "<th>Issues and merged PRs</th><th>What remains</th></tr></thead>\n<tbody>\n"
        + "\n".join(rows)
        + "\n</tbody></table>"
    )
    return sl.page("CamCraft Labs: tools under evaluation", head + table, commit, depth=0)


def compute_entries(readme: str, registry: dict, data: dict) -> list[dict]:
    by_row = {t["row"]: t for t in registry.get("tool", [])}
    entries = []
    for name, desc in readme_rows(readme):
        t = by_row.get(name)
        if t is None:
            print(f"build_site: warning: README row {name!r} has no entry in tools.toml", file=sys.stderr)
            st = {"status": "unknown", "issues": [], "prs": [], "remaining": ["not in scripts/site/tools.toml"]}
            entries.append({"id": re.sub(r"\W+", "-", name.lower()).strip("-"), "name": name, "desc": desc, **st})
            continue
        entries.append({"id": t["id"], "name": name, "desc": desc, **stt.tool_status(t["issues"], data)})
    missing = set(by_row) - {n for n, _ in readme_rows(readme)}
    for m in sorted(missing):
        print(f"build_site: warning: tools.toml entry {m!r} matches no README row", file=sys.stderr)
    return entries


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--gh", required=True, type=Path)
    ap.add_argument("--live", type=Path)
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
    pages = set()
    try:
        pages |= set(reports.build_all(a.root, a.out, commit))
    except reports.ReportError as e:
        print(f"build_site: report failed: {e}", file=sys.stderr)
        return 1
    if a.live:
        add_live_page(a.live, a.out / LIVE_ID, commit)
        pages.add(LIVE_ID)
    entries = compute_entries(readme, registry, data)
    (a.out / "index.html").write_text(index_html(entries, data["repo"], commit, pages), encoding="utf-8")
    print(f"built {a.out}: {len(entries)} tools, {len(pages)} pages")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
