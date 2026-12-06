"""Model backends: any server that speaks the OpenAI-compatible `POST /chat/completions` API.

Provenance: our own client (stdlib urllib) for the publicly documented chat-completions request shape.
Works for hosted APIs and for a local server. No vendor SDK. Settings come from environment variables only:
  NCFACTS_EXTRACT_<NAME>_BASE_URL   e.g. a hosted API's /v1 URL, or a local server's /v1 URL
  NCFACTS_EXTRACT_<NAME>_MODEL      model name the server knows
  NCFACTS_EXTRACT_<NAME>_API_KEY    optional (a local server usually needs none); never logged or written anywhere
The key is sent only to the configured host: redirects are refused, and a key over plain http only to loopback.
"""

from __future__ import annotations

import http.client
import ipaddress
import json
import os
import re
import time
import urllib.error
import urllib.parse
import urllib.request
from typing import Protocol


class BackendError(RuntimeError):
    pass


class Backend(Protocol):
    ident: str

    def complete(self, system: str, user: str) -> str: ...


def _env_name(name: str) -> str:
    if not re.fullmatch(r"[A-Za-z][A-Za-z0-9_]*", name):
        raise BackendError(f"backend name {name!r}: use letters, digits and _ only")
    return name.upper()


class _NoRedirect(urllib.request.HTTPRedirectHandler):
    """Turn every 3xx into an HTTPError: a redirect must never carry the Authorization header to another host."""

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


_OPENER = urllib.request.build_opener(_NoRedirect)


def _loopback(host: str) -> bool:
    if host == "localhost":
        return True
    try:
        return ipaddress.ip_address(host).is_loopback
    except ValueError:
        return False


class OpenAICompatible:
    def __init__(self, name: str, base_url: str, model: str, api_key: str = "", timeout: float = 600,
                 retries: int = 3, json_mode: bool = False):
        self.name, self.model = name, model
        self.base_url = base_url.rstrip("/")
        u = urllib.parse.urlsplit(self.base_url)
        if u.scheme not in ("http", "https") or not u.hostname:
            raise BackendError(f"backend {name}: base URL must be an http:// or https:// URL")
        if api_key and u.scheme == "http" and not _loopback(u.hostname):
            raise BackendError(f"backend {name}: refusing to send an API key over plain http to a non-loopback "
                               "host; use https")
        self._key = api_key
        self.timeout, self.retries, self.json_mode = timeout, retries, json_mode
        # The ident goes into provenance: model and backend name only, never the URL (it can name a private host).
        self.ident = f"{model}@{name}"

    def __repr__(self) -> str:  # never show the key
        return f"OpenAICompatible(name={self.name!r}, model={self.model!r})"

    def complete(self, system: str, user: str) -> str:
        body = {"model": self.model, "temperature": 0,
                "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}]}
        if self.json_mode:
            body["response_format"] = {"type": "json_object"}
        headers = {"Content-Type": "application/json"}
        if self._key:
            headers["Authorization"] = f"Bearer {self._key}"
        req = urllib.request.Request(self.base_url + "/chat/completions", data=json.dumps(body).encode(),
                                     headers=headers, method="POST")
        last = ""
        for attempt in range(self.retries):
            try:
                with _OPENER.open(req, timeout=self.timeout) as r:
                    data = json.load(r)
                return str(data["choices"][0]["message"]["content"] or "")
            except urllib.error.HTTPError as e:
                last = f"HTTP {e.code}"
                e.close()
                if 300 <= e.code < 400:
                    last += ", redirect refused (set the final URL as the base URL)"
                    break
                if e.code in (400, 401, 403, 404):
                    break  # will not get better by retrying
            except (urllib.error.URLError, http.client.HTTPException, TimeoutError, OSError) as e:
                last = type(e).__name__
            except (ValueError, KeyError, IndexError, TypeError):
                last = "response is not a chat-completions answer"
            if attempt + 1 < self.retries:
                time.sleep(2 * (attempt + 1))
        raise BackendError(f"backend {self.name}: request failed ({last})")


def from_env(name: str, env: dict | None = None) -> OpenAICompatible:
    env = os.environ if env is None else env
    n = _env_name(name)
    base, model = env.get(f"NCFACTS_EXTRACT_{n}_BASE_URL", ""), env.get(f"NCFACTS_EXTRACT_{n}_MODEL", "")
    if not base or not model:
        raise BackendError(f"backend {name!r}: set NCFACTS_EXTRACT_{n}_BASE_URL and NCFACTS_EXTRACT_{n}_MODEL (and NCFACTS_EXTRACT_{n}_API_KEY if the "
                           "server needs a key)")
    try:
        timeout = float(env.get("NCFACTS_EXTRACT_TIMEOUT", "600"))
    except ValueError as e:
        raise BackendError("NCFACTS_EXTRACT_TIMEOUT must be a number of seconds") from e
    return OpenAICompatible(name, base, model, env.get(f"NCFACTS_EXTRACT_{n}_API_KEY", ""), timeout=timeout,
                            json_mode=env.get(f"NCFACTS_EXTRACT_{n}_JSON_MODE", "") == "1")


def parse_json(text: str) -> object:
    """The first JSON object or array in a model answer (code fences and chatter around it are ignored)."""
    t = re.sub(r"^\s*```(?:json)?\s*|\s*```\s*$", "", text.strip())
    try:
        return json.loads(t)
    except ValueError:
        pass
    dec = json.JSONDecoder()
    for i, ch in enumerate(t):
        if ch in "{[":
            try:
                return dec.raw_decode(t, i)[0]
            except ValueError:
                continue
    raise BackendError("model answer holds no JSON")
