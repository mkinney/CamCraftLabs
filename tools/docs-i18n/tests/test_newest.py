# Provenance: tests of tools/docs-i18n/newest.py, the nightly notice of a new CamCraft release
# (CamCraftLabs#1610). No network: the release, the count and the issues are made here. Our own fixtures.
import contextlib
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock
from urllib.parse import parse_qs, urlsplit

TOOLS = Path(os.path.dirname(os.path.abspath(__file__))).parent
sys.path.insert(0, str(TOOLS))
import newest  # noqa: E402

COMMIT = 'd4955b89a2f8b5ecc31e62334bdf916aa33375c5'


def release(tag='v0.35.0'):
    return {'tag_name': tag, 'published_at': '2026-12-31T03:38:52Z'}


def written(number, title, body, login=newest.BOT, state='open'):
    return {'number': number, 'title': title, 'body': body, 'user': {'login': login}, 'state': state}


def count_file():
    """A count of behind.py for one translated website page, one of them with a safety warning."""
    return {'parts': {'site': {'sources': {COMMIT: {
        'changed': {'a.md': 'safety', 'b.md': 'text'},
        'pages': ['a.md', 'b.md']}}}}}


def fake_root(tmp, lang='de', page='guide/a.md'):
    """A repository folder with one translated website page whose footer names COMMIT."""
    folder = Path(tmp) / 'pilot' / 'docs-full' / lang / 'site' / lang
    folder.mkdir(parents=True)
    (folder / 'a.md').write_text(
        '# A\n\ntext\n\n**Änderung vorschlagen:** [link](https://x/issues/new?commit=%s)\n' % COMMIT,
        encoding='utf-8')
    return Path(tmp)


class NewestRelease(unittest.TestCase):
    def test_named_release_is_the_newest_vN_N_0(self):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            self.assertIsNone(newest.named_release(d))
            (d / 'v0.33.0.txt').write_text('x\n')
            (d / 'v0.34.0.txt').write_text('y\n')
            (d / 'notes.txt').write_text('ignored\n')
            (d / 'split.txt').write_text('ignored\n')
            self.assertEqual(newest.named_release(d), 'v0.34.0')
            (d / 'v0.100.0.txt').write_text('z\n')
            self.assertEqual(newest.named_release(d), 'v0.100.0')

    def test_number_reads_only_vN_N_0(self):
        self.assertEqual(newest.number('v1.10.0'), (1, 10, 0))
        self.assertIsNone(newest.number('v1.2.3'))
        self.assertIsNone(newest.number('nightly'))

    def test_rows_lists_the_pages_behind_the_release_per_language(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(tmp)
            self.assertEqual(newest.rows(count_file(), root), {'de': [('a.md', 'safety')]})
            fake_root(tmp, lang='fr')
            data = {'parts': {'site': {'sources': {COMMIT: {
                'changed': {'a.md': 'safety'}, 'pages': ['a.md']}}}}}
            self.assertEqual(newest.rows(data, root), {'de': [('a.md', 'safety')], 'fr': [('a.md', 'safety')]})

    def test_a_commit_the_count_never_compared_is_unknown(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(tmp)
            data = {'parts': {'site': {'sources': {}}}}
            self.assertEqual(newest.rows(data, root), {})

    def test_the_issue_names_the_release_and_the_pages_of_each_language(self):
        title, body = newest.issue(release(), 'abc123', {'de': [('guide/a.md', 'safety')],
                                                         'fr': [('guide/a.md', 'safety')]})
        self.assertIn('v0.35.0', title)
        self.assertTrue(body.startswith(newest.MARKER))
        self.assertIn('| de | 1 | 1 |', body)
        self.assertIn('| fr | 1 | 1 |', body)
        self.assertIn('guide/a.md — safety warning', body)
        self.assertIn('releases.d/v0.35.0.txt', body)
        self.assertIn('CamCraftLabs#1610', body)

    def test_plan_writes_once_and_then_only_a_change(self):
        per_lang = {'de': [('guide/a.md', 'safety')]}
        todo = newest.plan(release(), 'abc123', per_lang, [])
        self.assertIsNotNone(todo)
        number, title, body = todo
        self.assertIsNone(number)
        old = [written(7, title, body)]
        self.assertIsNone(newest.plan(release(), 'abc123', per_lang, old))
        number, title, body = newest.plan(release('v0.36.0'), 'def456', per_lang, old)
        self.assertEqual(number, 7)
        self.assertIn('v0.36.0', title)
        self.assertIsNone(newest.plan(release('v0.36.0'), 'def456', per_lang,
                                      [written(7, title, body.replace('\n', '\r\n'))]))

    def test_a_closed_issue_is_left_closed_and_another_persons_is_never_changed(self):
        per_lang = {'de': [('guide/a.md', 'safety')]}
        _, title, body = newest.plan(release(), 'abc123', per_lang, [])
        closed = written(7, title, body, state='closed')
        self.assertIsNone(newest.plan(release(), 'abc123', {}, [closed]))  # not changed, and no second one
        number, title, _ = newest.plan(release('v0.36.0'), 'def456', per_lang, [closed])
        self.assertIsNone(number)  # the next release gets an issue of its own
        self.assertIn('v0.36.0', title)
        number, _, _ = newest.plan(release(), 'abc123', per_lang, [written(8, title, body, login='mkinney')])
        self.assertIsNone(number)  # someone else's text with the marker does not count

    def test_no_release_is_nothing(self):
        self.assertIsNone(newest.plan(None, 'abc123', {}, []))

    def test_tag_commit_peels_annotated_tag_under_repos_endpoint(self):
        self.assertEqual(newest.tag_commit('deadbeef', 'commit'), 'deadbeef')
        seen = []
        orig = newest.gh_json
        try:
            def fake(endpoint, data=None):
                seen.append(endpoint)
                return {'object': {'sha': 'cafebabe'}}
            newest.gh_json = fake
            self.assertEqual(newest.tag_commit('12345678', 'tag'), 'cafebabe')
        finally:
            newest.gh_json = orig
        self.assertEqual(seen, ['repos/NeoTech/Camcraft/git/tags/12345678'])


class FakeGitHub:
    """Answers `gh api` from lists made here, and keeps what is written."""

    def __init__(self, *tags):
        self.releases = [{**release(t), 'draft': False, 'prerelease': False} for t in tags]  # the newest first
        self.issues, self.writes, self.refuse = [], [], ''

    def run(self, cmd, input=None, **how):
        method = cmd[cmd.index('--method') + 1] if '--method' in cmd else 'GET'
        code, out, err = 0, None, ''
        if method != 'GET' and self.refuse:
            code, err = 1, self.refuse
        else:
            out = self.answer(method, urlsplit(cmd[2]), json.loads(input) if input else None)
        if code and how.get('check'):
            raise subprocess.CalledProcessError(code, cmd, '', err)
        return subprocess.CompletedProcess(cmd, code, json.dumps(out), err)

    def answer(self, method, url, data):
        asked = {k: v[0] for k, v in parse_qs(url.query).items()}
        if method == 'POST':
            self.issues.insert(0, written(len(self.issues) + 1, data['title'], data['body']))
            self.writes.append('open')
            return self.issues[0]
        if method == 'PATCH':
            issue = next(i for i in self.issues if url.path.endswith('/issues/%d' % i['number']))
            issue.update(data)
            self.writes.append('update #%d' % issue['number'])
            return issue
        if url.path.endswith('/releases/latest'):
            return self.releases[0]
        if '/git/ref/tags/' in url.path:
            return {'object': {'sha': 'abc123', 'type': 'commit'}}
        rows = self.releases if url.path.endswith('/releases') else [
            i for i in self.issues if asked.get('state', 'open') in ('all', i['state'])]
        size, page = int(asked.get('per_page', 30)), int(asked.get('page', 1))
        return rows[(page - 1) * size:page * size]


class Nightly(unittest.TestCase):
    """main() as the nightly runs it, night after night."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = fake_root(tmp.name)
        (self.root / 'releases.d').mkdir()
        self.name('v0.34.0')

    def name(self, tag):
        (self.root / 'releases.d' / (tag + '.txt')).write_text(COMMIT + '\n')

    def night(self, hub, shown='v0.35.0', changed=None):
        """One run; gives its exit code, output and error output."""
        count = count_file()
        count['parts']['site']['shown'] = shown
        if changed is not None:
            count['parts']['site']['sources'][COMMIT]['changed'] = changed
        file = self.root / 'count.json'
        file.write_text(json.dumps(count), encoding='utf-8')
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.object(newest, 'HERE', self.root), mock.patch.object(newest.behind, 'ROOT', self.root), \
                mock.patch.object(newest.subprocess, 'run', hub.run), \
                contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = newest.main(['--repo', 'o/r', '--count', str(file)])
        return code, out.getvalue(), err.getvalue()

    def test_a_named_release_still_updates_its_open_issue(self):
        hub = FakeGitHub('v0.35.0', 'v0.34.0')
        self.assertEqual(self.night(hub)[0], 0)
        self.assertIn('| de | 1 | 1 |', hub.issues[0]['body'])
        self.name('v0.35.0')  # step 1 of the issue
        self.assertEqual(self.night(hub, changed={'a.md': 'text'})[0], 0)
        self.assertIn('| de | 1 | 0 |', hub.issues[0]['body'])
        self.assertEqual(self.night(hub, changed={})[0], 0)  # the last language is done
        self.assertNotIn('| de |', hub.issues[0]['body'])
        self.assertIn('No translated website page', hub.issues[0]['body'])
        self.assertIn('up to date', hub.issues[0]['title'])
        self.assertEqual(self.night(hub, changed={})[0], 0)  # the same numbers: nothing to write
        self.assertEqual(hub.writes, ['open', 'update #1', 'update #1'])

    def test_a_named_release_opens_no_issue(self):
        hub = FakeGitHub('v0.35.0', 'v0.34.0')
        self.name('v0.35.0')
        self.assertEqual(self.night(hub)[0], 0)
        hub.issues = [written(1, *newest.issue(release('v0.34.0'), 'abc123', {}))]  # another release's stays as it is
        self.assertEqual(self.night(hub)[0], 0)
        self.assertEqual(hub.writes, [])

    def test_an_issue_closed_before_the_release_is_named_is_not_opened_again(self):
        hub = FakeGitHub('v0.35.0', 'v0.34.0')
        self.night(hub)
        hub.issues[0]['state'] = 'closed'
        hub.issues[:0] = [written(n, 'Other', 'Other') for n in range(200, 100, -1)]  # it is on the second page now
        self.assertEqual(self.night(hub, changed={'a.md': 'text'})[0], 0)
        self.assertEqual(hub.writes, ['open'])

    def test_a_patch_release_does_not_hide_the_release_that_readers_see(self):
        hub = FakeGitHub('v0.35.1', 'v0.35.0', 'v0.34.0')
        self.assertEqual(self.night(hub)[0], 0)
        self.assertEqual(hub.writes, ['open'])
        self.assertIn('CamCraft v0.35.0 is out', hub.issues[0]['title'])

    def test_a_tag_without_a_published_release_waits(self):
        hub = FakeGitHub('v0.35.0', 'v0.34.0')
        hub.releases[0]['draft'] = True
        code, out, _ = self.night(hub)
        self.assertEqual((code, hub.writes), (0, []))
        self.assertIn('v0.35.0', out)

    def test_the_issue_says_that_the_user_guide_is_not_in_its_table(self):
        hub = FakeGitHub('v0.35.0')
        self.night(hub)
        self.assertIn('The user guide is not in this table', hub.issues[0]['body'])

    def test_a_refused_update_ends_with_githubs_message(self):
        hub = FakeGitHub('v0.35.0')
        self.night(hub)
        hub.refuse = 'HTTP 403: Resource not accessible by integration'
        code, _, err = self.night(hub, changed={'a.md': 'text'})
        self.assertEqual(code, 1)
        self.assertIn(hub.refuse, err)


if __name__ == '__main__':
    unittest.main()
