"""One command refreshes the support lists after a CamCraft release (CamCraftLabs#995).

Provenance: our own tool. It runs support/gen_posts.py and support/gen_machines.py on one
CamCraft commit (read with `git show` only, as those scripts do), then support/gen_form.py
for the two issue forms, and then every rule of the support data (build_page.check_data).

    python3 -I support/refresh.py <camcraft-checkout> [--ref upstream/main] [--data DIR]

A rule that fails is printed and the exit code is 1. Some of them need a person, and this
script never answers them: a report whose post file changed gets `older_post = true` only
from a person (data/support/support.toml), and a new post needs its status row
(data/support/status.toml). Fix those, then run `python3 -I support/gen_form.py --check` and
the support tests.
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `python3 -I` does not add it
import build_page  # noqa: E402
import gen_form  # noqa: E402
import gen_machines  # noqa: E402
import gen_posts  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent


def refresh(checkout, ref, data, write_forms=True):
    """Write posts.toml and machines.toml of `ref` into `data`, then the forms; return the problems."""
    posts = gen_posts.render(checkout, ref)
    machines = gen_machines.render(checkout, ref)
    (data / "posts.toml").write_text(posts, encoding="utf-8")
    (data / "machines.toml").write_text(machines, encoding="utf-8")
    if write_forms:
        for name, text in gen_form.render().items():
            (gen_form.OUT / name).write_text(text, encoding="utf-8")
    problems, _ = build_page.check_data(data)
    return problems


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("checkout")
    ap.add_argument("--ref", default="upstream/main")
    ap.add_argument("--data", default=str(ROOT / "data" / "support"),
                    help="the data directory; the issue forms are written only for the default one")
    args = ap.parse_args()
    data = Path(args.data)
    problems = refresh(args.checkout, args.ref, data, write_forms=data.resolve() == gen_form.DATA.resolve())
    print(f"wrote {data / 'posts.toml'} and {data / 'machines.toml'}", file=sys.stderr)
    if problems:
        print("needs a person before the page builds:", file=sys.stderr)
        print("\n".join(f"  {p}" for p in problems), file=sys.stderr)
        raise SystemExit(1)
    print("the lists, the forms and the data rules agree", file=sys.stderr)


if __name__ == "__main__":
    main()
