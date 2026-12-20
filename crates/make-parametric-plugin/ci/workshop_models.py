"""Lists the designs that people share in the SolidCraft Workshop (CamCraftLabs#742).

    python3 -I workshop_models.py --index index.json --out workshop.json

Reads the Workshop's public index (https://workshop.solidcraft.io/api/index.json, no login) and
writes each shared design's id, its licence and `open`. It downloads no design and names no
publisher. A design of the list may be run through corpus_check.py only
when its licence allows it: `open` says whether the licence is one that SolidCraft's Workshop rules
(docs/rfcs/0017-workshop.md, section 12) call open. Original code.
"""
import json
import os
import sys

OPEN = {"MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unlicense", "CC0-1.0",
        "CC-BY-4.0"}


def items(index):
    """The index's items: every object with a `kind` and an `id`, wherever the index keeps them."""
    if isinstance(index, dict):
        if isinstance(index.get("kind"), str) and isinstance(index.get("id"), str):
            return [index]
        index = list(index.values())
    if isinstance(index, list):
        return [x for v in index for x in items(v)]
    return []


def licence(item):
    return str(item.get("licence") or item.get("license") or "not stated")


def models(index):
    found = [i for i in items(index) if i["kind"] == "model"]
    return sorted(({"id": i["id"], "licence": licence(i), "open": licence(i) in OPEN}
                   for i in found), key=lambda m: m["id"])


def count(values):
    return {v: values.count(v) for v in sorted(set(values))}


def main(argv):
    args = dict(zip(argv[1::2], argv[2::2]))
    with open(args["--index"], encoding="utf-8") as f:
        index = json.load(f)
    listed = models(index)
    report = {"kinds": count([i["kind"] for i in items(index)]),
              "licences": count([m["licence"] for m in listed]), "models": listed}
    with open(args["--out"], "w", encoding="utf-8") as f:
        json.dump(report, f, indent=1)
        f.write("\n")
    print(f"{os.path.basename(args['--out'])}: {json.dumps(report['kinds'])}, licences {json.dumps(report['licences'])}")
    for m in listed:
        # As JSON: an id of the index cannot start a line of its own in the job's log.
        print(f"  {json.dumps([m['id'], m['licence']])}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
