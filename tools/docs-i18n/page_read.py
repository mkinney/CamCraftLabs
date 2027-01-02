#!/usr/bin/env python3
# Provenance: marks the segments of a page that a native speaker has read as reviewed (CamCraftLabs#1718); our own code, git only.
"""One command for an issue with the text `page reviewed` (docs/docs-previews.md, "A page that a native speaker has read").

    python3 -I tools/docs-i18n/page_read.py docs/guide/fi/site/guide/ --version SHA --issue 1745 --date 2027-01-02 \\
        --repo ../Camcraft [--dry-run]

The address and the version (the Labs commit that the page was built from) are those in the issue; the date is the day of
the issue. `--repo` is a checkout of CamCraft, or of SolidCraft for its book, read with git only.

Each segment of the page whose English text and translation are still those of that version gets `reviewed: yes` and the
date. It is one record for all the pages that have the segment. No text changes. Printed, and not marked:

  changed    the translation has changed since: the reader has not seen it
  English    the English text has changed since, or the segment is new on the page
  not shown  a description in the front matter, which the Labs page does not show: the reader cannot have seen it

Build the pages again after that. Exit 0 when it is done, 2 when the address, the version or the page is not there.
"""

from __future__ import annotations

import argparse
import io
import os
import re
import subprocess
import sys
import tarfile
import tempfile
from dataclasses import dataclass, field

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # python3 -I leaves the script's folder off the path
import docs_i18n  # noqa: E402
import report  # noqa: E402
import segment  # noqa: E402
from glossary import REPO  # noqa: E402
from memory import Memory, key  # noqa: E402
from pages import Source  # noqa: E402
from projects import PROJECTS  # noqa: E402
from protect import has_words, hide  # noqa: E402

ADDRESS = re.compile(r'docs/(?:guide/([A-Za-z-]+)/(site|user-guide)|(camcraft|solidcraft)/([A-Za-z-]+))(?:/([\w./-]*))?')
COMMIT = re.compile(r'[?&]commit=([0-9a-f]{40})\b')


@dataclass(frozen=True)
class Place:
    """Where the pages of an address are. `pages`: the folder of the translated pages; `root`: that of the English ones."""
    project: str
    lang: str
    pages: str
    memory: str
    root: str
    below: str  # the address below the folder of the language, `guide/set-up`


def place(address: str) -> Place:
    m = ADDRESS.fullmatch(address.strip('/'))
    if not m or '..' in address:
        raise ValueError('%s: not the address of a translated page (docs/guide/fi/site/guide/)' % address)
    lang, below = m.group(1) or m.group(4), (m.group(5) or '').strip('/')
    if m.group(1):
        pages = 'pilot/docs-full/%s/%s/%s' % (lang, m.group(2), report.TAGS.get(lang, lang))
        return Place('camcraft', lang, pages, 'pilot/docs-full/memory',
                     {'site': 'site/content', 'user-guide': 'docs/user-guide'}[m.group(2)], below)
    if m.group(3) == 'camcraft':
        return Place('camcraft', lang, 'pilot/docs-i18n/pages/' + lang, 'pilot/docs-i18n/memory', 'docs/user-guide', below)
    return Place('solidcraft', lang, 'pilot/scbook/' + lang, 'pilot/scbook/memory', 'docs/book/src', below)


def git(repo: str, *args: str) -> bytes:
    done = subprocess.run(['git', '-C', repo, *args], capture_output=True)
    if done.returncode:
        raise ValueError('git %s: %s' % (' '.join(args[:2]), done.stderr.decode('utf-8', 'replace').strip()))
    return done.stdout


def page_name(labs: str, version: str, where: Place) -> str:
    """The file of the page below the folder of the language, at the version: `guide/_index.md` for `guide`."""
    names = [where.below + '.md'] if where.below else []
    names += [(where.below + '/' if where.below else '') + '_index.md']
    for name in names:
        if git(labs, 'ls-tree', '--name-only', version, '%s/%s' % (where.pages, name)).strip():
            return name
    raise ValueError('no page %s (%s) at version %s' % (where.below or '(start page)', where.lang, version[:10]))


def source_commit(text: str, name: str) -> str:
    """The commit of the English pages that a translated page names in its footer."""
    found = set(COMMIT.findall(text.rstrip('\n').rpartition('\n')[2]))
    if len(found) != 1:
        raise ValueError('%s: its footer does not name one commit of the English pages' % name)
    return found.pop()


def memory_at(labs: str, version: str, where: Place) -> dict[str, dict]:
    """The records of the language at the version."""
    with tempfile.TemporaryDirectory() as tmp:
        with tarfile.open(fileobj=io.BytesIO(git(labs, 'archive', version, '%s/%s' % (where.memory, where.lang)))) as tar:
            tar.extractall(tmp, filter='data')
        return Memory(os.path.join(tmp, where.memory), where.lang).records


def shown(text: str, ui: dict[str, str]) -> dict[str, str]:
    """id -> English text of each segment of a page that has words and that the Labs page shows."""
    hidden = segment.not_shown(text)
    return {key(s.text): s.text for s in segment.segments(text) if s.text not in hidden and has_words(hide(s.text, ui)[0])}


@dataclass
class Result:
    marked: list[str] = field(default_factory=list)   # ids
    before: list[str] = field(default_factory=list)   # reviewed already
    changed: list[str] = field(default_factory=list)
    english: list[str] = field(default_factory=list)  # English texts: a new one may have no record yet
    hidden: list[str] = field(default_factory=list)


def mark(old_page: dict[str, str], old: dict[str, dict], now_page: dict[str, str], hidden: list[str], memory: Memory,
         who: str, date: str) -> Result:
    """Marks in `memory`, which is not saved here, what the reader saw and what is still the same."""
    out = Result()
    for h, source in now_page.items():
        r = memory.records.get(h)
        if r and r['reviewed'] == 'yes':
            out.before.append(h)
        elif not r or h not in old_page or h not in old:
            out.english.append(source)
        elif r['text'] != old[h]['text']:
            out.changed.append(h)
        else:
            memory.review(h, r['text'], who, date, r['other_sense'])
            out.marked.append(h)
    out.hidden = [h for h in map(key, hidden) if h in memory.records and memory.records[h]['reviewed'] != 'yes']
    return out


def run(a: argparse.Namespace) -> int:
    where = place(a.address)
    version = git(a.labs, 'rev-parse', '--verify', a.version + '^{commit}').decode().strip()
    name = page_name(a.labs, version, where)
    path = '%s/%s' % (where.pages, name)
    before = git(a.labs, 'show', '%s:%s' % (version, path)).decode('utf-8')
    with open(os.path.join(a.labs, path), encoding='utf-8') as fh:
        now = fh.read()

    def english(text: str) -> tuple[str, dict[str, str]]:
        src = Source(a.repo, source_commit(text, path), where.root, PROJECTS[where.project], [name])
        page = src.pages()[name]
        return page, shown(page, src.ui(report.TAGS.get(where.lang, where.lang)))

    memory = Memory(os.path.join(a.labs, where.memory), where.lang)
    page, segments = english(now)
    r = mark(english(before)[1], memory_at(a.labs, version, where), segments, sorted(segment.not_shown(page)), memory,
             'page read CamCraftLabs#%d' % a.issue, a.date)
    if not a.dry_run:
        memory.save([])  # no order: the records stay where they are in the files
    print('%s (%s): %d segments; %d marked as reviewed%s, %d reviewed before, %d changed since, %d with a new English text' % (
        name, where.lang, len(segments), len(r.marked), ' (dry run, nothing stored)' if a.dry_run else '', len(r.before),
        len(r.changed), len(r.english)))
    for h in r.changed:
        print('changed    %s  %s' % (h, memory.records[h]['text']))
    for text in r.english:
        print('English    %s  %s' % (key(text), text))
    for h in r.hidden:
        print('not shown  %s  %s' % (h, memory.records[h]['text']))
    return 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description='Mark a translated page that a native speaker has read.')
    ap.add_argument('address', help='the page in the issue: docs/guide/fi/site/guide/')
    ap.add_argument('--version', required=True, help='the Labs commit in the issue')
    ap.add_argument('--issue', required=True, type=int, help='the number of the issue, written into each record')
    ap.add_argument('--date', required=True, type=docs_i18n.calendar_date, help='the day of the issue, YYYY-MM-DD')
    ap.add_argument('--repo', required=True, help='a CamCraft or SolidCraft checkout (read with git only)')
    ap.add_argument('--labs', default=REPO, help='the Labs checkout whose memory is changed (default: this one)')
    ap.add_argument('--dry-run', action='store_true', help='print only')
    a = ap.parse_args(argv)
    try:
        if not re.fullmatch(r'[0-9a-f]{7,40}', a.version):
            raise ValueError('--version must be the commit in the issue, 7 to 40 hex digits')
        return run(a)
    except (ValueError, OSError) as e:
        print('error: %s' % e, file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
