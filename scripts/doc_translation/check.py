#!/usr/bin/env python3
# Provenance: translation invariants from CamCraftLabs#768; Markdown fence syntax from CommonMark.
"""Compare protected Markdown literals without contacting a translation service."""

import argparse
from collections import Counter
import re
from pathlib import Path
import sys


FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
INLINE = re.compile(r"(`+)(.+?)\1(?!`)", re.DOTALL)
NUMBER = re.compile(r"[+-]?(?:\d+(?:[.,]\d+)*)(?:%|°)?")
LINK = re.compile(r"!?\[[^\]\n]*\]\(([^\s()]*(?:\([^()]*\)[^\s()]*)*)(?:\s+[^\n]*)?\)")
REFERENCE = re.compile(r"^ {0,3}\[([^\]]+)\]:\s*(\S+)(.*)$", re.MULTILINE)
AUTOLINK = re.compile(r"<((?:https?://|mailto:)[^>\s]+)>")


def literals(markdown):
    """Return counters; unsupported constructs fail closed rather than look checked."""
    # HTML, indented code, escapes and templating need a real dialect parser.
    if re.search(r"^ {4}\S|^\t|<(?!!--)(?!https?://|mailto:)[A-Za-z/]|\{\{|\{%|\\", markdown, re.MULTILINE):
        raise ValueError("unsupported Markdown: indented code, HTML, template or escape")
    result = {name: Counter() for name in ("code blocks", "inline code", "links", "numbers")}
    prose = []
    block = []
    marker = None
    for line in markdown.splitlines(keepends=True):
        match = FENCE.match(line)
        if marker is None:
            if match:
                marker = match.group(1)
                block = [line]
            else:
                prose.append(line)
        else:
            block.append(line)
            if re.fullmatch(r" {0,3}" + re.escape(marker[0]) + "{" + str(len(marker)) + r",}[ \t]*(?:\r?\n)?", line):
                result["code blocks"]["".join(block)] += 1
                marker = None
    if marker is not None:
        raise ValueError("unclosed fenced code block")
    prose = "".join(prose)

    def inline(match):
        result["inline code"][match.group(0)] += 1
        return " "

    prose = INLINE.sub(inline, prose)
    if "`" in prose:
        raise ValueError("unsupported or unclosed inline code")

    def link(match):
        result["links"][match.group(1)] += 1
        return " "

    # Keep labels in prose: numbers in a translated label must still match.
    for match in LINK.finditer(prose):
        result["links"][match.group(1)] += 1
    prose = LINK.sub(lambda m: m.group(0).split("](", 1)[0].removeprefix("!")[1:], prose)
    prose = AUTOLINK.sub(link, prose)

    def reference(match):
        result["links"][(match.group(1), match.group(2), match.group(3))] += 1
        return " "

    prose = REFERENCE.sub(reference, prose)
    if re.search(r"\]\(|\]\[|!\[|^ {0,3}\[[^\]]+\]:", prose, re.MULTILINE):
        raise ValueError("unsupported link syntax")
    if "[" in prose or "]" in prose:
        raise ValueError("unsupported bracket or reference-link syntax")
    result["numbers"].update(NUMBER.findall(prose))
    return result


def check(source, translated):
    original = literals(source)
    candidate = literals(translated)
    return [name for name in original if original[name] != candidate[name]]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("translation", type=Path)
    args = parser.parse_args()
    try:
        # Preserve newline bytes inside protected blocks.
        source = args.source.read_bytes().decode("utf-8")
        translation = args.translation.read_bytes().decode("utf-8")
        changed = check(source, translation)
    except (OSError, UnicodeError, ValueError) as error:
        print(f"Not checked: {error}", file=sys.stderr)
        return 2
    if changed:
        print("Changed protected literals: " + ", ".join(changed), file=sys.stderr)
        return 1
    print("Protected literals match (translation quality is not checked).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
