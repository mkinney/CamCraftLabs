#!/usr/bin/env python3
# Provenance: model-call helpers of the 2026-12-06 model-by-role bench (CamCraftLabs#61); OpenAI-compatible chat API and the claude CLI, our own code.
"""Shared callers. Every caller returns a dict with text, token counts, cost and billing basis.

Backends:
  openrouter  OpenRouter chat completions; key from OPENROUTER_API_KEY.
  claude      `claude -p` with no tools (the Claude CLI's own login); cost = total_cost_usd (list-price equivalent).
  local       an OpenAI-compatible server at LOCAL_BASE (for example a vLLM server); cost 0.
  cmd         any vendor CLI: MODEL_CMD is a shell command that reads the prompt on stdin and prints JSON
              with the answer in "result", "response" or "text" (see method.md for the grok and agy commands).
No key is printed or written to an output file.
"""
import json, os, pathlib, subprocess, urllib.request

MAX_TOKENS = int(os.environ.get("MAX_TOKENS", "32768"))
TEMPERATURE = 0.2
NOTOOLS = "\n\nYou have no repository access and no tools: answer in this single reply, from the text above only."


def _chat(url, model, system, user, headers):
    body = {"model": model, "temperature": TEMPERATURE, "max_tokens": MAX_TOKENS,
            "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}]}
    if "openrouter.ai" in url:
        body["usage"] = {"include": True}
    # extra request fields, for example EXTRA_JSON='{"reasoning": {"effort": "low"}}' on a retry
    body.update(json.loads(os.environ.get("EXTRA_JSON", "{}")))
    req = urllib.request.Request(url, data=json.dumps(body).encode(),
                                 headers={"Content-Type": "application/json", **headers})
    with urllib.request.urlopen(req, timeout=3600) as r:
        out = json.load(r)
    if "choices" not in out:
        raise RuntimeError(json.dumps(out)[:500])
    msg = out["choices"][0]["message"]; u = out.get("usage", {}) or {}
    return {"text": msg.get("content") or "",
            "reasoning": msg.get("reasoning") or msg.get("reasoning_content") or "",
            "finish": out["choices"][0].get("finish_reason"), "provider": out.get("provider"),
            "prompt_tokens": u.get("prompt_tokens"), "completion_tokens": u.get("completion_tokens"),
            "reasoning_tokens": (u.get("completion_tokens_details") or {}).get("reasoning_tokens"),
            "cost_usd": u.get("cost")}


def call_openrouter(model, system, user):
    key = os.environ.get("OPENROUTER_API_KEY", "").strip()
    if not key:
        raise RuntimeError("OPENROUTER_API_KEY is not set")
    r = _chat("https://openrouter.ai/api/v1/chat/completions", model, system, user, {"Authorization": "Bearer " + key})
    r["billing"] = "openrouter"
    return r


def call_local(model, system, user):
    base = os.environ.get("LOCAL_BASE", "")
    if not base:
        raise RuntimeError("LOCAL_BASE is not set (the /v1 URL of the local server)")
    r = _chat(base.rstrip("/") + "/chat/completions", model, system, user, {})
    r["billing"] = "local, no API cost"
    return r


def call_claude(model, system, user):
    empty = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out")) / "empty"
    empty.mkdir(parents=True, exist_ok=True)
    cmd = ["claude", "-p", "--model", model, "--output-format", "json", "--system-prompt", system,
           "--tools", "", "--strict-mcp-config", "--no-session-persistence"]
    p = subprocess.run(cmd, input=user, capture_output=True, text=True, cwd=empty, timeout=int(os.environ.get('TIMEOUT', '3000')))
    out = json.loads(p.stdout); u = out.get("usage", {})
    return {"text": out.get("result") or "", "finish": out.get("stop_reason"), "is_error": out.get("is_error"),
            "prompt_tokens": (u.get("input_tokens") or 0) + (u.get("cache_read_input_tokens") or 0)
            + (u.get("cache_creation_input_tokens") or 0),
            "completion_tokens": u.get("output_tokens"), "cost_usd": out.get("total_cost_usd"),
            "billing": "subscription (list-price equivalent)"}


def call_cmd(model, system, user):
    cmd = os.environ.get("MODEL_CMD", "")
    if not cmd:
        raise RuntimeError("MODEL_CMD is not set")
    p = subprocess.run(["bash", "-c", cmd, "model-cmd", model], input=system + "\n\n" + user + NOTOOLS,
                       capture_output=True, text=True, timeout=3000)
    try:
        out = json.loads(p.stdout)
    except ValueError:
        return {"text": p.stdout, "stderr": p.stderr[-2000:], "billing": "subscription"}
    u = out.get("usage") or {}
    return {"text": out.get("result") or out.get("response") or out.get("text") or "", "billing": "subscription",
            "prompt_tokens": u.get("input_tokens"), "completion_tokens": u.get("output_tokens")}


BACKENDS = {"openrouter": call_openrouter, "claude": call_claude, "local": call_local, "cmd": call_cmd}


def save(outdir, name, r):
    """Write <name>.md (answer), <name>.reasoning.txt (if any) and <name>.json (metadata)."""
    outdir.mkdir(parents=True, exist_ok=True)
    (outdir / f"{name}.md").write_text(r.pop("text", "") or "")
    reasoning = r.pop("reasoning", "")
    if reasoning:
        (outdir / f"{name}.reasoning.txt").write_text(reasoning)
    (outdir / f"{name}.json").write_text(json.dumps(r, indent=1))
