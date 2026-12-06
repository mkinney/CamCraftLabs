"""Read an "I can help" issue form and say which open asks fit it.

Provenance: our own tool for CamCraftLabs#40. The form is made by support/gen_form.py.

    gh issue view <N> --json body -q .body | python3 -I support/help_intake.py --issue <N> [--write]

The offer stays in its issue. This script prints the open asks (data/support/status.toml) that match
the machine, control, ask types and material of the offer, for a person to answer by hand. It sends
nothing and stores no handle. With --write and --issue, a machine or control that is not on the lists
is recorded as a candidate in data/support/candidates.toml (vendor, model, control and the issue
number only), so that the page shows which machines users have that we do not support yet.
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import formlib as fl
import intake
import statuslib as st
import supportlib as sl
from formlib import IntakeError

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
ORDER = [*fl.MACHINE_LABELS, "What I can help with", "Material I can cut (optional)", "How to reach me", "Handle",
         "Before you send"]
CONTACTS = ["Reply on this issue", "Through the Discord server"]


def read_offer(body, lists):
    s = fl.parse_form(body, ORDER)
    fl.need(s, ORDER[:-1])
    machine = fl.resolve_machine(s, lists.machines, lists.types, lists.cap_names)
    control, control_unknown, control_sugg = fl.resolve_control(s, lists.controls)
    asks = [a for a in fl.checked(s["What I can help with"]) if a in st.ASK_TYPES]
    if not asks:
        raise IntakeError("tick at least one thing that you can help with")
    material = fl.one(s, "Material I can cut (optional)") or "Any material"
    if material != "Any material" and material not in lists.materials and material != st.OTHER:
        raise IntakeError(f"the material {material!r} is not on the list")
    if fl.one(s, "How to reach me") not in CONTACTS:
        raise IntakeError("say how to reach you: on this issue, or through the Discord server")
    if sl.EMAIL_RE.search(s["Handle"]):
        raise IntakeError("a handle is not an e-mail address; the offer is not stored")
    return dict(machine=machine, control=control, control_unknown=control_unknown, control_sugg=control_sugg,
                asks=asks, material=material)


def matching(offer, asks, status_asks):
    """The open asks that fit the offer: its ask types, its control or machine post, capability and material."""
    posts = {offer["control"]}
    if offer["machine"]["known"] and offer["machine"]["known"].get("post"):
        posts.add(offer["machine"]["known"]["post"])
    have = set(offer["machine"]["capabilities"])
    out = []
    for a in status_asks:
        if a.get("status", "open") != "open" or a["type"] not in offer["asks"] or a["post"] not in posts:
            continue
        if "capability" in a and a["capability"] not in have:
            continue
        if "material" in a and offer["material"] not in ("Any material", a["material"]):
            continue
        out.append(a)
    return out


def run(body, issue, d=DATA):
    """Return (offer, matching asks, candidates text or None)."""
    lists = intake.Lists(d)
    offer = read_offer(body, lists)
    _status, status_asks = st.load_status(Path(d) / "status.toml")
    cands = None
    m = offer["machine"]
    if (m["unknown"] or offer["control_unknown"]) and issue is not None:
        entry = dict(vendor=m["vendor"], model=m["model"], control=offer["control"], type=m["type"],
                     capabilities=m["capabilities"])
        cands = st.candidate_toml(st.register_candidate(lists.candidates, entry, f"CamCraftLabs#{issue}"))
    return offer, matching(offer, offer["asks"], status_asks), cands


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--issue", type=int)
    ap.add_argument("--write", action="store_true", help="record an unknown machine in candidates.toml")
    ap.add_argument("--data", default=str(DATA))
    ap.add_argument("--body")
    args = ap.parse_args()
    body = Path(args.body).read_text(encoding="utf-8") if args.body else sys.stdin.read()
    d = Path(args.data)
    try:
        offer, asks, cands = run(body, args.issue, d)
    except IntakeError as e:
        print(f"not accepted:\n{e}", file=sys.stderr)
        raise SystemExit(1)
    m = offer["machine"]
    if m["suggestions"]:
        print(f"note: machine typed by hand; nearest known names: {m['suggestions']}", file=sys.stderr)
    print(f"{len(asks)} open ask(s) fit this offer:")
    for a in asks:
        print(f"  {a['id']} ({a['type']}): {a['who']}")
    print("Send one by hand: python3 -I support/ask_message.py <ask id>. Nothing is sent by this script.")
    if args.write and cands is not None:
        (d / "candidates.toml").write_text(cands, encoding="utf-8")
        print(f"recorded the machine as a candidate in {d / 'candidates.toml'}", file=sys.stderr)


if __name__ == "__main__":
    main()
