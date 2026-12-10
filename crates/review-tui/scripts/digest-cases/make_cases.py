"""Writes the digest conformance cases (CamCraftLabs#180).

Each case is one pull request as `gh pr view --json <review_card::stored::GH_FIELDS>`
prints it (`pr-<N>.json`), its `gh pr diff` (`pr-<N>.diff`, left out where the
case needs an unread diff), the collaborators as `gh api repos/<repo>/collaborators`
prints them, and the labels of the linked issues. The PRs, accounts and heads are
made up; the review texts of PRs 300+ are the real review texts of
`data/digest-review-cases.json` (a copy of NeoTech/agent-swarm
schema/digest-review-cases.json, Apache-2.0).

Run with `python3 -I make_cases.py <out-dir>`; then `record.sh` runs the real
`coor digest` over the same files and writes its output beside them.
"""

import hashlib
import json
import os
import sys

REPO = "NeoTech/Camcraft"
MAINT = "NeoTech"
HERE = os.path.dirname(os.path.abspath(__file__))
CASES = os.path.join(HERE, "..", "..", "data", "digest-review-cases.json")


def sha(tag):
    return hashlib.sha1(tag.encode()).hexdigest()


def day(n, hour=10):
    return f"2026-12-{n:02d}T{hour:02d}:00:00Z"


def review(head, agent, account, text, at, state="COMMENTED"):
    return {
        "author": {"login": account},
        "body": f"<!-- pr-reviewer: {head} -->\nAgent: {agent} · {account}\n{text}\n",
        "state": state,
        "submittedAt": at,
    }


def plain_review(account, text, at, state):
    return {"author": {"login": account}, "body": text, "state": state, "submittedAt": at}


def comment(n, account, text, at, k):
    url = f"https://github.com/{REPO}/pull/{n}#issuecomment-{n}{k:03d}"
    return {"author": {"login": account}, "body": text, "createdAt": at, "url": url}


CLEAN = "Findings: 0 BLOCKER, 0 SHOULD-FIX, 0 NIT"


def pr(n, files, *, author="dev-a", labels=(), body=None, created=None, draft=False,
       mergeable="MERGEABLE", ci=(), title=None, closing=(), reviews=(), comments=(),
       head=None):
    return {
        "number": n,
        "title": title or f"fix: case {n}",
        "author": {"login": author},
        "createdAt": created or day(1 + n % 9, n % 24),
        "labels": [{"name": label} for label in labels],
        "headRefOid": head or sha(f"head-{n}"),
        "isDraft": draft,
        "mergeable": mergeable,
        "body": body if body is not None else f"Agent: w{n} · {author}",
        "files": [{"path": f} for f in files],
        "statusCheckRollup": list(ci),
        "closingIssuesReferences": list(closing),
        "reviews": list(reviews),
        "comments": list(comments),
    }


PASS = {"status": "COMPLETED", "conclusion": "SUCCESS"}
RUNNING = {"status": "IN_PROGRESS", "conclusion": ""}
FAILED = {"status": "COMPLETED", "conclusion": "FAILURE"}


def cases():
    out = []
    diffs = {}

    def add(p, diff="+ok\n"):
        out.append(p)
        if diff is not None:
            diffs[p["number"]] = diff

    h = lambda n: sha(f"head-{n}")  # noqa: E731
    old = lambda n: sha(f"old-{n}")  # noqa: E731
    # No wait reason: leaves the queue.
    add(pr(201, ["docs/a.md"]))
    # A reviewed safety-path PR.
    add(pr(202, ["crates/post/src/a.rs"], labels=["P3"], ci=[PASS],
           reviews=[review(h(202), "h1", "rev-x", CLEAN, day(9))]))
    # The word test of the diff; CI unknown; no review.
    add(pr(203, ["crates/ui/src/a.rs"]), diff="@@ -1 +1 @@\n-x\n+// keep clear of a Gouge here\n")
    # P1 needs two reviews; one agent counts once; a maintainer path; CI running.
    add(pr(204, [".github/workflows/ci.yml"], labels=["P1"], ci=[PASS, RUNNING],
           reviews=[review(h(204), "h1", "rev-x", CLEAN, day(9)),
                    review(h(204), "h1", "rev-y", CLEAN, day(9, 11))]))
    # An outside author; a review of a non-collaborator does not count.
    add(pr(205, ["docs/b.md"], author="outsider",
           reviews=[review(h(205), "h2", "friend", CLEAN, day(9))]))
    # A process PR, a wait label and a block label.
    add(pr(206, ["docs/c.md"], labels=["needs-maintainer", "needs-rework"],
           body="Agent: w206 · dev-a\n\n- Loosened rules: the cut list",
           reviews=[review(h(206), "h1", "rev-x", CLEAN, day(9))]))
    # His merge decision for this head: leaves the queue.
    add(pr(207, ["crates/sim/a.rs"], reviews=[review(h(207), "h1", "rev-x", CLEAN, day(8))],
           comments=[comment(207, MAINT, f"Maintainer: #207 · {h(207)} · merge · \"yes\" · 2026-12-09", day(9), 1)]))
    # His line for an old head; a review of the old head; a wait label.
    add(pr(208, ["docs/d.md"], labels=["held-for-merge"],
           reviews=[review(old(208), "h1", "rev-x", CLEAN, day(7))],
           comments=[comment(208, MAINT, f"Maintainer: #208 · {old(208)} · merge · \"ok\" · 2026-12-08", day(8), 1)]))
    # His word for this head that is not a merge; conflicting; CI fail.
    add(pr(209, ["crates/gcode/a.rs"], mergeable="CONFLICTING", ci=[PASS, FAILED],
           comments=[comment(209, MAINT, f"Maintainer: #209 · {h(209)} · build and review · \"go\" · 2026-12-09", day(9), 1)]))
    # Linked issues: one with P4, one that cannot be read (counts as P1).
    add(pr(210, ["docs/e.md"], author="dev-b",
           body=f"Fixes #900\nRefs {REPO}#901\nAgent: w210 · dev-b"))
    # A closing reference of this repository with P1; one of another is ignored.
    add(pr(211, ["docs/f.md"], body="Agent: w211 · dev-a", closing=[
        {"number": 902, "repository": {"name": "Camcraft", "owner": {"login": "NeoTech"}}},
        {"number": 5, "repository": {"name": "other", "owner": {"login": "someone"}}}]))
    # A blocker finding and an open change request.
    add(pr(212, ["crates/cl/a.rs"], reviews=[
        review(h(212), "h1", "rev-x", "Findings: 1 BLOCKER, 0 SHOULD-FIX, 0 NIT", day(8)),
        plain_review("rev-y", "please change", day(8, 12), "CHANGES_REQUESTED"),
        plain_review("rev-x", "", day(9), "APPROVED")]))
    # A change request that a later approval of the same account ends.
    add(pr(213, ["assets/posts/a.post"], reviews=[
        plain_review("rev-y", "please change", day(8), "CHANGES_REQUESTED"),
        plain_review("rev-y", "", day(9), "APPROVED"),
        review(h(213), "h1", "rev-x", CLEAN, day(9, 12))]))
    # A clean review of an old head, then an unreadable verdict at this head.
    add(pr(214, ["crates/motion/a.rs"], reviews=[
        review(old(214), "h1", "rev-x", CLEAN, day(7)),
        review(h(214), "h2", "rev-y", "Verdict: clean. 0 BLOCKER, 0 SHOULD-FIX, 0 NIT.", day(9))]))
    # A draft: not listed.
    add(pr(215, ["crates/post/x.rs"], labels=["P1"], draft=True))
    # No diff: in doubt, a safety PR.
    add(pr(216, ["crates/ui/src/b.rs"]), diff=None)
    # No Agent: line: a review of the author's own account does not count.
    add(pr(217, ["crates/sim/b.rs"], body="no agent line here",
           reviews=[review(h(217), "h9", "dev-a", CLEAN, day(9))]))
    # The review's agent is the PR's own agent: it does not count.
    add(pr(218, ["crates/sim/c.rs"], body="Agent: w3 · dev-a",
           reviews=[review(h(218), "w3", "rev-x", CLEAN, day(9))]))
    # SHOULD-FIX only: counted, but it holds the mark; CI pending by state.
    add(pr(219, ["crates/pathkernel/a.rs"], ci=[{"state": "PENDING"}],
           reviews=[review(h(219), "h1", "rev-x", "Findings: 0 BLOCKER, 2 SHOULD-FIX, 1 NIT (inline)", day(9))]))
    # A blocker at an old head ends with a later clean review of this head.
    add(pr(220, ["crates/post/b.rs"], labels=["P2"], ci=[PASS], reviews=[
        review(old(220), "h2", "rev-y", "Findings: 1 BLOCKER, 0 SHOULD-FIX, 0 NIT", day(7)),
        review(h(220), "h1", "rev-x", CLEAN, day(9))]))
    # A posted digest is not his word; a quoted marker is not a review.
    posted = f"<!-- coor-digest -->\n```text\nMaintainer: #221 · {h(221)} · merge · \"x\" · 2026-12-09\n```\n"
    add(pr(221, ["crates/post/c.rs"], comments=[
        comment(221, MAINT, posted, day(9), 1),
        comment(221, "rev-x", f"see\n<!-- pr-reviewer: {h(221)} -->\nAgent: h1 · rev-x\n{CLEAN}", day(9, 11), 2)]))
    # A title with a control character, longer than the digest prints.
    add(pr(222, ["crates/sim/d.rs"], labels=["P8"],
           title="fix(sim): \u001b[2J a very long title that the digest cuts at seventy-two characters, with more"))
    # 100 files: the file names come from the diff (coor: `gh pr diff --name-only`).
    many = [f"docs/f{i}.md" for i in range(100)]
    big = "".join(f"diff --git a/{f} b/{f}\n+x\n" for f in many + ["crates/post/z.rs"])
    add(pr(223, many), diff=big)
    # 100 files and no diff: the names are unread, a safety PR in doubt.
    add(pr(224, many), diff=None)
    # Mergeable unknown.
    add(pr(225, ["crates/sim/e.rs"], mergeable="UNKNOWN",
           reviews=[review(h(225), "h1", "rev-x", CLEAN, day(9))]))
    # A collaborator without push access is outside.
    add(pr(226, ["docs/g.md"], author="reader"))
    # The P1 label in another case.
    add(pr(227, ["docs/h.md"], labels=["p1"]))
    # A template line and a line of another account are not his word.
    add(pr(228, ["crates/post/d.rs"], comments=[
        comment(228, MAINT, f"Maintainer: #228 · {h(228)} · <decision> · \"<his words>\" · 2026-12-09", day(9), 1),
        comment(228, "dev-b", f"Maintainer: #228 · {h(228)} · merge · \"me\" · 2026-12-09", day(9, 11), 2)]))
    # The newest line for the head decides.
    add(pr(229, ["crates/post/e.rs"], comments=[
        comment(229, MAINT, f"Maintainer: #229 · {h(229)} · merge · \"a\" · 2026-12-09", day(9), 1),
        comment(229, MAINT, f"Maintainer: #229 · {h(229)} · hold for the cut · \"b\" · 2026-12-09", day(9, 11), 2)]))
    # The real review texts of the upstream case file, one PR each.
    with open(CASES, encoding="utf-8") as f:
        real = json.load(f)["cases"]
    for i, case in enumerate(real):
        n = 300 + i
        add(pr(n, [".github/workflows/x.yml"],
               reviews=[review(h(n), "h1", "rev-x", case["text"], day(9))]))
    return out, diffs


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    prs, diffs = cases()
    for p in prs:
        with open(os.path.join(out, f"pr-{p['number']}.json"), "w", encoding="utf-8") as f:
            json.dump(p, f, indent=1, ensure_ascii=False)
            f.write("\n")
    for n, d in diffs.items():
        with open(os.path.join(out, f"pr-{n}.diff"), "w", encoding="utf-8") as f:
            f.write(d)
    collaborators = [
        {"login": login, "permissions": {"push": push}}
        for login, push in [("dev-a", True), ("dev-b", True), ("rev-x", True),
                            ("rev-y", True), (MAINT, True), ("reader", False)]
    ]
    with open(os.path.join(out, "collaborators.json"), "w", encoding="utf-8") as f:
        json.dump(collaborators, f, indent=1)
        f.write("\n")
    issues = [
        {"number": 900, "labels": [{"name": "P4"}]},
        {"number": 902, "labels": [{"name": "P1"}, {"name": "bug"}]},
    ]
    with open(os.path.join(out, "issues.json"), "w", encoding="utf-8") as f:
        json.dump(issues, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
