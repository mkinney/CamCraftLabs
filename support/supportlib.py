"""Support tiers: the row rules of NeoTech/Camcraft#5162, as code.

Provenance: the field list, the tier order and the rules come from the text of
NeoTech/Camcraft#5162 and the design in #5157 (our own project issues). Nothing
else is read. Python 3.11+, standard library only.

The tier is computed from report rows alone. Software checks (nc-lint, read-back,
golden coverage) are loaded by a separate function and never reach `tier_for`.
"""

import hashlib
import re
import tomllib
from pathlib import Path
from typing import NamedTuple

FEATURES = ["3-axis-contour", "3d", "drill", "tap", "probe", "4-axis", "5-axis",
            "turning", "wire-2-axis", "wire-taper", "plasma", "other"]
# From worse to better (#5157, section 4). Pending is "no tier yet", outside the order.
TIER_ORDER = ["Borked", "Bronze", "Silver", "Gold", "Platinum", "Native"]
TIERS = ["Pending"] + TIER_ORDER
EVIDENCE = ["simulator", "air-cut", "measured-part"]
NEEDS_MEASURED = ["Platinum", "Gold", "Native"]
# The fields of #5162, in its order (its "control and NC software" is two keys here: eleven). `older_post` is the person's mark (see check_rows).
FIELDS = ["post", "machine", "control", "nc_software", "feature", "tier", "evidence",
          "release", "post_hash", "tester", "notes"]
# Added by CamCraftLabs#40: the machine type, its capabilities and the materials of the report.
OPTIONAL = {"older_post", "machine_type", "capabilities", "materials"}
CHECK_STATES = ["pass", "findings"]  # anything not listed in the checks file is "not checked"
NATIVE_NOTE = "maintainers cut a measured part"
HASH_RE = re.compile(r"[0-9a-f]{64}")
EMAIL_RE = re.compile(r"[^\s@]+@[^\s@]+\.[^\s@]+")
# CamCraftLabs#98: `tester` is a handle only: one word of letters, digits, '.', '_' or '-'
# (a GitHub or Discord handle fits). No space, so no full name and no street address.
HANDLE_RE = re.compile(r"[A-Za-z0-9._-]{1,39}")


class Problem(NamedTuple):
    rule: str
    where: str
    message: str

    def __str__(self):
        return f"[{self.rule}] {self.where}: {self.message}"


def sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _load(path):
    with open(path, "rb") as f:
        return tomllib.load(f)


def load_rows(path):
    return list(_load(path).get("report", []))


def load_posts(path):
    """Return (camcraft_commit, posts) from the generated list."""
    data = _load(path)
    return data["camcraft_commit"], list(data["post"])


def camcraft_date(path):
    """The date of the CamCraft commit a generated list names (`camcraft_date`), or "" (CamCraftLabs#995)."""
    return _load(path).get("camcraft_date", "")


def post_choices(machines, post_names, type_=""):
    """The posts a machine of machine type `type_` may pick when its own post is not enough.

    A post is offered when its kind is not known (no machine file names it) or when some machine
    file of this type names it: a mill is not offered a wire EDM post (CamCraftLabs#995). An empty
    `type_` - the kind is not known, as for a machine that is not on the list - offers every post.
    The filter needs no new data: the machine files carry the posts.
    """
    kinds = {}
    for m in machines:
        if m.get("post"):
            kinds.setdefault(m["post"], set()).add(m["type"])
    return sorted((n for n in post_names
                  if not type_ or not kinds.get(n) or type_ in kinds[n]), key=str.lower)


def load_checks(path):
    """Software checks by post name. A post that is not listed is "not checked"."""
    return {p["name"]: p for p in _load(path).get("post", [])}


def _where(i, row):
    return f"report #{i + 1} ({row.get('post', '?')} / {row.get('feature', '?')})"


def check_rows(rows, posts):
    """Apply the #5162 rules. Return a list of Problem; empty means every rule holds."""
    hashes = {p["name"]: p["sha256"] for p in posts}
    out = []
    for i, row in enumerate(rows):
        w = _where(i, row)
        missing = [f for f in FIELDS if f not in row]
        extra = [k for k in row if k not in FIELDS and k not in OPTIONAL]
        if missing or extra:
            out.append(Problem("fields", w, f"missing {missing}, unknown {extra}"))
            continue
        for k in FIELDS:
            if not isinstance(row[k], str):
                out.append(Problem("fields", w, f"{k} must be a string"))
        for k in ("capabilities", "materials"):
            if k in row and not (isinstance(row[k], list) and all(isinstance(x, str) and x.strip() for x in row[k])):
                out.append(Problem("fields", w, f"{k} must be a list of non-empty strings"))
        if "machine_type" in row and not (isinstance(row["machine_type"], str) and row["machine_type"].strip()):
            out.append(Problem("fields", w, "machine_type must be a non-empty string"))
        # CamCraftLabs#40: a tier row names the material it was done in (a tier on one material proves no other).
        if row["tier"] != "Pending" and not row.get("materials"):
            out.append(Problem("material-needed", w, "a tier row needs at least one material"))
        if not isinstance(row.get("older_post", False), bool):
            out.append(Problem("fields", w, "older_post must be true or false"))
        if row["post"] not in hashes:
            out.append(Problem("unknown-post", w, "the post is not in the list of shipped posts"))
        for key, allowed in (("feature", FEATURES), ("tier", TIERS), ("evidence", EVIDENCE)):
            if row[key] not in allowed:
                out.append(Problem("bad-value", w, f"{key} {row[key]!r} is not one of {allowed}"))
        if not row["control"].strip() or not row["nc_software"].strip():
            out.append(Problem("fields", w, "control and nc_software must not be empty"))
        for k in ("release", "tester"):
            if not row[k].strip():
                out.append(Problem("fields", w, f"{k} must not be empty"))
        if not HASH_RE.fullmatch(row["post_hash"]):
            out.append(Problem("hash-format", w, "post_hash must be 64 lower-case hex digits (SHA-256)"))
        # Two rules of #5162 with one test: "Platinum, Gold and Native need measured-part" and
        # "an air cut or a simulator supports Silver at most" name the same set of rows.
        if row["tier"] in NEEDS_MEASURED and row["evidence"] != "measured-part":
            out.append(Problem("measured-part-needed", w,
                               f"{row['tier']} needs evidence measured-part; {row['evidence']} supports Silver at most"))
        if row["tier"] == "Native" and NATIVE_NOTE not in row["notes"].lower():
            out.append(Problem("native-note", w, f"Native needs a note that the {NATIVE_NOTE}"))
        if EMAIL_RE.search(row["tester"]) or EMAIL_RE.search(row["notes"]):
            out.append(Problem("private-data", w, "tester and notes must not hold an e-mail address"))
        tester = row["tester"]
        if tester.strip() and not EMAIL_RE.search(tester) and not HANDLE_RE.fullmatch(tester):
            out.append(Problem("handle", w, "tester must be a handle only: one word of letters, digits, '.', '_' "
                                            "or '-', at most 39 characters (no name, no address)"))
        # The staleness rule: a current row must match the post file as it is now.
        # The test never writes the new hash; a person sets older_post = true.
        now = hashes.get(row["post"])
        if now is not None and HASH_RE.fullmatch(row["post_hash"]):
            older = row.get("older_post", False)
            if not older and row["post_hash"] != now:
                out.append(Problem("post-changed", w,
                                   "the post file changed since this report; a person must mark it older_post = true"))
            if older is True and row["post_hash"] == now:
                out.append(Problem("older-mismatch", w, "marked older_post, but the hash is the current post file"))
    return out


def tier_for(rows, post, feature):
    """The current tier of one feature of one post, from report rows alone.

    Current rows set the tier; older-post rows are returned for display only.
    Pending rows set nothing. Two current rows that disagree give the worse tier.
    Returns (tier, current_rows, older_rows, disagree).
    """
    mine = [r for r in rows if r["post"] == post and r["feature"] == feature]
    current = [r for r in mine if not r.get("older_post", False)]
    older = [r for r in mine if r.get("older_post", False)]
    setting = [r["tier"] for r in current if r["tier"] in TIER_ORDER]
    if not setting:
        return "Pending", current, older, False
    worst = min(setting, key=TIER_ORDER.index)
    return worst, current, older, len(set(setting)) > 1


def tiers_by_material(rows, post, feature):
    """The current tier of one feature of one post for each material: {material: tier}.

    The worse-tier rule of #5162 applies within one material. A row with several
    materials counts for each of them. Pending rows and older-post rows set nothing.
    """
    out = {}
    for r in rows:
        if r["post"] != post or r["feature"] != feature or r.get("older_post", False) or r["tier"] not in TIER_ORDER:
            continue
        for m in r.get("materials", []):
            if m not in out or TIER_ORDER.index(r["tier"]) < TIER_ORDER.index(out[m]):
                out[m] = r["tier"]
    return out


def posts_above_pending(rows):
    """CamCraftLabs#98 item 2: the posts with a tier above Pending, sorted by name.

    A post is above Pending when one of its features has a current tier (see
    `tier_for`): Pending rows and older-post rows do not count.
    """
    return sorted({r["post"] for r in rows if tier_for(rows, r["post"], r["feature"])[0] != "Pending"},
                  key=str.lower)


# intake.py ends the notes of each row it writes with this line (the accepted report form).
REPORT_LINE_RE = re.compile(r"^report: CamCraftLabs#(\d+)$", re.M)


def report_issue(row):
    """The issue number in a row's `report: CamCraftLabs#N` line, or None when the row has no such line."""
    m = REPORT_LINE_RE.search(row.get("notes", ""))
    return int(m.group(1)) if m else None


def posts_above_pending_without_a_report(rows):
    """CamCraftLabs#98 item 2 is "a second report": the posts above Pending with no report line of their own.

    A post counts as reported when one of its current rows with a tier (not Pending,
    not older_post) has a `report_issue` that no row of another post also has: one
    report form names one post, and `intake.py` refuses a report number it has seen.
    This checks the intake convention; it cannot prove that a row was not typed by hand.
    """
    posts_of = {}
    for r in rows:
        n = report_issue(r)
        if n is not None:
            posts_of.setdefault(n, set()).add(r["post"])
    return [post for post in posts_above_pending(rows)
            if not any(r["post"] == post and not r.get("older_post", False) and r["tier"] in TIER_ORDER
                       and posts_of.get(report_issue(r)) == {post} for r in rows)]


def check_checks(checks, posts):
    """The software-check file may name only shipped posts, only known states, and no tier."""
    names = {p["name"] for p in posts}
    out = []
    for name, entry in checks.items():
        if name not in names:
            out.append(Problem("checks", name, "not a shipped post"))
        if "tier" in entry:
            out.append(Problem("checks-tier", name, "software checks never carry a tier"))
        for col in ("nc_lint", "readback"):
            c = entry.get(col)
            if c is not None and c.get("state") not in CHECK_STATES:
                out.append(Problem("checks", name, f"{col}.state must be one of {CHECK_STATES}"))
            if c is not None and not c.get("detail", "").strip():
                out.append(Problem("checks", name, f"{col} needs a detail with its source"))
    return out


def read_text(path):
    return Path(path).read_text(encoding="utf-8")
