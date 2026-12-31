"""Fetch issue and merged-PR data of this repository with `gh` into one JSON file (CamCraftLabs#88).

Provenance: our own script over the public GitHub CLI.

    python3 -I scripts/site/fetch_gh.py OUT.json

`gh` reads the repository from the checkout (or `GH_REPO`); in CI it uses the job token.
"""

import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `python3 -I` drops the script folder from the path
import home  # noqa: E402
import tool_registry  # noqa: E402


def gh(*args: str) -> object:
    out = subprocess.run(["gh", *args], check=True, capture_output=True, text=True).stdout
    return json.loads(out)


def fetch() -> dict:
    repo = gh("repo", "view", "--json", "nameWithOwner")["nameWithOwner"]
    issues = gh(
        "issue", "list", "--state", "all", "--limit", "1000",
        "--json", "number,title,state,stateReason,body",
    )
    pulls = gh(
        "pr", "list", "--state", "merged", "--limit", "1000",
        "--json", "number,title,body,mergedAt",
    )
    plugins = plugin_releases(home.plugin_repos())
    return {"repo": repo, "issues": issues, "pulls": pulls,
            "releases": {r: p["tag"] for r, p in plugins.items()}, "plugins": plugins,
            "tools": tool_facts(sorted(tool_registry.taken().values()))}


def tool_facts(repos: list[str], ask=gh) -> dict[str, dict]:
    """owner/repo -> what the status page says of a tool in a repository of its own (CamCraftLabs#1615): `tag` and
    `published` of its latest release, and `merged`, the number of its merged pull requests. What cannot be read is
    left out, with a warning."""
    count = "query($o:String!,$n:String!){repository(owner:$o,name:$n){pullRequests(states:MERGED){totalCount}}}"
    out = {}
    for repo in repos:
        out[repo] = {}
        owner, name = repo.split("/")
        try:
            release = ask("release", "view", "--repo", repo, "--json", "tagName,publishedAt")
            out[repo] |= {"tag": release["tagName"], "published": release.get("publishedAt")}
            got = ask("api", "graphql", "-f", f"query={count}", "-f", f"o={owner}", "-f", f"n={name}")
            out[repo]["merged"] = got["data"]["repository"]["pullRequests"]["totalCount"]
        except (subprocess.CalledProcessError, KeyError, TypeError, ValueError) as e:
            why = (getattr(e, "stderr", None) or str(e)).strip()
            print(f"fetch_gh: warning: not all of {repo} was read: {why}", file=sys.stderr)
    return out


def plugin_releases(repos: list[str], ask=gh) -> dict[str, dict]:
    """owner/repo -> its latest release, for the home page (CamCraftLabs#997) and the page of the plugins
    (CamCraftLabs#1258): `tag`, `published`, and `listing`, the solidcraft-workshop.json at that tag. The release makes
    that file from the package's plugin.json (release/solidcraft-machinability/workshop.py), so it has the version, the
    permissions and the oldest SolidCraft version. What cannot be read is left out, with a warning."""
    out = {}
    for repo in repos:
        try:
            release = ask("release", "view", "--repo", repo, "--json", "tagName,publishedAt")
        except subprocess.CalledProcessError as e:
            print(f"fetch_gh: warning: no latest release of {repo}: {(e.stderr or '').strip()}", file=sys.stderr)
            continue
        tag = release["tagName"]
        out[repo] = {"tag": tag, "published": release.get("publishedAt")}
        if not home.TAG.fullmatch(tag):
            print(f"fetch_gh: warning: odd release tag of {repo}: {tag!r}", file=sys.stderr)
            continue
        try:
            out[repo]["listing"] = ask("api", "-H", "Accept: application/vnd.github.raw",
                                       f"repos/{repo}/contents/solidcraft-workshop.json?ref={tag}")
        except (subprocess.CalledProcessError, ValueError) as e:
            why = getattr(e, "stderr", None) or str(e)
            print(f"fetch_gh: warning: no listing of {repo} at {tag}: {why.strip()}", file=sys.stderr)
    return out


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        data = fetch()
    except (subprocess.CalledProcessError, FileNotFoundError, KeyError, ValueError, home.HomeError) as e:
        print(f"fetch_gh: cannot read issues with gh: {e}", file=sys.stderr)
        return 1
    with open(sys.argv[1], "w", encoding="utf-8") as f:
        json.dump(data, f)
    return 0


if __name__ == "__main__":
    sys.exit(main())
