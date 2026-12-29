"""The Labs site on Cloudflare Pages (CamCraftLabs#338): the folder that is uploaded, and the facts that
the deploy job reads from wrangler.

Provenance: our own script. Pages limits and rules from the Cloudflare Pages documentation
(pages/platform/limits: 20,000 files and 25 MiB a file on the Free plan; pages/configuration/
serving-pages: a missing file falls back to the root index.html unless the site has a 404.html).

    python3 -I scripts/site/pages.py stage SITE_DIR STAGE_DIR
        Copy the built site (scripts/site/build.sh) into an empty STAGE_DIR for `wrangler pages
        deploy`: every file but the DreamHost `.htaccess`, plus `_headers` (scripts/site/pages_headers)
        and a plain `404.html`. The pages of nc2sc and pdf2sc get a folder for their version
        (tool_versions.py, CamCraftLabs#1530). Refuses a site whose links have no content version, a file over
        25 MiB, more than 20,000 files, or a file name that Pages would read as its own config.
    python3 -I scripts/site/pages.py domain LIST_JSON PROJECT
        The project's pages.dev domain from `wrangler pages project list --json`; prints nothing
        (exit 0) when the project does not exist yet.
    python3 -I scripts/site/pages.py has-domain LIST_JSON PROJECT NAME
        "yes" when NAME (a custom domain) is one of the project's domains, else "no".
    python3 -I scripts/site/pages.py alias PROJECT_DOMAIN BRANCH
        The address of a branch's latest preview, https://<branch>.<project domain>/.
    python3 -I scripts/site/pages.py deployed OUTPUT_FILE [ALIAS]
        The deployment of `wrangler pages deploy` from its WRANGLER_OUTPUT_FILE_PATH file, as
        url=, alias= and environment= lines for $GITHUB_OUTPUT. With ALIAS: the deploy must have
        updated that branch address, else exit 1.
Exit 1: a refusal or no deployment in the output file. Exit 2: bad arguments.
"""

import json
import re
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import tool_versions  # noqa: E402
import topbar  # noqa: E402
import versions  # noqa: E402

MAX_FILE = 25 * 1024 * 1024
MAX_FILES = 20_000
# Files that Pages reads as configuration of the site when they are at its root.
CONFIG = {"_headers", "_redirects", "_routes.json", "_worker.js", "functions"}
DROP = {".htaccess"}
NOT_FOUND = """<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Not found - CamCraft Labs</title>$icon</head>
<body><p>This page is not on the Labs site. <a href="/">The list of Labs tools</a>.</p></body>
</html>
"""
# A Pages branch alias: lower case letters, digits and '-' (we choose the branch names: pr-<N>, main).
BRANCH = re.compile(r"^[a-z0-9](?:[a-z0-9-]{0,26}[a-z0-9])?$")
DOMAIN = re.compile(r"^[a-z0-9-]+\.pages\.dev$")


class PagesError(Exception):
    pass


def stage(site: Path, out: Path) -> list[str]:
    """Copy SITE into the empty folder OUT for Pages. Returns the staged paths (relative, sorted)."""
    if not (site / "index.html").is_file():
        raise PagesError(f"{site} has no index.html: run scripts/site/build.sh first")
    if out.exists() and any(out.iterdir()):
        raise PagesError(f"{out} is not empty")
    bad = versions.Versions(site).problems()
    if bad:
        raise PagesError(f"links without their content version ({len(bad)}), first: {bad[0]}")
    files = sorted(p for p in site.rglob("*") if p.is_file() and p.name not in DROP)
    for f in files:
        rel = f.relative_to(site)
        if rel.parts[0] in CONFIG or rel.as_posix() == "404.html":
            raise PagesError(f"{rel}: Pages would read this name as its own file")
        if f.stat().st_size > MAX_FILE:
            raise PagesError(f"{rel}: {f.stat().st_size} bytes, over the 25 MiB a file of Pages")
    if len(files) + 2 > MAX_FILES:
        raise PagesError(f"{len(files) + 2} files, over the {MAX_FILES} of a Pages site")
    out.mkdir(parents=True, exist_ok=True)
    for f in files:
        dest = out / f.relative_to(site)
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(f, dest)
    try:
        tool_versions.split(out)
    except tool_versions.ToolVersionError as e:
        raise PagesError(str(e)) from e
    shutil.copyfile(HERE / "pages_headers", out / "_headers")
    # Pages answers a wrong address at any depth with this page, so its icon has an address from the root.
    icon = site / topbar.ICON
    link = f'<link rel="icon" href="/{topbar.ICON}?v={versions.file_token(icon)}" type="image/svg+xml">' if icon.is_file() else ""
    (out / "404.html").write_text(NOT_FOUND.replace("$icon", link), encoding="utf-8")
    staged = sorted(p.relative_to(out).as_posix() for p in out.rglob("*") if p.is_file())
    if len(staged) > MAX_FILES:
        raise PagesError(f"{len(staged)} files, over the {MAX_FILES} of a Pages site")
    return staged


def projects(text: str) -> list[dict]:
    """The list that `wrangler pages project list --json` prints (from its first line that opens it)."""
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line.lstrip().startswith("[")), None)
    if start is None:
        raise PagesError("no project list in the wrangler output")
    data = json.loads("\n".join(lines[start:]))
    if not isinstance(data, list):
        raise PagesError("the wrangler project list is not a list")
    return data


def domains(projects: list[dict], name: str) -> list[str] | None:
    """The domains of project NAME (its pages.dev domain and any custom domain), or None."""
    for p in projects:
        if p.get("Project Name") == name:
            return [d.strip() for d in str(p.get("Project Domains", "")).split(",") if d.strip()]
    return None


def domain(projects: list[dict], name: str) -> str:
    """The pages.dev domain of project NAME, or "" when there is no such project."""
    found = domains(projects, name)
    if found is None:
        return ""
    for d in found:
        if DOMAIN.match(d):
            return d
    raise PagesError(f"project {name} has no pages.dev domain: {found!r}")


def alias(project_domain: str, branch: str) -> str:
    if not DOMAIN.match(project_domain):
        raise PagesError(f"not a pages.dev domain: {project_domain!r}")
    if not BRANCH.match(branch):
        raise PagesError(f"not a branch name that Pages keeps as it is: {branch!r}")
    return f"https://{branch}.{project_domain}/"


def deployed(output: str, want_alias: str = "") -> dict[str, str]:
    """The last pages-deploy-detailed entry of a wrangler output file (one JSON object a line).
    WANT_ALIAS: the branch address that the deploy must have updated (a preview)."""
    found = None
    for line in output.splitlines():
        line = line.strip()
        if line:
            entry = json.loads(line)
            if entry.get("type") == "pages-deploy-detailed":
                found = entry
    if found is None or not str(found.get("url", "")).startswith("https://"):
        raise PagesError("the wrangler output has no Pages deployment")
    got = str(found.get("alias") or "")
    if want_alias and got.rstrip("/") != want_alias.rstrip("/"):
        raise PagesError(f"the deploy updated the address {got or '(none)'}, not {want_alias}")
    return {
        "url": found["url"],
        "alias": found.get("alias") or "",
        "environment": found.get("environment") or "",
    }


def main(argv: list[str]) -> int:
    cmd, args = (argv[0], argv[1:]) if argv else ("", [])
    want = {"stage": (2,), "domain": (2,), "has-domain": (3,), "alias": (2,), "deployed": (1, 2)}
    if len(args) not in want.get(cmd, ()):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        if cmd == "stage":
            n = len(stage(Path(args[0]), Path(args[1])))
            print(f"pages: staged {n} files in {args[1]}")
        elif cmd in ("domain", "has-domain"):
            listed = projects(Path(args[0]).read_text(encoding="utf-8"))
            if cmd == "domain":
                print(domain(listed, args[1]))
            else:
                print("yes" if args[2] in (domains(listed, args[1]) or []) else "no")
        elif cmd == "alias":
            print(alias(args[0], args[1]))
        else:
            out = deployed(Path(args[0]).read_text(encoding="utf-8"), args[1] if len(args) == 2 else "")
            for k, v in out.items():
                print(f"{k}={v}")
    except (PagesError, OSError, ValueError) as e:
        print(f"pages: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
