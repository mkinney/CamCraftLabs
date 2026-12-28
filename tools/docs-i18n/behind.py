# Provenance: counts the translated pages whose English page has changed since; our own code over git's public commands (CamCraftLabs#1491).
"""Which translated pages are behind their English page: by text, against what the project shows its readers.

    python3 -I tools/docs-i18n/behind.py count --out FILE [--last FILE] [--limit SECONDS]
    python3 -I tools/docs-i18n/behind.py report FILE

`count` reads the English pages of both projects from GitHub with git (commits first, then only the pages it compares)
and writes FILE, each source commit with the pages it was compared for. When GitHub cannot be read within the limit, or
a page cannot be parsed, it ends with 1; with `--last` it writes that file, the last known count with its date, and
ends with 0. `report` prints the numbers of each language as Markdown.

What readers see (PARTS): CamCraft's website is built from a release tag (its release.yml), so its pages are compared
with the newest vN.N.0. The website and the README link the user guide on `main`, and SolidCraft's pages.yml publishes
the book from each push to `main`. A translation made from a commit that has the shown commit in it is newer than what
readers see, so it is never behind.
"""

from __future__ import annotations

import argparse
import datetime
import json
import os
import posixpath
import re
import signal
import subprocess
import sys
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)  # python3 -I leaves the script's folder off the path
import mdbook  # noqa: E402
import segment  # noqa: E402

ROOT = Path(HERE).parent.parent
FORMAT = 2
RELEASE = re.compile(r'v(\d+)\.(\d+)\.0')  # the tags that CamCraft's release.yml publishes the website from


@dataclass(frozen=True)
class Part:
    repo: str      # on GitHub
    root: str      # the folder of the English pages
    release: bool  # readers see the last release, else `main`
    pages: str     # the translated pages: a glob below the repository, its {lang} folder first
    title: str
    book: bool = False


PARTS = {
    'site': Part('NeoTech/Camcraft', 'site/content', True, 'pilot/docs-full/*/site/*', 'CamCraft website'),
    'user-guide': Part('NeoTech/Camcraft', 'docs/user-guide', False, 'pilot/docs-full/*/user-guide/*',
                       'CamCraft user guide'),
    'book': Part('tangency-labs/solidcraft', 'docs/book/src', False, 'pilot/scbook/*', 'SolidCraft book', True),
}
SOURCE = re.compile(r'[?&]commit=([0-9a-f]{40})\b')  # in the "Suggest a change" footer (additions.py)

# The two projects have no mark for a safety warning, so the words decide, sentence by sentence and without inline code:
# DANGER is a warning by itself; HARM is one when the sentence also tells the reader what to do or what is not checked.
# "Warning" alone is none: on these pages it is a message of the program. A page that this misses still says that its
# English page has changed.
DANGER = re.compile(
    r'\b(?:air[- ]cut\w*|dry[- ]run\w*|single[- ]block|feed hold|first cut|spindle off|emergency|e-stop|hazard\w*|injur\w*|'
    r'danger\w*|unsafe|at your own risk|(?:warning|caution|danger):|'
    r'(?:not|never) (?:yet )?(?:been )?(?:verified|proven|tested|run) on (?:an?|any|the|real)\b)', re.IGNORECASE)
HARM = re.compile(r'\b(?:goug\w*|crash\w*|collisions?|collid\w*|(?:hits?|strikes?|breaks?) (?:the|an?) (?:\w+ )?(?:tool|'
                  r'cutter|fixture|part|stock|table|vise|jaws?|clamps?|holder|spindle|machine|wire))\b', re.IGNORECASE)
TOLD = re.compile(r"\b(?:must|never|do not|don't|make sure|be careful|yourself|before (?:you|cutting|running|the)|"
                  r'(?:not|no) (?:\w+ )?check\w*|does not (?:see|check|cover|know|include))\b', re.IGNORECASE)


class CountError(Exception):
    pass


class Git:
    """A bare clone of one GitHub repository: the commits, and each folder and file when it is asked for."""

    def __init__(self, folder: Path, url: str, tags: bool, deadline: float):
        self.folder, self.deadline, self.texts = folder, deadline, {}
        filters = ['--filter=tree:0', '--tags' if tags else '--no-tags']
        fresh = not (folder / 'HEAD').is_file()
        if fresh:
            folder.parent.mkdir(parents=True, exist_ok=True)
            self._call(['git', 'clone', '-q', '--bare', '--single-branch', '--branch', 'main', *filters, url, str(folder)])
        if tags or not fresh:  # such a clone has only the tags on `main`; CamCraft tagged v0.34.0 on a branch of its own
            self.run('fetch', '-q', '--force', *filters, 'origin', '+refs/heads/main:refs/heads/main')

    def run(self, *args: str) -> str:
        return self._call(['git', '-C', str(self.folder), '-c', 'gc.auto=0', *args])

    def _call(self, command: list[str]) -> str:
        """Its own process group: git's helper for https would outlive git and hold the pipes open."""
        env = {**os.environ, 'GIT_TERMINAL_PROMPT': '0', 'LC_ALL': 'C'}
        name = ' '.join(a for a in command[1:] if not a.startswith('-') and not os.path.isabs(a))[:60]
        with subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env,
                              start_new_session=True) as p:
            try:
                out, err = p.communicate(timeout=max(0.1, self.deadline - time.monotonic()))
            except subprocess.TimeoutExpired as e:
                os.killpg(p.pid, signal.SIGKILL)
                raise CountError('git %s: no answer within the time limit' % name) from e
        if p.returncode:
            raise CountError('git %s: %s' % (name, err.decode('utf-8', 'replace').strip()[-300:]))
        try:
            return out.decode('utf-8')
        except UnicodeDecodeError as e:
            raise CountError('git %s: output is not valid UTF-8' % name) from e

    def files(self, commit: str, root: str) -> dict[str, str]:
        """Path below `root` -> the id of its text, for each Markdown page of the commit."""
        rows = self.run('ls-tree', '-r', '-z', commit, root + '/').split('\0')
        found = {r.split('\t', 1)[1]: r.split('\t', 1)[0].split()[2] for r in rows if r}
        out = {posixpath.relpath(p, root): oid for p, oid in found.items() if p.endswith('.md')}
        if not out:
            raise CountError('no Markdown page under %s at %s' % (root, commit[:10]))
        return out

    def load(self, old: str, new: str, root: str) -> None:
        """Get each page that differs in one request: `git diff` asks for all of them, `git show` for one at a time."""
        self.run('diff', '--numstat', '--no-renames', old, new, '--', ':(glob)%s/**/*.md' % root)

    def text(self, commit: str, name: str, oid: str = '') -> str:
        """The file `name` at the commit; with its id each text is read once for all commits that have it."""
        if not oid:
            return self.run('show', '%s:%s' % (commit, name))
        if oid not in self.texts:
            self.texts[oid] = self.run('cat-file', 'blob', oid)
        return self.texts[oid]

    def has(self, commit: str, older: str) -> bool:
        """True when `commit` has the commit `older` in its history, or is it."""
        return self.run('merge-base', commit, older).strip() == older

    def date(self, commit: str) -> str:
        return self.run('log', '-1', '--format=%cs', commit).strip()


@lru_cache(maxsize=None)
def visible(text: str) -> tuple[str, ...]:
    """What a reader sees of an English page, in order: paragraphs, titles, cells, code, and text in HTML. Not the line
    breaks of the source, comments, or front matter other than the title and description."""
    parts, out = segment.parse(text), []
    if text.startswith('+++'):
        end = next(i for i, p in enumerate(parts) if i and not isinstance(p, segment.Seg) and p.strip() == '+++')
        parts = [p for p in parts[:end] if isinstance(p, segment.Seg)] + parts[end + 1:]
    for p in parts:
        if isinstance(p, segment.Seg):
            out.append(p.text)
        elif isinstance(p, segment.Code):
            out.append(str(p))
        else:
            words = ' '.join(re.sub(r'<!--.*?-->|<[^>]*>', ' ', p, flags=re.S).split())
            if re.search(r'[^\W\d_]', words):
                out.append(words)
    return tuple(out)


def is_warning(sentence: str) -> bool:
    words = re.sub(r'`[^`]*`', ' ', sentence)
    return bool(DANGER.search(words) or HARM.search(words) and TOLD.search(words))


@lru_cache(maxsize=None)
def warnings(items: tuple[str, ...]) -> Counter:
    """The sentences of a page that are a safety warning."""
    return Counter(s for item in items for s in re.split(r'(?<=[.!?])\s+', item) if is_warning(s))


def compare(old: str, new: str) -> str:
    """`` when readers see the same text, else `safety` when a safety warning is new, gone or worded differently, else `text`."""
    a, b = visible(old), visible(new)
    return '' if a == b else 'safety' if warnings(a) != warnings(b) else 'text'


def translated(root: Path) -> dict[tuple[str, str, str], str]:
    """(part, language, page) -> the commit of the English page, from the footer of each translated page."""
    out = {}
    for name, part in PARTS.items():
        for folder in sorted(root.glob(part.pages)):
            lang = folder.relative_to(root).parts[2]
            if not folder.is_dir() or lang == 'memory':
                continue
            for f in sorted(folder.rglob('*.md')):
                found = set(SOURCE.findall(f.read_text(encoding='utf-8')))
                if len(found) != 1:
                    raise CountError('%s: its footer does not name one source commit' % f.relative_to(root))
                out[name, lang, f.relative_to(folder).as_posix()] = found.pop()
    if not out:
        raise CountError('no translated page')
    return out


def changed(git: Git, part: Part, source: str, shown: str, pages: list[str]) -> dict[str, str]:
    """Page -> `text`, `safety` or `gone`, for each of `pages` that is not the same at both commits."""
    old, new = git.files(source, part.root), git.files(shown, part.root)
    lost = [p for p in pages if p not in old]
    if lost:
        raise CountError('%s has no page %s at %s' % (part.repo, lost[0], source[:10]))
    both = [p for p in pages if p in new and (part.book or old[p] != new[p])]  # a book page can include a changed file
    git.load(source, shown, part.root)

    def text(commit: str, files: dict[str, str], page: str) -> str:
        name = posixpath.join(part.root, page)
        raw = git.text(commit, name, files[page])
        return mdbook.expand(raw, name, lambda n: git.text(commit, n)) if part.book else raw

    states = {p: compare(text(source, old, p), text(shown, new, p)) for p in both}
    return {p: 'gone' if p not in new else states[p] for p in pages if p not in new or states.get(p)}


def shown_ref(git: Git, part: Part) -> tuple[str, str]:
    """(name, commit) of what readers see."""
    name = 'main'
    if part.release:
        tags = [t for t in git.run('tag', '-l').split() if RELEASE.fullmatch(t)]
        if not tags:
            raise CountError('%s has no release tag' % part.repo)
        name = max(tags, key=lambda t: [int(n) for n in RELEASE.fullmatch(t).groups()])
    return name, git.run('rev-parse', '--verify', name + '^{commit}').strip()


def count(root: Path, work: Path, deadline: float, base: str = 'https://github.com/', today: str = '') -> dict:
    found, gits, parts = translated(root), {}, {}
    for name, part in PARTS.items():
        if part.repo not in gits:
            tags = any(p.release for p in PARTS.values() if p.repo == part.repo)
            gits[part.repo] = Git(work / (part.repo.replace('/', '--') + '.git'), base + part.repo + '.git', tags, deadline)
        git = gits[part.repo]
        ref, commit = shown_ref(git, part)
        head = git.run('rev-parse', 'main').strip()
        pages: dict[str, set[str]] = {}
        for (n, _, page), source in found.items():
            if n == name:
                pages.setdefault(source, set()).add(page)

        def one(source: str) -> tuple[str, dict]:
            mine = sorted(pages[source])
            row = {'date': git.date(source), 'pages': mine,
                   'changed': {} if git.has(source, commit) else changed(git, part, source, commit, mine)}
            if part.release:  # what the next release will bring, for the nightly report
                row['main'] = changed(git, part, source, head, mine)
            return source, row

        with ThreadPoolExecutor(3) as pool:  # each commit waits for GitHub, three at a time
            sources = dict(pool.map(one, sorted(pages)))
        parts[name] = {'shown': ref, 'commit': commit, 'date': git.date(commit), 'sources': sources}
    return {'format': FORMAT, 'counted': today or datetime.date.today().isoformat(), 'parts': parts}


def report(data: dict, root: Path) -> str:
    """The numbers of each language: pages, pages behind, those with a safety warning, those the count never compared
    (`unknown`, as on the site: not behind, and not up to date), and behind `main`."""
    found, parts = translated(root), data['parts']
    out = ['## Translated docs: pages whose English page has changed', '',
           'Counted on %s. Unknown: pages that this count did not compare.' % data['counted'], '']
    for name, part in PARTS.items():
        p = parts[name]
        out += ['### %s' % part.title, '', 'Readers see `%s` (`%s`, %s).' % (p['shown'], p['commit'][:10], p['date']), '',
                '| Language | Source | Pages | Behind | Safety warning | Unknown |' + (' Behind `main` |' if part.release else ''),
                '|---|---|--:|--:|--:|--:|' + ('--:|' if part.release else '')]
        for lang in sorted({la for n, la, _ in found if n == name}):
            mine = {pg: c for (n, la, pg), c in found.items() if (n, la) == (name, lang)}
            lost = sorted(set(mine.values()) - set(p['sources']))
            if lost:
                raise CountError('%s, %s: commit %s is not in the count' % (part.title, lang, lost[0][:10]))
            states = [p['sources'][c]['changed'].get(pg, '') if pg in p['sources'][c]['pages'] else 'unknown'
                      for pg, c in mine.items()]
            unknown = states.count('unknown')
            row = [lang, ', '.join(sorted({p['sources'][c]['date'] for c in mine.values()})), len(mine),
                   sum(map(bool, states)) - unknown, states.count('safety'), unknown]
            if part.release:
                row.append(sum(pg in p['sources'][c]['main'] for pg, c in mine.items()))
            out.append('| %s |' % ' | '.join(map(str, row)))
        out.append('')
    return '\n'.join(out)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description='Count the translated pages whose English page has changed.')
    sub = ap.add_subparsers(dest='cmd', required=True)
    c = sub.add_parser('count', help='compare with the English pages on GitHub')
    c.add_argument('--out', required=True, type=Path)
    c.add_argument('--last', type=Path, help='the last known count, taken when GitHub cannot be read')
    c.add_argument('--limit', type=float, default=60, help='seconds for all of it (default: 60)')
    c.add_argument('--work', type=Path, default=ROOT / 'target' / 'docs-behind', help='the folder of the clones')
    c.add_argument('--base', default='https://github.com/', help='where the repositories are (for a test)')
    r = sub.add_parser('report', help='print the numbers of each language as Markdown')
    r.add_argument('file', type=Path)
    a = ap.parse_args(argv)
    try:
        if a.cmd == 'report':
            print(report(json.loads(a.file.read_text(encoding='utf-8')), ROOT))
            return 0
        try:
            text = json.dumps(count(ROOT, a.work, time.monotonic() + a.limit, a.base), indent=1, sort_keys=True) + '\n'
        except (CountError, ValueError) as e:  # a page the parser refuses falls back too, as the site build promises
            if not a.last:
                raise
            print('behind: warning: %s; the last known count is used' % e, file=sys.stderr)
            text = a.last.read_text(encoding='utf-8')
        a.out.parent.mkdir(parents=True, exist_ok=True)
        a.out.write_text(text, encoding='utf-8')
    except (CountError, ValueError, KeyError, OSError) as e:
        print('behind: error: %s' % e, file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
