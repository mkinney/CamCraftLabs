#!/usr/bin/env python3
"""Turns the raw output of the hygiene checks into the shared findings form
(CamCraftLabs#34, schema_version 1). Original work; reads only the JSON or
text that lychee, typos, cargo-deny, cargo-audit and cargo-semver-checks print.

Usage: python3 -I to_findings.py <out-dir>
Reads <out>/<check>.raw (+ .status) for the checks that ran; writes
<out>/findings.json and <out>/summary.json (counts per tool and rule).
"""
import collections
import json
import os
import re
import sys

SCHEMA_VERSION = 1


def finding(tool, rule, severity, what, location, why, source, fixes=None, none=None, measured=None, limit=None):
    f = {
        "tool": tool,
        "rule_id": rule,
        "severity": severity,
        "what": what,
        "location": {"file": None, "line": None, "block": None, "detail": None, **location},
        "why": {"text": why, "measured": measured, "limit": limit,
                "source": {"document": source, "page": None, "ncfact": None}},
        "suggestions": [{"fix": a, "trade_off": b, "confidence": c} for a, b, c in (fixes or [])],
        "no_safe_suggestion": none,
    }
    return f


def clean_path(p):
    return re.sub(r"^\./", "", p)


def read(out, name):
    path = os.path.join(out, name)
    if not os.path.exists(path):
        return None
    with open(path, encoding="utf-8", errors="replace") as fh:
        return fh.read()


# ---- typos ---------------------------------------------------------------
def from_typos(raw):
    res = []
    for line in raw.splitlines():
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("type") != "typo":
            continue
        word, fixes = d["typo"], d.get("corrections", [])
        loc = {"file": clean_path(d["path"]), "line": d.get("line_num"), "detail": f"column {d.get('byte_offset')}"}
        sug = [(f"Write `{c}`.", "The word may be a CAM term, a name or a code identifier; check before changing.", "unsure")
               for c in fixes[:3]]
        sug.append((f"If `{word}` is right, add it to the word list (typos.toml, default.extend-words).",
                    "The word is then accepted everywhere in the project.", "unsure"))
        res.append(finding("hygiene-typos", "typos/misspelling", "note",
                           f"`{word}` looks like a misspelling.", loc,
                           "Misspelt words in docs and comments make search miss and make the text harder to trust.",
                           "typos documentation", fixes=sug))
    return res


# ---- cargo-audit ---------------------------------------------------------
def from_audit(raw):
    d = json.loads(raw)
    res = []
    lock = {"file": "Cargo.lock"}
    for v in d.get("vulnerabilities", {}).get("list", []):
        a, p = v["advisory"], v["package"]
        patched = v.get("versions", {}).get("patched") or []
        sug = ([(f"Update `{p['name']}` to {' or '.join(patched)}.",
                 "A newer version can need code changes or pull other updates.", "sure")] if patched else [])
        res.append(finding("hygiene-audit", "audit/vulnerability", "unsafe",
                           f"{p['name']} {p['version']}: {a['title']} ({a['id']}).",
                           {**lock, "detail": f"{p['name']} {p['version']}"},
                           "A published security advisory affects a locked dependency.",
                           "RustSec advisory " + a["id"], fixes=sug,
                           none=None if sug else "No patched version is published; replace the crate or accept the risk in writing."))
    for kind, items in d.get("warnings", {}).items():
        for w in items:
            p, a = w["package"], w.get("advisory") or {}
            ident = a.get("id", kind)
            title = a.get("title", f"the crate is {kind}")
            sev = "costly" if kind in ("unsound", "yanked") else "note"
            res.append(finding("hygiene-audit", f"audit/{kind}", sev,
                               f"{p['name']} {p['version']} is {kind}: {title} ({ident}).",
                               {**lock, "detail": f"{p['name']} {p['version']}"},
                               "The crate is flagged by the advisory database, but no exploit is published.",
                               "RustSec advisory " + ident,
                               none="The right step depends on whether the code path is used; check the advisory text."))
    return res


# ---- cargo-deny ----------------------------------------------------------
DENY_SEV = {"error": "costly", "warning": "note"}


def from_deny(raw):
    """One finding per (code, crate): cargo-deny reports an unlicensed crate
    once as an error and once as a warning; the more severe one is kept."""
    best = {}
    for f in _deny_all(raw):
        key = (f["rule_id"], f["location"]["detail"])
        if key not in best or f["severity"] == "costly":
            best[key] = f
    return list(best.values())


def _deny_all(raw):
    res = []
    for line in raw.splitlines():
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("type") != "diagnostic":
            continue
        f = d["fields"]
        sev = f.get("severity")
        if sev not in DENY_SEV:
            continue
        code = f.get("code", "unknown")
        graphs = f.get("graphs") or []
        krate = graphs[0].get("Krate", {}) if graphs else {}
        labels = f.get("labels") or []
        span = labels[0].get("span", "") if labels else ""
        detail = (f"{krate.get('name')} {krate.get('version')}" if krate else span[:120]) or code
        loc = {"file": "Cargo.lock" if krate else "Cargo.toml", "detail": detail}
        why = {
            "source-not-allowed": "A dependency comes from a registry or git source that the policy does not list.",
            "unlicensed": "A crate has no licence that the tool can read, so we cannot say if it is allowed.",
            "no-license-field": "The manifest has no `license` field.",
            "rejected": "The licence of a dependency is not on the allow list.",
            "duplicate": "Two versions of one crate are built, which costs build time and binary size.",
            "license-not-encountered": "The allow list names a licence that no dependency uses.",
        }.get(code, "The dependency policy reports a problem.")
        res.append(finding("hygiene-deny", f"deny/{code}", DENY_SEV[sev],
                           f.get("message", code) + (f" ({span[:100]})" if span and krate == {} else ""), loc, why,
                           "cargo-deny documentation",
                           none="The fix is a policy decision (allow, replace or pin); the owner decides."))
    return res


# ---- lychee --------------------------------------------------------------
def from_lychee(raw):
    d = json.loads(raw)
    res = []
    em = d.get("error_map") or {}
    for path, items in em.items():
        for it in items:
            st = it.get("status", {})
            text = st.get("text", "error")
            code = st.get("code")
            kind = ("timeout" if "imeout" in text else
                    "not-found" if code == 404 else
                    "forbidden" if code == 403 else
                    "missing-file" if "File not found" in text else
                    "network" if "Network error" in text else "error")
            res.append(finding("hygiene-lychee", f"lychee/{kind}", "note",
                               f"Link {it['url']} did not answer as expected ({text}).",
                               {"file": clean_path(path), "detail": it["url"]},
                               "A broken link sends the reader nowhere; a moved manual page loses its source.",
                               "lychee documentation",
                               fixes=[("Update or remove the link.", "A moved page may need a new search for the right URL.", "sure"),
                                      ("If the site blocks automated requests, add the URL to the exclude list in lychee.toml.",
                                       "The link is then never checked again.", "unsure")]))
    return res


# ---- cargo-semver-checks -------------------------------------------------
SEMVER_HEAD = re.compile(r"--- (?:failure|failed|warning) (\S+): (.*) ---")
SEMVER_AT = re.compile(r"\s+(.*?),? (?:previously )?in (?:file )?(\S+):(\d+)$")


def semver_finding(pkg, lint, desc, item, path, line):
    return finding("hygiene-semver", f"semver/{lint}", "costly",
                   f"{pkg}: {item}: {desc}.",
                   {"file": path, "line": line, "detail": pkg},
                   "A public API changed in a way that breaks code that uses the crate.",
                   "cargo-semver-checks lint " + lint,
                   fixes=[("Keep the old form beside the new one (or mark the struct #[non_exhaustive] first).",
                           "Callers keep working, but the old form stays to maintain.", "sure"),
                          ("Accept the break and say so in the release notes of the next cut.",
                           "Callers must change their code.", "sure")])


def from_semver(raw):
    """One finding per (package, lint, item); cargo-semver-checks repeats an
    item once per path that reaches it."""
    res, seen = [], set()
    pkg, lint, desc, located = "unknown package", None, None, True

    def close():
        # a lint with no readable location still gives one finding
        if lint and not located:
            res.append(semver_finding(pkg, lint, desc, "(no location given)", "Cargo.toml", None))

    for line in raw.splitlines():
        m = re.match(r"\s*Checking (\S+) v\S+ ", line)
        if m:
            close()
            pkg, lint, located = m.group(1), None, True
            continue
        m = SEMVER_HEAD.match(line)
        if m:
            close()
            lint, desc, located = m.group(1), m.group(2), False
            continue
        m = SEMVER_AT.match(line) if lint else None
        if m:
            located = True
            if (pkg, lint, m.group(1)) not in seen:
                seen.add((pkg, lint, m.group(1)))
                res.append(semver_finding(pkg, lint, desc, m.group(1), clean_path(m.group(2)), int(m.group(3))))
    close()
    return res


PARSERS = {"typos": from_typos, "audit": from_audit, "deny": from_deny, "lychee": from_lychee, "semver": from_semver}


def main(out):
    findings = []
    summary = collections.OrderedDict()
    for name, fn in PARSERS.items():
        raw = read(out, name + ".raw")
        if raw is None:
            continue
        status = (read(out, name + ".status") or "?").strip()
        secs = (read(out, name + ".secs") or "?").strip()
        try:
            found = fn(raw) if raw.strip() else []
            err = None
        except (ValueError, KeyError) as e:
            found, err = [], f"could not read the raw output: {e}"
        findings += found
        rules = collections.Counter(f["rule_id"] for f in found)
        summary[name] = {"exit_status": status, "seconds": secs, "findings": len(found),
                         "rules": dict(rules.most_common()), "error": err}
    with open(os.path.join(out, "findings.json"), "w", encoding="utf-8") as fh:
        json.dump({"schema_version": SCHEMA_VERSION, "findings": findings}, fh, indent=1)
    with open(os.path.join(out, "summary.json"), "w", encoding="utf-8") as fh:
        json.dump(summary, fh, indent=1)
    for k, v in summary.items():
        print(f"{k}: {v['findings']} findings, {v['seconds']}s" + (f" ({v['error']})" if v["error"] else ""))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: to_findings.py <out-dir>")
    main(sys.argv[1])
