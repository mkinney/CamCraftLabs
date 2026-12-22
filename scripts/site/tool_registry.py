"""Site tool registry and external addresses; our design for CamCraftLabs#994."""

import re
import tomllib
from pathlib import Path
from urllib.parse import urlsplit

HERE = Path(__file__).resolve().parent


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
    return registry
