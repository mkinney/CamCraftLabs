# Provenance: tests of the word catalogs of the tool pages; our own code (CamCraftLabs#1676).
"""Each text of the pages has its entry in each language, and a text without one is named."""

from __future__ import annotations

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).parent))

import page_texts  # noqa: E402
from find_texts import html_texts, read, script_texts, sketch_phrases  # noqa: E402


class TheCatalogs(unittest.TestCase):
    def test_every_text_has_its_entry_in_every_language(self):
        for page in page_texts.PAGES:
            self.assertEqual(page_texts.check(page), [], page)

    def test_a_new_text_without_an_entry_fails_and_is_named(self):
        texts, counts, wrong = page_texts.split('moldability-web')
        new = {**texts, 'page': [*texts['page'], 'A new button']}
        with mock.patch.object(page_texts, 'split', return_value=(new, counts, wrong)):
            out = page_texts.check('moldability-web', 'de')
        self.assertEqual(out, ['moldability-web page/de: no entry for "A new button"'])

    def test_an_entry_that_no_text_uses_fails(self):
        texts, counts, wrong = page_texts.split('moldability-web')
        gone = next(x for x in texts['page'] if x not in page_texts.from_plugin())
        less = {**texts, 'page': [x for x in texts['page'] if x != gone]}
        with mock.patch.object(page_texts, 'split', return_value=(less, counts, wrong)):
            self.assertEqual(page_texts.check('moldability-web', 'de'), ['moldability-web page/de: no text of the page is "%s"' % gone])

    def test_what_the_site_adds_to_a_page_is_read_too(self):
        for page, name in (('machinability-web', 'Machinability'), ('moldability-web', 'Moldability')):
            texts = [x for rows in page_texts.split(page)[0].values() for x in rows]
            for want in ('All tools', 'Switch to light theme', 'Help', 'glossary', 'Open now:', 'Build commit: <1><2/></1>'):
                self.assertIn(want, texts, page)
            self.assertTrue([x for x in texts if x.startswith('The <1>%s plugin</1> for SolidCraft is released.' % name)], page)
            self.assertFalse({'nc-lint', 'nc2sc', 'GitHub', 'CamCraft Labs', 'SolidCraft'} & set(texts), 'names stay as they are')
        mold = page_texts.split('moldability-web')[0]['page']
        self.assertEqual([x for x in page_texts.heroes.mold_found() if x not in mold], [])
        self.assertIn('Your part', page_texts.split('machinability-web')[0]['page'])

    def test_a_wrong_entry_is_named(self):
        wrong = lambda english, entry, one=None, language='de': page_texts.wrong_entry(english, one, entry, language)  # noqa: E731
        self.assertEqual(wrong('Wall {wall} mm', 'Wand {wall} mm'), [])
        self.assertTrue(wrong('Wall {wall} mm', 'Wand {wand} mm'))
        self.assertTrue(wrong('Wall 0.5 mm', 'Wand 0.6 mm'))
        self.assertTrue(wrong('See the <1>notes</1>', 'Siehe die Hinweise'))
        self.assertEqual(wrong('{n} places', {'one': '{n} Stelle', 'other': '{n} Stellen'}, '{n} place'), [])
        self.assertTrue(wrong('{n} places', {'one': '{n} место', 'other': '{n} мест'}, '{n} place', 'ru'))

    def test_each_language_of_the_list_has_its_catalog_in_the_build(self):
        for page in page_texts.PAGES:
            tags = page_texts.languages(page)
            asked = re.findall(r'^  "?([\w-]+)"?: \(\) => fetch\("page-([\w-]+)\.json"', read(page_texts.CRATES / page / 'web/catalogs.js'), re.M)
            self.assertEqual(sorted(asked), sorted((x, x) for x in tags), page)
            with tempfile.TemporaryDirectory() as out:
                page_texts.build(page, Path(out))
                self.assertEqual(sorted(p.name for p in Path(out).iterdir()), sorted('page-%s.json' % x for x in tags))
                texts = {x for rows in page_texts.split(page)[0].values() for x in rows}
                for path in Path(out).iterdir():
                    self.assertEqual(set(json.loads(read(path))), texts, path.name)

    def test_the_files_are_tidy(self):
        for page in page_texts.PAGES:
            for name in page_texts.PAGES[page]['files']:
                for path in page_texts.folder(page, name).glob('*.json'):
                    lines = read(path).splitlines()
                    self.assertLess(len(lines), 400, path)
                    self.assertEqual(len(lines), len(json.loads(read(path))) + 2, '%s: run page_texts.py tidy' % path)


class TheFinder(unittest.TestCase):
    def test_a_page(self):
        page = ('<title>Mold it</title><h1 translate="no">moldability</h1>'
                '<p>Get\n <a href="#x">the plugin</a> with <code>npm</code>.</p>'
                '<label><input type="checkbox"> Rotary axis</label>'
                '<select data-code aria-label="Press"><option>None</option></select>'
                '<td><span data-t>Shot 1.5 to 30 g</span></td><a data-code="all" aria-label="Use">Use</a><img alt="A plate"><b>1</b>')
        self.assertEqual(html_texts(page), ['Mold it', 'Get <1>the plugin</1> with <2/>.', 'Rotary axis', 'Press', 'Shot {1} to {2} g', 'A plate'])

    def test_a_script(self):
        found, counted, around = script_texts(
            'say(t("Ready."));\nconst A = { a: mark("It is \\"so\\"") };\ntn(n, "{n} place", "{n} places");\n// t("no text")\n')
        self.assertEqual((found, counted, around), (['Ready.', 'It is "so"'], {'{n} places': '{n} place'}, []))

    def test_a_call_after_a_spread_counts_and_a_method_does_not(self):
        self.assertEqual(script_texts('p.append(...rich("See <1/>", [x]), t("Fix:"));\ne.t("no text");')[0], ['See <1/>', 'Fix:'])
        self.assertEqual(script_texts('p.append(...rich(`See ${x}`));')[2], ['p.append(...rich(`See ${x}`));'])

    def test_a_script_that_goes_around_the_catalog(self):
        for line in ('e.textContent = "Ready.";', 'e.textContent = `${n} places`;', 'e.setAttribute("aria-label", "Close");', 'say(t(`${n} places`));'):
            self.assertEqual(script_texts(line)[2], [line], line)
        self.assertEqual(script_texts('e.textContent = `${n} (${m})`;')[2], [])

    def test_a_sketch(self):
        sketch = ('<svg xmlns="http://www.w3.org/2000/svg"><text x="10" y="20">draft</text><text x="10" y="34">angle</text>'
                  '<text x="10" y="90">wall</text><text x="80" y="95">1.5</text></svg>')
        self.assertEqual(sketch_phrases(sketch), ['draft angle', 'wall'])
        with self.assertRaisesRegex(ValueError, 'words in <desc>'):
            sketch_phrases(sketch.replace('<text', '<desc>A wall.</desc><text', 1))


if __name__ == '__main__':
    unittest.main()
