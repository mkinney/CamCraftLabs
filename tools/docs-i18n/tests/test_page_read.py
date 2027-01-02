# Provenance: tests of the command that marks a page that a native speaker has read (CamCraftLabs#1718); our own text.
import contextlib
import io
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline  # noqa: E402  (its folder is on the path now; it adds the folder of the tool)
import docs_i18n  # noqa: E402
import page_read  # noqa: E402
from additions import BANNER, FOOTER  # noqa: E402
from memory import Memory, key  # noqa: E402
from projects import CAMCRAFT  # noqa: E402

PAGE = '+++\ntitle = "Stock"\ndescription = "All about stock."\n+++\n\nPlace the stock.\n\nTurn the spindle on.\n'
OTHER = '+++\ntitle = "Spindle"\n+++\n\nTurn the spindle on.\n\nTurn it off.\n'
WORDS = {'Stock': 'Aihio', 'All about stock.': 'Kaikki aihiosta.', 'Place the stock.': 'Aseta aihio.',
         'Turn the spindle on.': 'Käynnistä kara.', 'Spindle': 'Kara', 'Turn it off.': 'Pysäytä se.',
         CAMCRAFT.notice: 'Konekäännös, ei tarkistettu.', BANNER: '**Kesken.** <{{url}}>.',
         FOOTER: '[käännös]({{translation}}) [teksti]({{content}})'}
MEMORY = 'pilot/docs-full/memory'


class PageRead(test_pipeline.Pipeline):
    """A CamCraft repository (`repo`) and a Labs one (`labs`), where the page was built and then read."""

    def setUp(self):
        super().setUp()
        self.english = self.repo
        self.labs = os.path.join(self.tmp.name, 'labs')
        self.put('site/content/guide/_index.md', PAGE)
        self.put('site/content/spindle.md', OTHER)
        self.commit()
        memory = self.memory()
        for source, text in WORDS.items():
            memory.put('guide--_index', source, text, 'machine', '2026-12-23', [])
        memory.save([])
        self.build()
        self.in_labs('init', '-q')
        self.version = self.save_labs()

    def memory(self):
        return Memory(os.path.join(self.labs, MEMORY), 'fi')

    def in_labs(self, *args):
        self.repo, english = self.labs, self.repo
        try:
            self.git(*args)
        finally:
            self.repo = english

    def save_labs(self):
        self.in_labs('add', '-A')
        self.in_labs('commit', '-q', '-m', 'x')
        return page_read.git(self.labs, 'rev-parse', 'HEAD').decode().strip()

    def build(self, *more, out='pilot/docs-full/fi/site'):
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(docs_i18n.main([
                'build', '--repo', self.english, '--ref', 'HEAD', '--path', 'site/content', '--lang', 'fi', '--memory',
                os.path.join(self.labs, MEMORY), '--out', os.path.join(self.labs, out), *more]), 0)

    def built_page(self, name='guide/_index.md', out='pilot/docs-full/fi/site'):
        with open(os.path.join(self.labs, out, 'fi', name), encoding='utf-8') as fh:
            return fh.read()

    def read(self, *more, address='docs/guide/fi/site/guide/'):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = page_read.main([address, '--version', self.version, '--issue', '7', '--date', '2027-01-02',
                                   '--repo', self.english, '--labs', self.labs, *more])
        return code, out.getvalue()

    def reviewed(self):
        return {r['source'] for r in self.memory().records.values() if r['reviewed'] == 'yes'}

    def correct(self, source, text):
        memory = self.memory()
        memory.records[key(source)]['text'] = text
        memory.save([])
        self.build()

    def test_unchanged_segments_are_marked_with_the_day_and_the_page_loses_its_notice(self):
        self.assertIn('Konekäännös', self.built_page())
        code, out = self.read()
        self.assertEqual(code, 0, out)
        self.assertIn('guide/_index.md (fi): 3 segments; 3 marked as reviewed, 0 reviewed before, 0 changed since', out)
        self.assertEqual(self.reviewed(), {'Stock', 'Place the stock.', 'Turn the spindle on.'})
        r = self.memory().get('Place the stock.')
        self.assertEqual((r['text'], r['date'], r['model']), ('Aseta aihio.', '2027-01-02', 'machine, page read CamCraftLabs#7'))
        self.build()
        self.assertNotIn('Konekäännös', self.built_page())

    def test_a_description_that_the_page_does_not_show_is_named_and_not_marked(self):
        self.assertIn('not shown  %s  Kaikki aihiosta.' % key('All about stock.'), self.read()[1])
        self.assertNotIn('All about stock.', self.reviewed())

    def test_a_translation_that_changed_since_is_named_and_not_marked(self):
        self.correct('Place the stock.', 'Aseta aihio pöydälle.')
        code, out = self.read()
        self.assertEqual(code, 0, out)
        self.assertIn('2 marked as reviewed, 0 reviewed before, 1 changed since', out)
        self.assertIn('changed    %s  Aseta aihio pöydälle.' % key('Place the stock.'), out)
        self.assertEqual(self.reviewed(), {'Stock', 'Turn the spindle on.'})
        self.build()
        self.assertIn('Konekäännös', self.built_page())

    def test_a_segment_whose_english_text_changed_is_not_marked(self):
        self.put('site/content/guide/_index.md', PAGE.replace('Place the stock.', 'Clamp the stock.'))
        self.commit()
        memory = self.memory()
        memory.put('guide--_index', 'Clamp the stock.', 'Aseta aihio.', 'machine', '2027-01-03', [])  # even with the same words
        memory.save([])
        self.build()
        code, out = self.read()
        self.assertEqual(code, 0, out)
        self.assertIn('English    %s  Clamp the stock.' % key('Clamp the stock.'), out)
        self.assertEqual(self.reviewed(), {'Stock', 'Turn the spindle on.'})

    def test_a_sentence_of_another_page_that_came_onto_the_page_since_is_not_marked(self):
        # `Turn it off.` had its record at the version that was read, but on the page spindle: the reader did not see it here
        self.put('site/content/guide/_index.md', PAGE + '\nTurn it off.\n')
        self.commit()
        self.build()
        code, out = self.read()
        self.assertEqual(code, 0, out)
        self.assertIn('4 segments; 3 marked as reviewed, 0 reviewed before, 0 changed since, 1 with a new English text', out)
        self.assertIn('English    %s  Turn it off.' % key('Turn it off.'), out)
        self.assertEqual(self.reviewed(), {'Stock', 'Place the stock.', 'Turn the spindle on.'})
        self.build()
        self.assertIn('Konekäännös', self.built_page())

    def test_a_description_that_nobody_read_keeps_the_notice_in_the_pages_for_the_project(self):
        self.read()
        self.build()
        self.build('--target', 'project', out='project')
        self.assertNotIn('Konekäännös', self.built_page())  # the Labs page does not show the description
        self.assertIn('Konekäännös', self.built_page(out='project'))

    def test_english_text_that_changes_after_the_reading_brings_the_notice_back(self):
        self.read()
        self.put('site/content/guide/_index.md', PAGE.replace('Place the stock.', 'Clamp the stock.'))
        self.commit()
        memory = self.memory()
        memory.put('guide--_index', 'Clamp the stock.', 'Kiinnitä aihio.', 'machine', '2027-01-03', [])
        memory.save([])
        self.build()
        self.assertIn('Konekäännös', self.built_page())

    def test_a_shared_segment_is_marked_once_for_both_pages(self):
        self.read()
        self.build()
        self.assertIn('Konekäännös', self.built_page('spindle.md'))  # its other segments are not read yet
        self.version = self.save_labs()
        code, out = self.read(address='docs/guide/fi/site/spindle/')
        self.assertEqual(code, 0, out)
        self.assertIn('3 segments; 2 marked as reviewed, 1 reviewed before', out)
        self.build()
        self.assertNotIn('Konekäännös', self.built_page('spindle.md'))

    def test_a_dry_run_and_a_wrong_address_store_nothing(self):
        self.assertIn('3 marked as reviewed (dry run, nothing stored)', self.read('--dry-run')[1])
        for address in ('docs/guide/fi/site/other/', 'docs/guide/', 'docs/guide/fi/site/../x/'):
            self.assertEqual(self.read(address=address)[0], 2, address)
        self.assertEqual(self.reviewed(), set())


class Addresses(unittest.TestCase):
    def test_each_kind_of_address(self):
        for address, pages, memory, below in (
                ('docs/guide/fi/site/', 'pilot/docs-full/fi/site/fi', 'pilot/docs-full/memory', ''),
                ('docs/guide/nb/user-guide/themes/', 'pilot/docs-full/nb/user-guide/no', 'pilot/docs-full/memory', 'themes'),
                ('docs/camcraft/de/themes/', 'pilot/docs-i18n/pages/de', 'pilot/docs-i18n/memory', 'themes'),
                ('docs/solidcraft/fr/guide/parameters/', 'pilot/scbook/fr', 'pilot/scbook/memory', 'guide/parameters')):
            p = page_read.place(address)
            self.assertEqual((p.pages, p.memory, p.below), (pages, memory, below))


if __name__ == '__main__':
    unittest.main()
