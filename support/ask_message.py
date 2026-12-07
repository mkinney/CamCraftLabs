"""Print a ready-to-send message for one help ask. It never sends anything.

Provenance: our own tool for CamCraftLabs#40. The text is made from the ask in data/support/status.toml.

    python3 -I support/ask_message.py <ask id>      # the message, on standard output
    python3 -I support/ask_message.py --list        # the open asks

The owner copies the message and sends it by hand (for example on Discord). The script opens no
connection and holds no address: the owner adds who it goes to.
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import statuslib as st

DATA = Path(__file__).resolve().parent.parent / "data" / "support"


def message(ask):
    """The message for one ask, in plain words. The same ask always gives the same text."""
    lines = [
        "Hello,",
        "",
        f"{ask['who']}",
        "",
        f"What we send you: {ask['we_send']}.",
        f"What we need back: {ask['we_need']}.",
        f"How long it takes: {ask['time']}.",
        f"Safety: {ask['safety']}",
        "",
        "You can say no, and you can stop at any point. We use only the CamCraft post and program that we send; "
        "please do not send us the output or posts of any other CAM product, because we cannot use them.",
        "Reply with the results here, or tell us if you would rather do a different ask.",
        "",
        "Thank you!",
    ]
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("ask_id", nargs="?")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--data", default=str(DATA))
    args = ap.parse_args()
    _status, asks = st.load_status(Path(args.data) / "status.toml")
    open_asks = [a for a in asks if a.get("status", "open") == "open"]
    if args.list or not args.ask_id:
        for a in open_asks:
            print(f"{a['id']}\t{a['type']}\t{a['post']}")
        return
    found = next((a for a in open_asks if a["id"] == args.ask_id), None)
    if found is None:
        print(f"no open ask with the id {args.ask_id!r}", file=sys.stderr)
        raise SystemExit(1)
    print(message(found))


if __name__ == "__main__":
    main()
