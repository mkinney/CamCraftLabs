# Provenance: tests of tools/docs-i18n/newest.py, the nightly notice of a new CamCraft release
# (CamCraftLabs#1610). No network: the release, the count and the issues are made here. Our own fixtures.
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(os.path.dirname(os.path.abspath(__file__))).parent
sys.path.insert(0, str(TOOLS))
import newest  # noqa: E402

COMMIT = 'd4955b89a2f8b5ecc31e62334bdf916aa33375c5'


def release(tag='v0.35.0'):
    return {'tag_name': tag, 'published_at': '2026-12-31T03:38:52Z'}


def written(number, title, body, login=newest.BOT):
    return {'number': number, 'title': title, 'body': body, 'user': {'login': login}}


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
        closed = written(7, title, body)
        closed['state'] = 'closed'  # the API lists open issues only; a closed one is not in the list at all
        other = [written(8, title, body, login='mkinney')]
        number, _, _ = newest.plan(release(), 'abc123', per_lang, other)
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


if __name__ == '__main__':
    unittest.main()
