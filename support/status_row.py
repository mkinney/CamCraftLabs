"""Bring a post's row of data/support/status.toml in line with its accepted reports.

Provenance: our own tool for CamCraftLabs#98; the rules are those of support/statuslib.py
(CamCraftLabs#40). Python 3.11+, standard library only.

A report row can move the stage of its post (statuslib.computed_stage) and ends the item "no accepted
report from a real control". check_status refuses a status row that does not follow, so the row of a
first report must come with this change or its pull request is red. Only the block of that post is
edited, as text: the comments, the order and every other row stay as they are.
"""

import datetime
import json
import re
import tomllib

import statuslib as st
from formlib import IntakeError


def _set(block, key, value):
    """The block with the one line `key = ...` replaced."""
    line = f"{key} = {json.dumps(value, ensure_ascii=False)}"
    new, n = re.subn(rf"^{key} = .*$", lambda _m: line, block, flags=re.M)
    if n != 1:
        raise IntakeError(f"status.toml: expected one `{key}` line in the status row, found {n}")
    return new


def refresh(text, post, rows, checks, today=None):
    """Return the new status.toml text for the report rows `rows`, or None when the row already agrees.

    Only the stage, the "no accepted report" item and the date change. `release` and the items that a
    person wrote stay: a report says nothing about them.
    """
    status = [s for s in tomllib.loads(text).get("status", []) if s.get("post") == post]
    if len(status) != 1:
        raise IntakeError(f"status.toml: expected one status row for {post}, found {len(status)}")
    old = status[0]
    stage = st.computed_stage(post, rows, checks)
    reported = any(r["post"] == post and not r.get("older_post", False) for r in rows)
    missing = [m for m in old["missing"] if not (reported and m == st.M_NO_REPORT)]
    if (stage, missing) == (old["stage"], old["missing"]):
        return None
    head = f"[[status]]\npost = {json.dumps(post, ensure_ascii=False)}\n"
    start = text.find(head)
    if start < 0:
        raise IntakeError(f"status.toml: the status row of {post} does not start with its post")
    end = text.find("\n[[", start)
    end = len(text) if end < 0 else end
    block = _set(text[start:end], "stage", stage)
    block = _set(block, "missing", missing)
    block = _set(block, "last_update", today or datetime.datetime.now(datetime.UTC).date().isoformat())
    return text[:start] + block + text[end:]
