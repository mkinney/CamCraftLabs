"""Status of each Labs tool, computed from issue and pull-request data (CamCraftLabs#88).

Provenance: our own design; rules in docs/decisions/88-evaluation-site.md.

Input is the JSON that `fetch_gh.py` writes (issues, merged pull requests, repository name).
Rules, for the issues that track one tool:
  works    every tracked issue is closed as completed (no merged PR needed), or is open with a
           "Done means" list where every item is checked and at least one pull request is merged for it
  partial  at least one pull request is merged for a tracked issue, but not "works"
  planned  no pull request is merged for any tracked issue
  unknown  the tool has no tracked issue, or the issue data is missing
"""

import re

import check_site as cs

CHECK = re.compile(r"^\s*[-*]\s+\[( |x|X)\]\s+(.*\S)\s*$")
DONE_HEAD = re.compile(r"^#{1,6}\s*done means\b", re.I)
ANY_HEAD = re.compile(r"^#{1,6}\s")


def scrub(text: str) -> str:
    """Replace host names, e-mail addresses, `user@host:` targets and home paths in quoted issue text.

    The page quotes live issue text, so an edit of an issue must not turn the strict output check
    (check_site.py, the last gate) red. The patterns are the ones of that check.
    """
    text = cs.EMAIL.sub("[email]", text)
    text = cs.SSH_TARGET.sub("[host]:", text)
    text = cs.URL.sub(lambda m: m.group(0) if m.group(1).lower() in cs.ALLOWED_HOSTS else "[host]", text)
    text = cs.DOTTED.sub(
        lambda m: m.group(1)
        if m.group(1).lower() in cs.ALLOWED_HOSTS or m.group(1).rsplit(".", 1)[1].lower() in cs.FILE_EXT
        else "[host]",
        text,
    )
    return cs.HOME_PATH.sub("[path]", text)


def done_items(body: str) -> list[tuple[bool, str]]:
    """The checklist under a "Done means" heading; empty when there is none."""
    items: list[tuple[bool, str]] = []
    inside = False
    for line in (body or "").splitlines():
        if DONE_HEAD.match(line):
            inside = True
        elif inside and ANY_HEAD.match(line):
            break
        elif inside:
            m = CHECK.match(line)
            if m:
                items.append((m.group(1) != " ", m.group(2)))
    return items


def done_prose(body: str, limit: int = 240) -> str:
    """The text of the "Done means" section, on one line and shortened; empty when there is no section."""
    lines, inside = [], False
    for line in (body or "").splitlines():
        if DONE_HEAD.match(line):
            inside = True
        elif inside and ANY_HEAD.match(line):
            break
        elif inside:
            lines.append(line.strip())
    text = scrub(" ".join(" ".join(lines).split()))
    return text if len(text) <= limit else text[: limit - 3].rstrip() + "..."


def merged_for(issue: int, prs: list[dict]) -> list[int]:
    """Merged pull requests whose title or body names the issue (Fixes, Refs, CamCraftLabs#N)."""
    # A bare #N or <owner>/CamCraftLabs#N. A reference to another repository (NeoTech/Camcraft#N) is not ours.
    pat = re.compile(
        rf"(?:\b(?:fixes|closes|resolves|refs?)\s+(?:[\w.-]+/CamCraftLabs)?|\bCamCraftLabs)#{issue}\b", re.I
    )
    return sorted(p["number"] for p in prs if pat.search(f"{p.get('title', '')}\n{p.get('body') or ''}"))


def tool_status(issue_numbers: list[int], data: dict) -> dict:
    """Status, issue rows, merged PRs and remaining items of one tool."""
    by_num = {i["number"]: i for i in data.get("issues", [])}
    prs = data.get("pulls", [])
    rows, remaining, all_prs = [], [], []
    all_done = bool(issue_numbers)
    for n in issue_numbers:
        issue = by_num.get(n)
        if issue is None:
            all_done = False
            remaining.append(f"CamCraftLabs#{n}: no issue data")
            continue
        merged = merged_for(n, prs)
        all_prs += merged
        items = done_items(issue.get("body", ""))
        closed = issue.get("state", "").upper() == "CLOSED"
        completed = closed and issue.get("stateReason", "COMPLETED") in ("COMPLETED", "", None)
        open_items = [t for ok, t in items if not ok]
        rows.append({"number": n, "title": scrub(issue.get("title", "")), "state": "closed" if closed else "open"})
        if completed:
            continue
        if closed:  # closed as not planned or a duplicate
            all_done = False
            remaining.append(f"CamCraftLabs#{n}: closed as not planned")
        elif items and not open_items and merged:
            continue
        else:
            all_done = False
            prose = "" if items else done_prose(issue.get("body", ""))
            if open_items:
                remaining += [f"CamCraftLabs#{n}: {scrub(t)}" for t in open_items]
            elif prose:  # a "Done means" section with no checklist: show its text, keep the status
                remaining.append(f"CamCraftLabs#{n}: Done means: {prose}")
            else:
                remaining.append(f"CamCraftLabs#{n}: still open; the issue has no Done-means section, read it")
    all_prs = sorted(set(all_prs))
    if not issue_numbers or not rows:
        status = "unknown"
    elif all_done:
        status = "works"
    elif all_prs:
        status = "partial"
    else:
        status = "planned"
    return {"status": status, "issues": rows, "prs": all_prs, "remaining": remaining}
