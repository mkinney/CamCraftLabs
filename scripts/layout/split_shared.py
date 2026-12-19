#!/usr/bin/env python3
"""Moves the entries of the shared files into one file each (CamCraftLabs#695).

    python3 scripts/layout/split_shared.py [ROOT]

Run it on a branch that still has the old layout, before merging a main that has the new one
(docs/layout.md). It can run again: a file that is already split is left as it is.

- data/mold/rules.json and data/machinability/rules.json: one file per rule, source and open question
- data/mold/processes.json: the `rules` lists go away (each rule names its processes)
- docs/decisions/README.md: each index row becomes the front matter of its decision file
- crates/*-plugin/CHANGELOG.md: each entry under [Unreleased] becomes a file in changelog.d/
- docs/mold.md, docs/machinability.md: each row of the rule table becomes a file

Provenance: our own code.
"""

import json
import re
import sys
from pathlib import Path

PLUGINS = ("machinability-plugin", "moldability-plugin")
# The rules that the part check of the mold tool runs, as hit::PART_RULES had them.
PART_CHECK = re.compile(r'pub const PART_RULES: \[&str; \d+\] = \[(.*?)\];', re.S)
# The rules that a test seeds with a setting, as tests/parts.rs of machinability had them.
SEEDED = {
    "MACH-HOLD": "hold.rs",
    "MACH-FINISH": "finish.rs",
    "MACH-SMALL-RADIUS": "settings.rs",
    "MACH-STOCK": "settings.rs",
    "MACH-TRAVEL": "settings.rs",
    "MACH-NEAR-TRAVEL": "near_travel.rs",
    "MACH-MATERIAL": "material_threads.rs",
    "MACH-THREAD": "material_threads.rs",
    "MACH-COOLANT": "coolant.rs",
    "MACH-SPINDLE-SPEED": "machine_specs.rs",
}
# The bar before the link is optional: the row of #645 went to main without it.
ROW = re.compile(r"^\| CamCraftLabs#(\d+) \| (.*?)(?: \|)? \[[^\]]*\]\(([^)]+)\)[^|]*\|$")
DOC_TABLES = (
    ("docs/mold.md", "docs/mold-rules", "| Rule | Fires when | Limit (rules.json) |", ("Fires when", "Limit")),
    ("docs/machinability.md", "docs/machinability-rules", "| Rule id | Check | Severity |", ("Check", "Severity")),
)


def write_json(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def split_rules(root: Path, tool: str) -> int:
    head = root / "data" / tool / "rules.json"
    table = json.loads(head.read_text(encoding="utf-8"))
    if "rules" not in table:
        return 0
    listed = set()
    hit = root / "crates/mold/src/hit.rs"
    if tool == "mold" and (m := PART_CHECK.search(hit.read_text(encoding="utf-8"))):
        listed = set(re.findall(r'"([^"]+)"', m.group(1)))
    count = 0
    for key in ("rules", "sources", "open_questions"):
        for name, value in table.pop(key, {}).items():
            if key == "rules" and name in listed:
                value["part_check"] = True
            if key == "rules" and tool == "machinability" and name in SEEDED:
                value["seeded_by"] = SEEDED[name]
            write_json(head.parent / key / f"{name}.json", value)
            count += 1
    write_json(head, table)
    return count


def drop_process_rules(root: Path) -> int:
    path = root / "data/mold/processes.json"
    text = path.read_text(encoding="utf-8")
    text, n = re.subn(r'^ *"rules": \[[^\]]*\],\n', "", text, flags=re.M)
    path.write_text(text, encoding="utf-8")
    return n


def split_index(root: Path) -> int:
    folder = root / "docs/decisions"
    readme = folder / "README.md"
    keep, rows = [], {}
    for line in readme.read_text(encoding="utf-8").splitlines(keepends=True):
        m = ROW.match(line.rstrip("\n"))
        if m:
            rows.setdefault(m.group(3), []).append((int(m.group(1)), m.group(2)))
        elif line.startswith("| CamCraftLabs#"):
            sys.exit(f"index row not understood: {line[:120]}")
        else:
            keep.append(line)
    for name, entries in rows.items():
        path = folder / name
        body = path.read_text(encoding="utf-8")
        if body.startswith("---\n"):
            continue
        own = int(name.split("-")[0]) if name.split("-")[0].isdigit() else entries[0][0]
        entries.sort(key=lambda e: e[0] != own)
        lines = ["---"]
        for i, (issue, summary) in enumerate(entries):
            # A row escapes a pipe of the text; the front matter does not.
            text = json.dumps(summary.replace("\\|", "|"), ensure_ascii=False)
            lines += [f"issue: {issue}", f"summary: {text}"] if i == 0 else [f"also_issue: {issue}", f"also_summary: {text}"]
        path.write_text("\n".join(lines + ["---", ""]) + "\n" + body, encoding="utf-8")
    if rows:
        # The head of the empty table goes too: a merge with the new README would keep it.
        text = re.sub(r"^\| Issue \| Decision \| File \|\n\|[-|]+\|\n", "", "".join(keep), flags=re.M)
        readme.write_text(text, encoding="utf-8")
    return sum(map(len, rows.values()))


def slug(text: str) -> str:
    words = re.findall(r"[a-z0-9]+", text.lower())
    return "-".join(words[:6])


def split_changelog(root: Path, plugin: str) -> int:
    path = root / "crates" / plugin / "CHANGELOG.md"
    text = path.read_text(encoding="utf-8")
    start = text.index("## [Unreleased]\n") + len("## [Unreleased]\n")
    end = text.find("\n## ", start)
    end = len(text) if end < 0 else end
    entries = re.split(r"^(?=- )", text[start:end].strip("\n"), flags=re.M)
    entries = [e.strip() for e in entries if e.strip()]
    for e in entries:
        if not e.startswith("- "):
            sys.exit(f"{path}: not a list entry: {e[:80]}")
        issues = re.findall(r"CamCraftLabs#(\d+)", e)
        name = f"{issues[-1] if issues else 0}-{slug(e)}.md"
        out = path.parent / "changelog.d" / name
        out.parent.mkdir(exist_ok=True)
        out.write_text(e + "\n", encoding="utf-8")
    if entries:
        path.write_text(text[:start] + text[end:], encoding="utf-8")
    return len(entries)


def one_folder_down(text: str, doc: str) -> str:
    """The relative links of a table cell, seen from a file one folder below the document."""
    text = text.replace("](#", f"](../{doc}#")
    return re.sub(r"\]\((?!https?:|\.\./)", "](../", text)


def split_doc_table(root: Path, doc: str, folder: str, header: str, names: tuple[str, str]) -> int:
    path = root / doc
    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    at = next((i for i, l in enumerate(lines) if l.rstrip("\n") == header), None)
    if at is None:
        return 0
    end = at + 2
    while end < len(lines) and lines[end].startswith("|"):
        cells = re.split(r"(?<!\\)\|", lines[end].strip().strip("|"))
        cells = [c.strip().replace("\\|", "|") for c in cells]
        if len(cells) != 3:
            sys.exit(f"{doc}: row with {len(cells)} cells: {lines[end][:80]}")
        rule = cells[0].strip("`")
        first, second = (one_folder_down(c, path.name) for c in cells[1:])
        out = root / folder / f"{rule}.md"
        out.parent.mkdir(exist_ok=True)
        out.write_text(f"# {rule}\n\n**{names[0]}.** {first}\n\n**{names[1]}.** {second}\n", encoding="utf-8")
        end += 1
    note = f"One file per rule, in [{Path(folder).name}/]({Path(folder).name}/) (CamCraftLabs#695).\n"
    path.write_text("".join(lines[:at] + [note] + lines[end:]), encoding="utf-8")
    return end - at - 2


def main(root: Path) -> None:
    for tool in ("mold", "machinability"):
        print(f"data/{tool}: {split_rules(root, tool)} entries")
    print(f"data/mold/processes.json: {drop_process_rules(root)} rule lists")
    print(f"docs/decisions: {split_index(root)} index rows")
    for plugin in PLUGINS:
        print(f"crates/{plugin}: {split_changelog(root, plugin)} changelog entries")
    for table in DOC_TABLES:
        print(f"{table[0]}: {split_doc_table(root, *table)} rule rows")


if __name__ == "__main__":
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2])
