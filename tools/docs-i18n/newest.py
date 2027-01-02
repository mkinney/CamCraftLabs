#!/usr/bin/env python3
# Provenance: opens one issue when CamCraft has a newer release than releases.d names (CamCraftLabs#1610);
# our own code, over the GitHub REST API's documentation (releases, issues) and behind.py's counts.
"""Notices a new CamCraft release without a person, and writes one issue for it.

    python3 -I tools/docs-i18n/newest.py --repo owner/name [--count FILE] [--dry-run]

The release is the newest `vN.N.0` of NeoTech/Camcraft, the one that the count of behind.py compares with (a later
patch release does not hide it), once GitHub has it published. When it is newer than each one that
`tools/docs-i18n/releases.d/` names, the script opens one issue that names the release and lists the website pages
each language has behind for it. A later run brings the open issue of the release up to date, also when the release
is named by then. A closed one is left closed, and no second one is opened for the same release. With `--count` it
reads that behind.py count file; without it, it makes the count itself (git and GitHub, under a minute). It changes
no code and starts nothing: a person or an agent does the refresh, in the pull requests that
tools/docs-i18n/README.md describes.
"""

from __future__ import annotations

import argparse
import itertools
import json
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # python3 -I leaves the script's folder off the path
import behind  # noqa: E402
from behind import CountError, RELEASE  # noqa: E402

SOURCE = 'NeoTech/Camcraft'
MARKER = '<!-- camcraft-release-newest -->'
BOT = 'github-actions[bot]'
LABEL = 'documentation'
DOCS = 'https://labs.craftydevs.org/docs/'
NOT_THE_GUIDE = ('The user guide is not in this table: it is compared with `main`, and the summary of the nightly '
                 '`docs-behind` job has its numbers.')


def gh_json(endpoint: str, data: str | None = None, method: str = 'POST'):
    """One GitHub REST API call with the gh CLI, as a dict; `method` is for a call with data."""
    cmd = ['gh', 'api', endpoint]
    if data is not None:
        cmd += ['--method', method, '--input', '-']
    done = subprocess.run(cmd, input=data, capture_output=True, text=True)
    if done.returncode != 0:
        raise CountError('gh api %s: exit %d: %s' % (endpoint, done.returncode, done.stderr.strip()[-300:]))
    return json.loads(done.stdout)


def gh_all(endpoint: str) -> list:
    """Every row of a GitHub list, page by page."""
    out: list = []
    for page in itertools.count(1):
        rows = gh_json('%s%sper_page=100&page=%d' % (endpoint, '&' if '?' in endpoint else '?', page))
        out += rows
        if len(rows) < 100:
            return out


def number(tag: str) -> tuple[int, int, int]:
    """`v1.10.0` as numbers to compare; None for anything that is no such release."""
    match = RELEASE.fullmatch(tag)
    return (int(match.group(1)), int(match.group(2)), 0) if match else None


def named_release(folder: Path) -> str | None:
    """The newest vN.N.0 that releases.d names, and None when the folder names none."""
    best: tuple | None = None
    for f in sorted(folder.glob('v*.txt')):
        key = number(f.stem)
        if key and (best is None or key > best[0]):
            best = (key, f.stem)
    return best[1] if best else None


def tag_commit(sha: str, kind: str) -> str:
    """The commit of a tag: the tag object's commit when the tag is annotated."""
    if kind != 'tag':
        return sha
    obj = gh_json('repos/%s/git/tags/%s' % (SOURCE, sha))
    return obj['object']['sha']


def rows(count: dict, root: Path) -> dict[str, list[tuple[str, str]]]:
    """Language -> (page, state) for the CamCraft website part: the pages behind the shown release."""
    found = behind.translated(root)
    part = count['parts']['site']
    out: dict[str, list[tuple[str, str]]] = {}
    for (name, lang, page), commit in sorted(found.items()):
        if name != 'site':
            continue
        source = part['sources'].get(commit)
        if source is None:  # a commit the count never compared: not behind, as on the site
            continue
        state = source['changed'].get(page, '')
        if state:
            out.setdefault(lang, []).append((page, state))
    return out


def release_page(tag: str) -> str:
    return 'https://github.com/%s/releases/tag/%s' % (SOURCE, tag)


def steps(tag: str) -> list[str]:
    """The end of the body, the same for each count."""
    return ['What to do, in the steps of tools/docs-i18n/README.md ("After a CamCraft release"):',
            '1. Name the release: write the commit above into `tools/docs-i18n/releases.d/%s.txt`.' % tag,
            '2. Refresh the pages, one language in one pull request: only the paragraphs whose text changed.',
            '   A changed safety warning gets one more full reading.',
            '3. After the last language, make the last known count again (`behind.py count --out`',
            '   `tools/docs-i18n/behind.last.json`), and close this issue.',
            '', 'The nightly run updates this issue while it is open and the release is the newest. CamCraftLabs#1610.']


def issue(release: dict, sha: str, per_lang: dict[str, list[tuple[str, str]]]) -> tuple[str, str]:
    """The title and the body of the issue."""
    tag = release['tag_name']
    first = ('The CamCraft website is built from release [%s](%s) (%s, commit `%s`). '
             % (tag, release_page(tag), release.get('published_at', '')[:10], sha))
    if not per_lang:  # the refresh is done, and the issue is still open
        return ('CamCraft %s is out: the translated website pages are up to date' % tag,
                '\n'.join([MARKER, first + 'No translated website page on %s is behind for it.' % DOCS, '', *steps(tag)]))
    body = [MARKER, first + 'The translated website pages on %s are behind for it. %s' % (DOCS, NOT_THE_GUIDE),
            '',
            '| Language | Pages behind | With a safety warning |',
            '|---|--:|--:|']
    for lang in sorted(per_lang):
        mine = per_lang[lang]
        body.append('| %s | %d | %d |' % (lang, len(mine), sum(state == 'safety' for _, state in mine)))
    sets = {lang: sorted(page for page, _ in mine) for lang, mine in per_lang.items()}
    body += ['', 'Pages behind, in every language listed above:', '']
    allpages = sorted({page for pages in sets.values() for page in pages})
    safety = {page for mine in per_lang.values() for page, state in mine if state == 'safety'}
    for page in allpages:
        body.append('- %s%s' % (page, ' — safety warning' if page in safety else ''))
    if len({tuple(pages) for pages in sets.values()}) > 1:
        body += ['', 'Not the same in every language; the table above gives each one its own count.']
    body += ['', *steps(tag)]
    return 'CamCraft %s is out: the translated guide is behind' % tag, '\n'.join(body)


def ours(issues: list) -> list[dict]:
    """The issues that this script wrote, the oldest first. Someone else's text with the marker does not count."""
    return sorted((i for i in issues if 'pull_request' not in i and i['user']['login'] == BOT
                   and (i['body'] or '').startswith(MARKER)), key=lambda i: i['number'])


def plan(release: dict | None, sha: str, per_lang: dict, issues: list, named: bool = False) -> tuple | None:
    """What to write: (issue number or None for a new one, title, body), or None for nothing. `issues` has the closed
    ones too; `named` is True when releases.d names this release or a newer one."""
    if release is None:
        return None
    mine = ours(issues)
    about = [i for i in mine if '](%s)' % release_page(release['tag_name']) in i['body']]
    old = next((i for i in about if i['state'] == 'open'), None)
    if old is None:
        if named or about:  # the refresh has begun, or someone closed the issue of this release
            return None
        old = next((i for i in mine if i['state'] == 'open'), None)  # the issue of an older release goes on with this one
    title, body = issue(release, sha, per_lang)
    if old and (old['title'], old['body'].replace('\r\n', '\n')) == (title, body):
        return None
    return (old['number'] if old else None), title, body


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument('--repo', required=True, help='owner/name of the repository that gets the issue')
    ap.add_argument('--count', type=Path, help='a behind.py count file; the script counts itself without it')
    ap.add_argument('--work', type=Path, default=behind.ROOT / 'target' / 'docs-behind', help='the folder of the clones')
    ap.add_argument('--base', default='https://github.com/', help='where the repositories are (for a test)')
    ap.add_argument('--limit', type=float, default=300, help='seconds for the count (default: 300)')
    ap.add_argument('--dry-run', action='store_true', help='print the issue and write nothing')
    a = ap.parse_args(argv)
    try:
        if a.count:
            count = json.loads(a.count.read_text(encoding='utf-8'))
        else:
            count = behind.count(behind.ROOT, a.work, time.monotonic() + a.limit, a.base)
        tag = count['parts']['site']['shown']  # the newest vN.N.0 tag: the release that the numbers are for
        if number(tag) is None:
            raise CountError('the count compares the website with %s, which is no vN.N.0 release' % tag)
        release = next((r for r in gh_all('repos/%s/releases' % SOURCE)
                        if r['tag_name'] == tag and not r['draft'] and not r['prerelease']), None)
        if release is None:
            print('newest: %s has a tag and no published release yet; nothing to do' % tag)
            return 0
        named = named_release(HERE / 'releases.d')
        ref = gh_json('repos/%s/git/ref/tags/%s' % (SOURCE, tag))
        sha = tag_commit(ref['object']['sha'], ref['object']['type'])
        todo = plan(release, sha, rows(count, behind.ROOT), gh_all('repos/%s/issues?state=all&creator=%s' % (a.repo, BOT)),
                    named is not None and number(tag) <= number(named))
        if todo is None:
            print('newest: %s is named, or its issue is closed or holds these numbers; nothing to write' % tag)
            return 0
        at, title, body = todo
        if a.dry_run:
            print('%s: %s\n\n%s' % ('update #' + str(at) if at else 'new issue', title, body))
        elif at:
            gh_json('repos/%s/issues/%d' % (a.repo, at), json.dumps({'title': title, 'body': body}), 'PATCH')
            print('updated #%d: %s' % (at, title))
        else:
            made = gh_json('repos/%s/issues' % a.repo, json.dumps({'title': title, 'body': body, 'labels': [LABEL]}))
            print('opened #%d: %s' % (made['number'], title))
    except (CountError, ValueError, KeyError, OSError) as e:
        print('newest: error: %s' % e, file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
