#!/usr/bin/env python3
# Provenance: opens one issue when CamCraft has a newer release than releases.d names (CamCraftLabs#1610);
# our own code, over the GitHub REST API's documentation (releases, issues) and behind.py's counts.
"""Notices a new CamCraft release without a person, and writes one issue for it.

    python3 -I tools/docs-i18n/newest.py --repo owner/name [--count FILE] [--dry-run]

The newest release of NeoTech/Camcraft (GitHub's "latest release", so a nightly never counts) is compared with
the newest `vN.N.0` that `tools/docs-i18n/releases.d/` names. When it is newer, the script opens one issue that
names the release and lists the pages each language has behind for it, from the count of behind.py; a later run
brings the open issue up to date, and a closed one is left closed. With `--count` it reads that behind.py count
file; without it, it makes the count itself (git and GitHub, under a minute). It changes no code and starts
nothing: a person or an agent does the refresh, in the pull requests that tools/docs-i18n/README.md describes.
"""

from __future__ import annotations

import argparse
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


def gh_json(endpoint: str, data: str | None = None):
    """One GitHub REST API call with the gh CLI, as a dict."""
    cmd = ['gh', 'api', endpoint]
    if data is not None:
        cmd += ['--method', 'POST', '--input', '-']
    done = subprocess.run(cmd, input=data, capture_output=True, text=True)
    if done.returncode != 0:
        raise CountError('gh api %s: exit %d: %s' % (endpoint, done.returncode, done.stderr.strip()[-300:]))
    return json.loads(done.stdout)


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


def issue(release: dict, sha: str, per_lang: dict[str, list[tuple[str, str]]]) -> tuple[str, str]:
    """The title and the body of the issue."""
    tag = release['tag_name']
    page = 'https://github.com/%s/releases/tag/%s' % (SOURCE, tag)
    body = [MARKER,
            'The newest CamCraft release is [%s](%s) (%s, commit `%s`). The translated guide on %s is behind for it:'
            % (tag, page, release.get('published_at', '')[:10], sha, DOCS),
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
    body += ['', 'What to do, in the steps of tools/docs-i18n/README.md ("After a CamCraft release"):',
             '1. Name the release: write the commit above into `tools/docs-i18n/releases.d/%s.txt`.' % tag,
             '2. Refresh the pages, one language in one pull request: only the paragraphs whose text changed.',
             '   A changed safety warning gets one more full reading.',
             '3. After the last language, make the last known count again (`behind.py count --out`',
             '   `tools/docs-i18n/behind.last.json`), and close this issue.',
             '', 'The nightly run updates this issue while the release is the newest. CamCraftLabs#1610.']
    return 'CamCraft %s is out: the translated guide is behind' % tag, '\n'.join(body)


def ours(issues: list) -> dict | None:
    """The open issue that this script wrote, if any. Someone else's text with the marker does not count."""
    found = [i for i in issues if 'pull_request' not in i and i['user']['login'] == BOT
             and (i['body'] or '').startswith(MARKER)]
    return min(found, key=lambda i: i['number'], default=None)


def plan(release: dict | None, sha: str, per_lang: dict, issues: list) -> tuple | None:
    """What to write: (issue number or None for a new one, title, body), or None for nothing."""
    if release is None:
        return None
    title, body = issue(release, sha, per_lang)
    old = ours(issues)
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
        named = named_release(HERE / 'releases.d')
        release = gh_json('repos/%s/releases/latest' % SOURCE)
        tag = release.get('tag_name', '')
        if number(tag) is None:
            print('newest: %s is not a vN.N.0 release; nothing to do' % tag)
            return 0
        if named and number(tag) <= number(named):
            print('newest: %s is no newer than %s; nothing to do' % (tag, named))
            return 0
        if a.count:
            count = json.loads(a.count.read_text(encoding='utf-8'))
        else:
            count = behind.count(behind.ROOT, a.work, time.monotonic() + a.limit, a.base)
        per_lang = rows(count, behind.ROOT)
        ref = gh_json('repos/%s/git/ref/tags/%s' % (SOURCE, tag))
        sha = tag_commit(ref['object']['sha'], ref['object']['type'])
        todo = plan(release, sha, per_lang, gh_json('repos/%s/issues?state=open&creator=%s&per_page=100' % (a.repo, BOT)))
        if todo is None:
            print('newest: %s is named or the issue holds its numbers; nothing to write' % tag)
            return 0
        at, title, body = todo
        if a.dry_run:
            print('%s: %s\n\n%s' % ('update #' + str(at) if at else 'new issue', title, body))
        elif at:
            subprocess.run(['gh', 'api', 'repos/%s/issues/%d' % (a.repo, at), '--method', 'PATCH', '--input', '-'],
                           input=json.dumps({'title': title, 'body': body}), capture_output=True, text=True, check=True)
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
