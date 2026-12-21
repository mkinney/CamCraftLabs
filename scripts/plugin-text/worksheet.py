#!/usr/bin/env python3
"""Export plugin English catalogs for translation; provenance: our #711 catalogs."""

import argparse
import csv
import io
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
PLUGINS = ("machinability", "moldability")
COLUMNS = ("id", "english", "placeholders", "translation")
STRING = r'"(?:[^"\\]|\\.)*"'
ENTRY = re.compile(rf'^\s*\(({STRING}),\s*({STRING})\),\s*$')


def catalog(plugin, root=ROOT):
    """Read the one-line catalog entries, refusing unfamiliar Rust syntax."""
    folder = root / "crates" / f"{plugin}-plugin" / "src" / "text"
    files = [folder / "en.rs", *sorted((folder / "en").glob("*.rs"))]
    entries = {}
    for path in files:
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if not line.lstrip().startswith("("):
                continue
            match = ENTRY.fullmatch(line)
            if match is None:
                raise ValueError(f"{path.name}:{number}: unsupported catalog entry")
            try:
                key, value = (json.loads(s) for s in match.groups())
            except ValueError as error:
                raise ValueError(f"{path.name}:{number}: unsupported string escape") from error
            if key in entries:
                raise ValueError(f"duplicate catalog id: {key}")
            if not key or not value.strip():
                raise ValueError("empty catalog id or English text")
            entries[key] = value
    if not entries:
        raise ValueError("no English catalog entries found")
    return entries


def worksheet(entries):
    """TSV quoting preserves tabs, newlines and quotes in catalog strings."""
    out = io.StringIO(newline="")
    writer = csv.writer(out, delimiter="\t", lineterminator="\n")
    writer.writerow(COLUMNS)
    for key, value in sorted(entries.items()):
        placeholders = sorted(set(re.findall(r"\{([^{}]*)\}", value)))
        writer.writerow((key, value, " ".join("{" + p + "}" for p in placeholders), ""))
    return out.getvalue()


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plugin", choices=PLUGINS, required=True)
    parser.add_argument("--out", type=Path, help="new TSV file; otherwise print to stdout")
    args = parser.parse_args(argv)
    try:
        text = worksheet(catalog(args.plugin))
        if args.out is None:
            sys.stdout.write(text)
        else:
            # Exclusive creation also refuses dangling symlinks and existing review files.
            with args.out.open("x", encoding="utf-8", newline="") as stream:
                stream.write(text)
    except (OSError, ValueError) as error:
        parser.exit(1, f"worksheet: {error}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
