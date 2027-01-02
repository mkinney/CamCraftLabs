# Provenance: tests of the translation jobs of the text catalogs (CamCraftLabs#1106); our own.
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import catalog_jobs as c  # noqa: E402

TEXTS = [{'id': 'wall.what', 'english': 'face {face} is {t} mm thick'},
         {'id': 'wall.limit', 'english': '{t} mm or more at 45 deg'}]


class Checks(unittest.TestCase):
    def test_a_good_text_passes(self):
        self.assertEqual(c.errors('face {face} is {t} mm thick', 'Fläche {face} ist {t} mm dick'), [])
        self.assertEqual(c.errors('{t} mm at 45 deg', '{t} mm bei 45°'), [])

    def test_each_fault_is_refused(self):
        en = 'MACH-FINISH: {t} mm or R0.5, {t} x 3 at -5 °C, type `no costly`'
        self.assertEqual(c.errors(en, en), [])
        for a, b in [('{t} mm', '{t} cm'), ('{t} mm', '{T} mm'), ('R0.5', 'R0,5'), ('R0.5', 'R0.6'), ('-5', '5'),
                     ('°C', '°F'), ('`no costly`', '`nicht teuer`'), ('FINISH', 'FERTIG'), ('type', 'type\n'),
                     ('{t} x 3', '3'), ('type', '<b>type</b>')]:
            with self.subTest(a=a, b=b):
                self.assertTrue(c.errors(en, en.replace(a, b, 1)))
        self.assertTrue(c.errors('a', ' '))

    def test_a_text_names_a_button_by_its_english_label(self):
        names = c.labels({'button.rate': 'Check part', 'entry.settings.title': 'Settings', 'ribbon.rate': 'Rate',
                          'status.first': 'Press Check part first'})
        self.assertEqual(names, ['Check part', 'Settings'])
        en = 'Press Check part first'
        self.assertEqual(c.label_errors('status.first', en, 'Trykk på Check part først', names), [])
        self.assertTrue(c.label_errors('status.first', en, 'Trykk på Kontroller del først', names))
        self.assertEqual(c.label_errors('button.rate', 'Check part', 'Kontroller del', names), [])
        self.assertEqual(c.label_errors('page.settings', 'Settings', 'Innstillinger', names), [])


class Rounds(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        (self.dir / 'texts.json').write_text(json.dumps(TEXTS), encoding='utf-8')

    def run_tool(self, command, jobs, *more):
        out = io.StringIO()
        with redirect_stdout(out):
            code = c.main([command, '--texts', str(self.dir / 'texts.json'), '--crate', 'machinability', '--lang', 'de',
                           '--jobs', str(self.dir / jobs), '--locales', str(self.dir / 'locales'), *more])
        return code, out.getvalue()

    def answer(self, jobs, rows):
        (self.dir / jobs / 'de' / '01.answer.json').write_text(json.dumps(rows), encoding='utf-8')

    def locale(self):
        return self.dir / 'locales' / 'de' / 's_to_z.json'

    def test_a_refused_text_is_open_again_and_a_reviewed_one_is_never_replaced(self):
        self.assertEqual(self.run_tool('jobs', 'a')[0], 0)
        self.answer('a', {'wall.what': 'Fläche {face} ist {t} mm dick', 'wall.limit': '{t} cm oder mehr bei 45°'})
        code, out = self.run_tool('take', 'a')
        self.assertEqual(code, 1)
        self.assertIn('REFUSED wall.limit', out)
        self.run_tool('jobs', 'b')
        job = json.loads((self.dir / 'b' / 'de' / '01.json').read_text(encoding='utf-8'))
        self.assertEqual([t['id'] for t in job['texts']], ['wall.limit'])
        self.answer('b', {'wall.limit': '{t} mm oder mehr bei 45°'})
        self.assertEqual(self.run_tool('take', 'b')[0], 0)

        saved = json.loads(self.locale().read_text(encoding='utf-8'))
        self.assertIn('Not reviewed by a native speaker', saved['_note'])
        saved['_reviewed'] = ['wall.what']
        self.locale().write_text(json.dumps(saved), encoding='utf-8')
        again = self.dir / 'again.json'
        again.write_text(json.dumps({'wall.what': 'x', 'wall.limit': 'x'}), encoding='utf-8')
        self.run_tool('jobs', 'c', '--again', str(again))
        job = json.loads((self.dir / 'c' / 'de' / '01.json').read_text(encoding='utf-8'))
        self.assertEqual([t['id'] for t in job['texts']], ['wall.limit'])
        self.answer('c', {'wall.what': 'Wand {face}: {t} mm', 'wall.limit': 'mindestens {t} mm bei 45°'})
        code, out = self.run_tool('take', 'c')
        self.assertIn('REFUSED wall.what: reviewed', out)
        saved = json.loads(self.locale().read_text(encoding='utf-8'))
        self.assertEqual(saved['wall.what'], 'Fläche {face} ist {t} mm dick')
        self.assertEqual(saved['wall.limit'], 'mindestens {t} mm bei 45°')
        self.assertEqual(saved['_reviewed'], ['wall.what'])

    def test_a_reviewed_file_keeps_its_note_while_no_text_changed(self):
        # CamCraftLabs#1690: a file written again with the same texts keeps its review mark;
        # a changed text carries the "Not reviewed" note again.
        self.assertEqual(self.run_tool('jobs', 'a')[0], 0)
        self.answer('a', {'wall.what': 'Fläche {face} ist {t} mm dick', 'wall.limit': '{t} mm oder mehr bei 45°'})
        self.assertEqual(self.run_tool('take', 'a')[0], 0)
        saved = json.loads(self.locale().read_text(encoding='utf-8'))
        self.assertIn('Not reviewed by a native speaker', saved['_note'])
        # A native speaker reviews the file: the note says so.
        saved['_note'] = 'Reviewed by a native speaker.'
        self.locale().write_text(json.dumps(saved), encoding='utf-8')
        # The same texts again: the file keeps its note.
        self.assertEqual(self.run_tool('jobs', 'b')[0], 0)
        self.answer('b', {'wall.what': 'Fläche {face} ist {t} mm dick', 'wall.limit': '{t} mm oder mehr bei 45°'})
        self.assertEqual(self.run_tool('take', 'b')[0], 0)
        saved = json.loads(self.locale().read_text(encoding='utf-8'))
        self.assertEqual(saved['_note'], 'Reviewed by a native speaker.')
        # A changed text: the mark goes.
        self.assertEqual(self.run_tool('jobs', 'c')[0], 0)
        self.answer('c', {'wall.what': 'Fläche {face} ist {t} mm dick', 'wall.limit': 'mindestens {t} mm bei 45°'})
        self.assertEqual(self.run_tool('take', 'c')[0], 0)
        saved = json.loads(self.locale().read_text(encoding='utf-8'))
        self.assertIn('Not reviewed by a native speaker', saved['_note'])
        self.assertEqual(saved['wall.limit'], 'mindestens {t} mm bei 45°')

    def test_an_answer_with_another_shape_stops(self):
        self.run_tool('jobs', 'a')
        self.answer('a', [{'id': 'wall.what', 'text': 'x'}])
        with self.assertRaises(SystemExit):
            self.run_tool('take', 'a')


class Forms(unittest.TestCase):
    """A language whose counts need them holds x.few and x.many of every counted pair (CamCraftLabs#1106)."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        texts = [{'id': 'places.one', 'english': '{n} place'},
                 {'id': 'places.other', 'english': '{n} places'},
                 {'id': 'wall.what', 'english': 'face {face} is {t} mm thick'}]
        (self.dir / 'texts.json').write_text(json.dumps(texts), encoding='utf-8')

    def run_tool(self, command, jobs, *more):
        out = io.StringIO()
        with redirect_stdout(out):
            code = c.main([command, '--texts', str(self.dir / 'texts.json'), '--crate', 'machinability', '--lang', 'ru',
                           '--jobs', str(self.dir / jobs), '--locales', str(self.dir / 'locales'), *more])
        return code, out.getvalue()

    def test_the_forms_of_every_pair_are_listed_once(self):
        texts = {t['id']: t['english'] for t in json.loads((self.dir / 'texts.json').read_text(encoding='utf-8'))}
        self.assertEqual(c.derived_ids(texts, 'ru'), ['places.few', 'places.many'])
        self.assertEqual(c.derived_ids(texts, 'de'), [])

    def test_a_ru_run_jobs_takes_and_checks_the_forms(self):
        self.assertEqual(self.run_tool('jobs', 'a')[0], 0)
        job = json.loads((self.dir / 'a' / 'ru' / '01.json').read_text(encoding='utf-8'))
        self.assertEqual(sorted(t['id'] for t in job['texts']),
                         ['places.few', 'places.many', 'places.one', 'places.other', 'wall.what'])
        rows = {'places.one': '{n} место', 'places.other': '{n} мест', 'places.few': '{n} места',
                'places.many': '{n} мест', 'wall.what': 'Грань {face} толщиной {t} mm'}
        (self.dir / 'a' / 'ru' / '01.answer.json').write_text(json.dumps(rows), encoding='utf-8')
        code, out = self.run_tool('take', 'a')
        self.assertEqual(code, 0, out)
        saved = json.loads((self.dir / 'locales' / 'ru' / 'g_to_r.json').read_text(encoding='utf-8'))
        self.assertEqual(saved['places.few'], '{n} места')
        self.assertEqual(saved['places.many'], '{n} мест')
        self.assertEqual(self.run_tool('check', 'a')[0], 0)
        saved.pop('places.many')
        (self.dir / 'locales' / 'ru' / 'g_to_r.json').write_text(json.dumps(saved), encoding='utf-8')
        code, out = self.run_tool('check', 'a')
        self.assertEqual(code, 1)
        self.assertIn('MISSING places.many', out)


class Repository(unittest.TestCase):
    def test_a_job_says_where_a_text_is_shown(self):
        notes = c.places('machinability')
        self.assertIn('Counterbores', notes['cbore.at'])
        self.assertIn('Counterbores', notes['cbore.shallow.why'])
        texts = {'machinability.rule.MACH-FINISH.title': 'Fine finish'}
        self.assertIn('"Fine finish"', c.where('machinability.rule.MACH-FINISH.why', texts, notes))

    def test_every_locale_file_is_where_the_tool_writes_it(self):
        for crate in ('machinability', 'machinability-plugin'):
            for folder in sorted((c.ROOT / 'crates' / crate / 'locales').iterdir()):
                files = c.read(folder)
                self.assertTrue(files, folder)
                self.assertTrue(c.word_list(folder.name), 'words/%s.json' % folder.name)
                for name, rows in files.items():
                    ids = [i for i in rows if not i.startswith('_')]
                    self.assertEqual({c.part(i) for i in ids}, {name})
                    self.assertEqual(ids, sorted(ids))
                    self.assertLess(len(rows) + 2, 400, 'files stay under 400 lines')


if __name__ == '__main__':
    unittest.main()
