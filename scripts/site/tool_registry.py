"""Site tool registry and external addresses; our design for CamCraftLabs#994."""

import json
import re
import tomllib
from pathlib import Path
from urllib.parse import urlsplit

HERE = Path(__file__).resolve().parent
LABS_REPO = "mkinney/CamCraftLabs"
SOURCE = "labs-source.json"  # in the folder of a taken page: where it is from (tool_pages.py)
REPO = re.compile(r"mkinney/[A-Za-z0-9._-]+")
STATES = ("prototype", "alpha", "pilot")  # the words that a person may set (tools.toml, `state`)


def external_url(value: str) -> str:
    """Accept an absolute HTTPS address without credentials, whitespace or an invalid port."""
    try:
        u = urlsplit(value)
        _ = u.port  # urlsplit validates ports lazily
        if (u.scheme != "https" or not u.hostname or u.username is not None
                or u.password is not None or re.search(r"[\s\x00-\x20\x7f]", value)
                or not re.fullmatch(r"[A-Za-z0-9.-]+", u.hostname)
                or any(not label or label.startswith("-") or label.endswith("-")
                       for label in u.hostname.split("."))):
            raise ValueError("expected an absolute HTTPS tool address")
    except (ValueError, TypeError) as e:
        raise ValueError(f"invalid external tool address: {value!r}") from e
    return value


def load() -> dict:
    """Legacy tools plus independent fragments, inserted before support."""
    registry = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
    extra = []
    for path in sorted((HERE / "tools.d").glob("*.toml")):
        extra.extend(tomllib.loads(path.read_text(encoding="utf-8")).get("tool", []))
    tools = registry["tool"]
    at = next((i for i, t in enumerate(tools) if t["id"] == "support"), len(tools))
    tools[at:at] = extra
    for tool in tools:
        if "url" in tool:
            external_url(tool["url"])
        if tool.get("state", STATES[0]) not in STATES or ("repo" in tool and "state" not in tool):
            raise ValueError(f"{tool['id']}: state must be one of {', '.join(STATES)}")
    taken(registry)
    return registry


def taken(registry: dict | None = None) -> dict[str, str]:
    """id -> repository, for each web tool whose page is taken from a repository of its own (tool_pages.py)."""
    registry = load() if registry is None else registry
    out = {}
    for t in registry.get("tool", []):
        if "repo" not in t:
            continue
        if not t.get("web") or "url" in t or not REPO.fullmatch(t["repo"]) or not re.fullmatch(r"[a-z0-9][a-z0-9-]*", t["id"]):
            raise ValueError(f"{t['id']}: repo needs web = true, a repository of the project, a plain id and no url")
        out[t["id"]] = t["repo"]
    return out


def source(out: Path, tool: str) -> dict | None:
    """Where the taken page of a built site is from, or None when it is not there."""
    file = out / tool / SOURCE
    return json.loads(file.read_text(encoding="utf-8")) if file.is_file() else None
