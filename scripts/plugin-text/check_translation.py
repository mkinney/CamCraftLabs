#!/usr/bin/env python3
"""Check translation worksheets; provenance: our CamCraftLabs#711 TSV contract."""

import argparse
from collections import Counter
import csv
from pathlib import Path
import re
import sys

COLUMNS = ["id", "english", "placeholders", "translation"]
TOKEN = re.compile(r"\{([^{}]*)\}")


def placeholders(text):
    """Count named substitutions, refusing incomplete or nested braces."""
    tokens = TOKEN.findall(text)
    remainder = TOKEN.sub("", text)
    if "{" in remainder or "}" in remainder or any(not t for t in tokens):
        raise ValueError("malformed placeholder braces")
    return Counter(tokens)


def read_sheet(path):
    with path.open(encoding="utf-8-sig", newline="") as stream:
        reader = csv.reader(stream, delimiter="\t", strict=True)
        if next(reader, None) != COLUMNS:
            raise ValueError("worksheet header must be id, english, placeholders, translation")
        rows = {}
        for row in reader:
            if len(row) != len(COLUMNS):
                raise ValueError(f"worksheet record {reader.line_num}: expected four cells")
            key, english, names, translation = row
            if not key.strip() or not english.strip() or key in rows:
                raise ValueError("empty or duplicate id, or empty English text")
            expected = " ".join("{" + p + "}" for p in sorted(placeholders(english)))
            if names != expected:
                raise ValueError(f"{key}: placeholder inventory differs from English")
            rows[key] = (english, names, translation)
        if not rows:
            raise ValueError("worksheet contains no entries")
        return rows


def check(original, returned, allow_partial=False):
    baseline, translated = read_sheet(original), read_sheet(returned)
    if any(row[2] for row in baseline.values()):
        raise ValueError("original must be a blank exported worksheet")
    if baseline.keys() != translated.keys():
        raise ValueError("returned worksheet IDs differ from the original")
    complete = 0
    for key, (english, names, text) in translated.items():
        if (english, names) != baseline[key][:2]:
            raise ValueError(f"{key}: English or placeholder inventory changed")
        if not text.strip():
            if allow_partial:
                continue
            raise ValueError(f"{key}: translation is blank")
        if placeholders(text) != placeholders(english):
            raise ValueError(f"{key}: translation placeholder names or counts differ")
        complete += 1
    if not complete:
        raise ValueError("worksheet has no completed translations")
    return complete, len(baseline)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, required=True)
    parser.add_argument("--returned", type=Path, required=True)
    parser.add_argument("--allow-partial", action="store_true")
    args = parser.parse_args(argv)
    try:
        complete, total = check(args.original, args.returned, args.allow_partial)
    except (OSError, ValueError, csv.Error) as error:
        parser.exit(1, f"translation worksheet: {error}\n")
    print(f"Structure valid: {complete}/{total} translations. Terminology and meaning need review.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
