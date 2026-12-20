# Provenance: tests of what the build adds to a page: the work-in-progress banner, the "Suggest a change" footer, the index and the two targets; our own text (CamCraftLabs#768).
import os
import re
import sys
import tempfile
import unittest
from urllib.parse import parse_qs, urlsplit

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..'))
import build  # noqa: E402
from additions import BANNER, FOOTER, Additions, texts  # noqa: E402
from memory import Memory  # noqa: E402
from projects import CAMCRAFT, SOLIDCRAFT  # noqa: E402

ROOT = os.path.join(HERE, '..', '..', '..')
COMMIT = '1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98'
PAGE = '# Open a part\n\nClick **Open** and wait.\n\n- one part\n'
WORDS = {BANNER: '**In Arbeit.** Nur eine Vorschau. Die echte Dokumentation: <{{url}}>.',
         FOOTER: '**Änderung vorschlagen:** [Übersetzung]({{translation}}) oder [englischer Text]({{content}}).',
         CAMCRAFT.notice: 'Maschinell übersetzt.', SOLIDCRAFT.notice: 'Pilot, Original: <{{url}}>.',
         'Open a part': 'Ein Teil öffnen', 'Click **Open** and wait.': 'Auf **Open** klicken und warten.',
         'one part': 'ein Teil'}
UI = {'Open': 'Öffnen'}


class Additional(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.out = tmp.name
        self.memory = Memory(os.path.join(tmp.name, 'memory'), 'de')
        for source, text in WORDS.items():
            self.memory.put('a', source, text, 'test', '2026-12-19', [])

    def adds(self, target='labs', project=CAMCRAFT, layout='folder'):
        return Additions(project, target, 'docs/user-guide', COMMIT, 'de', layout, self.memory)

    def built(self, adds, text=PAGE):
        return build.translate_page(text, self.memory, UI, adds.layout, set(), 'guide/a b.md', adds)[0]

    def write(self, adds, page):
        name = os.path.join(self.out, build.target_path('guide/a b.md', 'de', adds.layout))
        os.makedirs(os.path.dirname(name), exist_ok=True)
        with open(name, 'w', encoding='utf-8') as fh:
            fh.write(page)

    def errors(self, adds, page, text=PAGE):
        self.write(adds, page)
        return build.check_pages({'guide/a b.md': text}, self.out, 'de', adds.layout, self.memory, UI, adds)

    def test_banner_is_first_in_both_languages_with_the_official_page(self):
        page = self.built(self.adds())
        url = 'https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/guide/a%20b.md'
        self.assertTrue(page.startswith('> **In Arbeit.** Nur eine Vorschau. Die echte Dokumentation: <%s>.\n>\n'
                                        '> **Work in progress.** ' % url), page)
        self.assertIn('official documentation. For the real docs, go to <%s>.\n\n' % url, page)

    def test_banner_comes_after_the_front_matter(self):
        text = '+++\ntitle = "Open a part"\n+++\n\nClick **Open** and wait.\n'
        for layout in ('folder', 'suffix'):
            adds = self.adds(layout=layout)
            page = self.built(adds, text)
            self.assertTrue(page.startswith('+++\ntitle = "Ein Teil öffnen"\n+++\n\n> **In Arbeit.**'), page)
            build.write_index(self.out, {'guide/a b.md': text}, [adds])
            self.assertEqual(self.errors(adds, page, text), [])

    def test_labs_links_open_the_form_with_its_fields_filled_in(self):
        with open(os.path.join(ROOT, '.github', 'ISSUE_TEMPLATE', 'docs-feedback.yml'), encoding='utf-8') as fh:
            form = fh.read()
        self.assertIn('labels: ["docs-feedback", "documentation"]', form)
        ids = set(re.findall(r'(?m)^    id: (\w+)$', form))
        for link, what in zip(self.adds().links('guide/a (b).md'), ('translation', 'English text')):
            self.assertNotRegex(link, r'[ ()]')  # it would end the Markdown link
            self.assertTrue(link.startswith('https://github.com/mkinney/CamCraftLabs/issues/new?'))
            got = {k: v[0] for k, v in parse_qs(urlsplit(link).query).items()}
            self.assertEqual(got.pop('template'), 'docs-feedback.yml')
            self.assertIn('guide/a (b).md (de)', got.pop('title'))
            self.assertEqual(got, {'what': what, 'page': 'camcraft: docs/user-guide/guide/a (b).md', 'language': 'de',
                                   'commit': COMMIT})
            self.assertLessEqual(set(got), ids)

    def test_project_target_edits_the_files_and_has_no_banner(self):
        adds = self.adds('project')
        page = self.built(adds)
        edit = 'https://github.com/NeoTech/Camcraft/edit/main/docs/user-guide/'
        self.assertTrue(page.startswith('# Ein Teil öffnen\n\n> Maschinell übersetzt.\n\n'), page)
        self.assertTrue(page.endswith('[Übersetzung](%sde/guide/a%%20b.md) oder [englischer Text](%sguide/a%%20b.md).\n'
                                      % (edit, edit)), page)
        self.assertNotIn('CamCraftLabs', page)
        self.assertEqual(self.errors(adds, page), [])
        self.assertNotIn(BANNER, texts(CAMCRAFT, 'project'))

    def test_check_finds_each_lost_part(self):
        for project in (CAMCRAFT, SOLIDCRAFT):
            adds = self.adds(project=project)
            page = self.built(adds)
            build.write_index(self.out, {'guide/a b.md': PAGE}, [adds])
            self.assertEqual(self.errors(adds, page), [])
            for part, message in ((adds.banner('guide/a b.md'), 'work-in-progress banner'),
                                  (adds.footer('guide/a b.md'), '"Suggest a change" footer'),
                                  (adds.notice('guide/a b.md'), 'translation notice')):
                found = self.errors(adds, page.replace(part, '', 1))
                self.assertEqual(len(found), 1, found)
                self.assertIn(message, found[0])
            moved = page.removeprefix(adds.banner('guide/a b.md')) + '\n' + adds.banner('guide/a b.md')
            self.assertIn('does not start with its work-in-progress banner', self.errors(adds, moved)[0])
            self.assertIn('footer is missing', self.errors(adds, page.replace(COMMIT, '0' * 40))[0])

    def test_index_has_the_banner_and_a_link_to_each_page(self):
        adds = self.adds()
        page = self.built(adds)
        self.assertEqual(self.errors(adds, page), ['index.md: the index is not there'])
        build.write_index(self.out, {'guide/a b.md': PAGE}, [adds])
        name = os.path.join(self.out, 'index.md')
        with open(name, encoding='utf-8') as fh:
            index = fh.read()
        self.assertTrue(index.startswith('> **In Arbeit.**'))
        self.assertIn('\n>\n> **Work in progress.**', index)
        self.assertIn('- [Ein Teil öffnen](de/guide/a%20b.md)\n', index)
        for old, message in (('**In Arbeit.**', 'banner in de and English'), ('a%20b.md)', 'no link to de/guide/a b.md')):
            with open(name, 'w', encoding='utf-8') as fh:
                fh.write(index.replace(old, 'x'))
            self.assertIn(message, '\n'.join(self.errors(adds, page)))

    def test_a_translated_word_that_is_an_english_label_stays(self):
        # the English **design** is no label; the German word is spelled like the label **Design**
        self.memory.put('a', 'A **design** has parts.', 'Ein **Design** hat Teile.', 'test', '2026-12-19', [])
        page = build.translate_page('A **design** has parts.\n', self.memory, {'Design': 'Konstruktion'}, 'folder', set(),
                                    'a.md', self.adds())[0]
        self.assertIn('Ein **Design** hat Teile.', page)

    def test_a_missing_translation_of_an_addition_is_counted(self):
        self.assertEqual(self.adds().missing(), 0)
        del self.memory.records[next(h for h, r in self.memory.records.items() if r['source'] == BANNER)]
        self.assertEqual(self.adds().missing(), 1)
        self.assertEqual(self.adds('project').missing(), 0)


if __name__ == '__main__':
    unittest.main()
