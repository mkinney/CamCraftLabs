"""A stand-in for the GitHub CLI that serves the digest cases to the real
`coor digest` (CamCraftLabs#180), through coor's own `COOR_GH` setting.

It answers only the calls that `coor digest` makes (NeoTech/agent-swarm
cli/src/digest.rs and digest_github.rs, commit 3081f9d0), from the files that
make_cases.py wrote into the directory of `FAKE_GH_DIR`. Each other call fails,
so a new call of coor shows up as an error, not as a silent empty answer.
Run as `COOR_GH=<this file> FAKE_GH_DIR=<cases> coor digest`; read-only.
"""

import glob
import json
import os
import sys

DIR = os.environ["FAKE_GH_DIR"]


def fail(text):
    sys.stderr.write(text + "\n")
    sys.exit(1)


def load(n):
    with open(os.path.join(DIR, f"pr-{n}.json"), encoding="utf-8") as f:
        return json.load(f)


def diff_of(n):
    path = os.path.join(DIR, f"pr-{n}.diff")
    if not os.path.exists(path):
        fail(f"could not find the diff of pull request {n}")
    with open(path, encoding="utf-8") as f:
        return f.read()


def notes(n, kind):
    p = load(n)
    items = p["comments"] if kind == "comments" else p["reviews"]
    for item in items:
        line = {
            "a": item.get("author", {}).get("login", ""),
            "b": item.get("body", ""),
            "u": item.get("url", ""),
            "s": item.get("state", "") if kind == "reviews" else "",
            "t": item.get("submittedAt" if kind == "reviews" else "createdAt", ""),
        }
        print(json.dumps(line, ensure_ascii=False))


def main(args):
    joined = " ".join(args)
    if "contents/.coor/digest.toml" in joined:
        fail("gh: Not Found (HTTP 404)")
    if args[:2] == ["pr", "list"]:
        prs = [json.load(open(p, encoding="utf-8")) for p in glob.glob(os.path.join(DIR, "pr-*.json"))]
        prs.sort(key=lambda p: p["number"])
        print(json.dumps(prs, ensure_ascii=False))
        return
    if args[:2] == ["pr", "diff"]:
        text = diff_of(int(args[2]))
        if "--name-only" in args:
            for line in text.splitlines():
                if line.startswith("diff --git a/") and " b/" in line:
                    print(line.rsplit(" b/", 1)[1])
            return
        sys.stdout.write(text)
        return
    if args[:2] == ["api", "--paginate"] and args[2].endswith("/collaborators"):
        with open(os.path.join(DIR, "collaborators.json"), encoding="utf-8") as f:
            for c in json.load(f):
                if c.get("permissions", {}).get("push"):
                    print(c["login"])
        return
    if args[:2] == ["api", "--paginate"]:
        parts = args[2].split("/")
        # repos/<owner>/<repo>/(issues|pulls)/<n>/(comments|reviews)
        if len(parts) == 6 and parts[3] in ("issues", "pulls"):
            notes(int(parts[4]), parts[5])
            return
    if args[:2] == ["issue", "list"]:
        print("[]")
        return
    if args[:2] == ["issue", "view"]:
        with open(os.path.join(DIR, "issues.json"), encoding="utf-8") as f:
            for issue in json.load(f):
                if str(issue["number"]) == args[2]:
                    print(json.dumps({"labels": issue["labels"]}))
                    return
        fail(f"GraphQL: Could not resolve to an issue ({args[2]})")
    fail(f"fake gh: unexpected call: {joined}")


main(sys.argv[1:])
