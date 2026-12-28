# Provenance: tests of behind.py on small git repositories of our own (CamCraftLabs#1491).
from __future__ import annotations

import contextlib
import io
import json
import os
import socket
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

import behind  # noqa: E402

LAST = HERE.parent / 'behind.last.json'
FRONT = '+++\ntitle = "Tools"\nweight = 1\n+++\n\n'
AIR = 'Run an air cut before the first part.'


class Repo:
    """A repository of a project, where `count` finds it below the folder BASE."""

    def __init__(self, base: Path, name: str):
        self.folder = base / (name + '.git')
        self.folder.mkdir(parents=True)
        self.git('init', '-q', '-b', 'main')
        for key in ('uploadpack.allowFilter', 'uploadpack.allowAnySHA1InWant'):  # as GitHub has them
            self.git('config', key, 'true')

    def git(self, *args: str) -> str:
        who = {'GIT_%s_%s' % (r, k): v for r in ('AUTHOR', 'COMMITTER') for k, v in (
            ('NAME', 'test'), ('EMAIL', 'test@example.org'), ('DATE', '2026-12-01T12:00:00Z'))}
        env = {**os.environ, **who, 'GIT_CONFIG_GLOBAL': os.devnull, 'GIT_CONFIG_NOSYSTEM': '1'}
        return subprocess.run(['git', '-C', str(self.folder), *args], check=True, capture_output=True, text=True, env=env).stdout

    def commit(self, files: dict[str, str | None], tag: str = '') -> str:
        """FILES: path -> text, None to delete it."""
        for name, text in files.items():
            f = self.folder / name
            if text is None:
                f.unlink()
            else:
                f.parent.mkdir(parents=True, exist_ok=True)
                f.write_text(text, encoding='utf-8')
        self.git('add', '-A')
        self.git('commit', '-q', '--allow-empty', '-m', 'x')
        if tag:
            self.git('tag', tag)
        return self.git('rev-parse', 'HEAD').strip()


def translate(root: Path, folder: str, page: str, commit: str) -> None:
    f = root / folder / page
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text('Text.\n\n[a](https://x.example/new?commit=%s) [b](https://x.example/new?commit=%s)\n' % (commit, commit),
                 encoding='utf-8')


class CountTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        self.cam, self.solid = Repo(self.tmp / 'hub', 'NeoTech/Camcraft'), Repo(self.tmp / 'hub', 'tangency-labs/solidcraft')
        self.root = self.tmp / 'labs'
        self.site = {'site/content/%s.md' % n: FRONT + 'One line\nand another.\n\n%s\n' % AIR for n in 'abcd'}
        guide = {'docs/user-guide/u.md': '# U\n\nText.\n'}
        self.first = self.cam.commit({**self.site, **guide}, 'v0.9.0')
        book = self.solid.commit({'docs/book/src/p.md': '# P\n\n{{#include ../../more.md}}\n', 'docs/more.md': 'More.\n'})
        for page in 'abcd':
            translate(self.root, 'pilot/docs-full/de/site/de', page + '.md', self.first)
        translate(self.root, 'pilot/docs-full/de/user-guide/de', 'u.md', self.first)
        translate(self.root, 'pilot/scbook/de', 'p.md', book)
        (self.root / 'pilot/scbook/memory/de').mkdir(parents=True)

    def count(self) -> dict:
        return behind.count(self.root, self.tmp / 'work', time.monotonic() + 60, 'file://%s/' % (self.tmp / 'hub'), '2026-12-27')

    def changed(self, part: str, key: str = 'changed') -> dict:
        (row,) = self.count()['parts'][part]['sources'].values()
        return row[key]

    def test_it_compares_the_text_and_not_the_date_or_the_line_breaks(self):
        self.cam.commit({
            'site/content/a.md': FRONT.replace('= 1', '= 7') + '<!-- a note -->\nOne\nline and another.\n\n%s\n' % AIR,
            'site/content/b.md': FRONT + 'One line and a new one.\n\n%s\n' % AIR,
            'site/content/c.md': FRONT + 'One line and another.\n\nRun an air cut before each part.\n',
            'site/content/d.md': None}, 'v0.10.0')
        data = self.count()
        site = data['parts']['site']
        self.assertEqual(site['sources'][self.first]['changed'], {'b.md': 'text', 'c.md': 'safety', 'd.md': 'gone'})
        self.assertEqual((site['shown'], data['counted']), ('v0.10.0', '2026-12-27'))  # 0.10 is newer than 0.9
        text = behind.report(data, self.root)
        self.assertIn('| de | 2026-12-01 | 4 | 3 | 1 | 0 | 3 |', text)
        self.assertIn('Readers see `v0.10.0`', text)

    def test_the_report_calls_a_page_that_was_never_compared_unknown(self):
        self.cam.commit({'site/content/b.md': FRONT + 'New.\n\n%s\n' % AIR}, 'v0.10.0')
        data = self.count()
        translate(self.root, 'pilot/docs-full/de/site/de', 'late.md', self.first)  # after the count, from a commit it knows
        translate(self.root, 'pilot/docs-full/de/user-guide/de', 'late.md', self.first)
        text = behind.report(data, self.root)
        self.assertIn('| Language | Source | Pages | Behind | Safety warning | Unknown | Behind `main` |', text)
        self.assertIn('| de | 2026-12-01 | 5 | 1 | 0 | 1 | 1 |', text)  # the website: b.md is behind, late.md is unknown
        self.assertIn('| de | 2026-12-01 | 2 | 0 | 0 | 1 |', text)  # the user guide
        self.assertIn('| de | 2026-12-01 | 1 | 0 | 0 | 0 |', text)  # the book: each page was compared

    def test_the_website_counts_at_its_release_and_the_user_guide_at_once(self):
        new = FRONT + 'New.\n'
        self.cam.commit({'site/content/a.md': new, 'docs/user-guide/u.md': '# U\n\nNew text.\n'})
        self.assertEqual(self.changed('site'), {})
        self.assertEqual(self.changed('site', 'main'), {'a.md': 'safety'})  # its warning is gone
        self.assertEqual(self.changed('user-guide'), {'u.md': 'text'})
        self.cam.commit({}, 'v0.9.1')  # no website is built from such a tag
        self.assertEqual(self.changed('site'), {})
        self.cam.commit({}, 'v1.0.0')
        self.assertEqual(self.changed('site'), {'a.md': 'safety'})

    def test_a_translation_that_is_newer_than_the_release_is_not_behind(self):
        newer = self.cam.commit({'site/content/a.md': FRONT + 'New.\n'})
        for page in 'abcd':
            translate(self.root, 'pilot/docs-full/de/site/de', page + '.md', newer)
        self.assertEqual(self.changed('site'), {})

    def test_a_release_that_is_not_on_main_is_found(self):
        self.cam.git('switch', '-q', '-c', 'release')
        released = self.cam.commit({'site/content/a.md': self.site['site/content/a.md'].replace('One', 'Released')}, 'v0.10.0')
        self.cam.git('switch', '-q', 'main')
        self.cam.commit({'docs/user-guide/u.md': '# U\n\nLater.\n'})
        site = self.count()['parts']['site']
        self.assertEqual((site['shown'], site['commit']), ('v0.10.0', released))
        self.assertEqual(self.changed('site'), {'a.md': 'text'})

    def test_a_page_of_the_book_changes_with_the_file_that_it_includes(self):
        self.assertEqual(self.changed('book'), {})
        self.solid.commit({'docs/more.md': 'More and more.\n'})
        self.assertEqual(self.changed('book'), {'p.md': 'text'})

    def test_a_page_the_parser_refuses_falls_back_to_the_last_known_count(self):
        self.cam.commit({'docs/user-guide/u.md': 'U\n=\n\nText.\n'})  # an underlined heading: segment.parse refuses it
        out = self.tmp / 'out.json'
        args = ['count', '--out', str(out), '--work', str(self.tmp / 'work'),
                '--base', 'file://%s/' % (self.tmp / 'hub')]
        real, behind.ROOT = behind.ROOT, self.root  # the small repositories of this test, not the committed pilot
        self.addCleanup(setattr, behind, 'ROOT', real)
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            self.assertEqual(behind.main([*args, '--last', str(LAST)]), 0)
        self.assertEqual(out.read_bytes(), LAST.read_bytes())
        self.assertIn('an underlined heading is not supported', err.getvalue())
        self.assertIn('the last known count is used', err.getvalue())
        out.unlink()
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            self.assertEqual(behind.main(args), 1)  # without a last known count the count stops, as the nightly sees it
        self.assertFalse(out.exists())
        self.assertIn('an underlined heading is not supported', err.getvalue())

    def test_a_page_with_no_source_commit_is_an_error(self):
        translate(self.root, 'pilot/docs-full/de/site/de', 'a.md', 'x')
        with self.assertRaisesRegex(behind.CountError, 'a.md: its footer does not name one source commit'):
            self.count()

    def test_no_repository_is_an_error(self):
        with self.assertRaises(behind.CountError):
            behind.count(self.root, self.tmp / 'other', time.monotonic() + 60, 'file://%s/' % (self.tmp / 'nowhere'))


class CommandTests(unittest.TestCase):
    def test_a_server_that_does_not_answer_gives_the_last_known_count_in_time(self):
        with socket.create_server(('127.0.0.1', 0)) as silent, tempfile.TemporaryDirectory() as tmp:
            base = 'http://127.0.0.1:%d/' % silent.getsockname()[1]
            out, err = Path(tmp) / 'out.json', io.StringIO()
            args = ['count', '--out', str(out), '--work', tmp + '/w', '--base', base, '--limit', '1']
            start = time.monotonic()
            with contextlib.redirect_stderr(err):
                self.assertEqual(behind.main([*args, '--last', str(LAST)]), 0)
                self.assertEqual(out.read_bytes(), LAST.read_bytes())
                out.unlink()
                self.assertEqual(behind.main(args), 1)  # as the nightly run calls it
            self.assertLess(time.monotonic() - start, 20)
            self.assertFalse(out.exists())
            self.assertIn('no answer within the time limit; the last known count is used', err.getvalue())

    def test_the_last_known_count_is_one(self):
        data = json.loads(LAST.read_text(encoding='utf-8'))
        self.assertEqual((data['format'], sorted(data['parts'])), (behind.FORMAT, sorted(behind.PARTS)))


class WarningTests(unittest.TestCase):
    def test_what_is_a_safety_warning(self):
        for text in ('Run an air cut first.', 'Air-cut this program before you cut a bar with it.', 'Drafted, not verified on a control.',
                     'Check the clamps yourself: the tool can hit the fixture.', 'The holder is not checked for collisions.',
                     '**Warning:** the spindle starts.', 'Keep a hand on feed hold.'):
            self.assertTrue(behind.is_warning(text), text)
        for text in ('`sudo snap install --dangerous x` installs it.', 'The answer lists the `warnings` of the post.',
                     'The status line shows a warning.', 'The picture shows a gouge in red.', 'Press **OK**.'):
            self.assertFalse(behind.is_warning(text), text)

    def test_only_a_change_of_the_warning_itself_counts_as_one(self):
        self.assertEqual(behind.compare('Old. %s\n' % AIR, 'New. %s\n' % AIR), 'text')
        self.assertEqual(behind.compare('Old.\n', 'Old. %s\n' % AIR), 'safety')
        self.assertEqual(behind.compare('Old.\n\n    code\n', 'Old.\n\n    other code\n'), 'text')


if __name__ == '__main__':
    unittest.main()
