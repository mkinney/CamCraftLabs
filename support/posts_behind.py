"""Does the newest CamCraft release have posts that our list lacks? (CamCraftLabs#1615)

Provenance: our own tool. It reads BUILTINS at one ref of a CamCraft checkout with support/gen_posts.py (`git show`
only) and compares the names with data/support/posts.toml. The support page and the report form showed 32 posts for
some days when CamCraft had 34. The nightly lint job runs it.

    python3 -I support/posts_behind.py <camcraft-checkout> --ref <release tag> [--data DIR]

Exit 1 when a post was added or taken away; then run support/refresh.py on that ref (docs/support-tiers.md).
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `python3 -I` does not add it
import gen_posts  # noqa: E402
import supportlib as sl  # noqa: E402

DATA = Path(__file__).resolve().parent.parent / "data" / "support"


def behind(checkout, ref, data=DATA):
    """(posts that only CamCraft has, posts that only our list has), each in its order."""
    theirs = [name for name, _cps in gen_posts.parse_builtins(checkout, ref)]
    ours = [p["name"] for p in sl.load_posts(data / "posts.toml")[1]]
    return [n for n in theirs if n not in ours], [n for n in ours if n not in theirs]


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("checkout")
    ap.add_argument("--ref", required=True)
    ap.add_argument("--data", type=Path, default=DATA)
    args = ap.parse_args()
    new, gone = behind(args.checkout, args.ref, args.data)
    for what, names in (("not on our list", new), ("no longer in CamCraft", gone)):
        if names:
            print(f"posts_behind: {what}: {', '.join(names)}")
    if new or gone:
        print(f"posts_behind: run support/refresh.py on {args.ref} (docs/support-tiers.md)")
        raise SystemExit(1)
    print(f"posts_behind: the list has every post of {args.ref}")


if __name__ == "__main__":
    main()
