# Provenance: tests of the project profiles (CamCraft, SolidCraft): notice with the page link, SolidCraft's label catalogue, chosen pages, glossary rows of another project; our own text (CamCraftLabs#768).
import contextlib
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import checks  # noqa: E402
import docs_i18n  # noqa: E402
from glossary import Glossary  # noqa: E402
from projects import CAMCRAFT, SOLIDCRAFT, solidcraft_catalogue, solidcraft_labels  # noqa: E402

TERMS = ('rank\tterm\trisk\tdomain\tmeaning\tprojects\tcamcraft_strings\tsolidcraft_strings\ttotal_strings\tscore\texample\n'
         '1\tsketch\thigh\tcad\ta 2D drawing\ts\t0\t1\t1\t1\tx\n')
HEAD = 'rank\tterm\tmeaning\tlanguage\tnative_term\tsource\tconfidence\tnote\n'
EN = {'Sketch': 'Sketch', 'ui.new_sketch': 'New Sketch', 'legacy.new_sketch': 'New Sketch', 'Extrude': 'Extrude'}
DE = {'Sketch': 'Skizze', 'legacy.new_sketch': 'Neue Skizze'}
PAGE = '# Draw a sketch\n\nClick **New Sketch** and draw a sketch, see [below](#draw-a-sketch).\n'
OTHER = '# Other\n\nNot in the pilot.\n'
NOTICE_DE = 'Inoffizielle Pilotübersetzung. Maßgeblich ist das englische Original: <⟦1⟧>.'
GERMAN = {'Draw a sketch': 'Eine Skizze zeichnen',
          'Click ⟦1⟧ and draw a sketch, see [below]⟦2⟧.': 'Klicken Sie auf ⟦1⟧ und zeichnen Sie eine Skizze, siehe '
                                                         '[unten]⟦2⟧.'}


class Labels(unittest.TestCase):
    def test_missing_id_borrows_a_translated_id_with_the_same_text(self):
        shown = solidcraft_labels(EN, DE)
        self.assertEqual(shown['New Sketch'], 'Neue Skizze')
        self.assertEqual(shown['Sketch'], 'Skizze')
        self.assertEqual(shown['Extrude'], 'Extrude')  # untranslated: the app shows English

    def test_id_that_is_its_own_text_wins(self):
        en = {'a.b': 'Face', 'Face': 'Face'}
        self.assertEqual(solidcraft_labels(en, {'a.b': 'Seite', 'Face': 'Fläche'})['Face'], 'Fläche')
        self.assertEqual(solidcraft_labels(en, {'a.b': 'Seite'})['Face'], 'Seite')

    def test_last_translated_id_wins_but_not_one_that_is_read_by_id_only(self):
        en = {'cmd.fillet': 'Fillet', 'ui.fillet': 'Fillet', 'ui.weld.fillet': 'Fillet', 'ui.z': 'Fillet'}
        de = {'cmd.fillet': 'Rundung', 'ui.fillet': 'Verrundung', 'ui.weld.fillet': 'Kehlnaht'}
        self.assertEqual(solidcraft_labels(en, de)['Fillet'], 'Verrundung')

    def test_the_id_that_the_book_means_wins(self):
        en = {'prefs.wheel_on_hover': 'On hover', 'window_options.on_hover': 'On hover'}
        de = {'prefs.wheel_on_hover': 'Bei Mauszeiger darüber', 'window_options.on_hover': 'Bei Mauszeigerkontakt'}
        self.assertEqual(solidcraft_labels(en, de)['On hover'], 'Bei Mauszeiger darüber')
        del de['prefs.wheel_on_hover']  # not translated: the app borrows the other one
        self.assertEqual(solidcraft_labels(en, de)['On hover'], 'Bei Mauszeigerkontakt')

    def test_pending_and_shared_messages_are_part_of_the_catalogue(self):
        pending = [json.dumps({'en': {'p.group': 'New Group'}, 'de': {'p.group': 'Neue Gruppe', 'Sketch': 'x'}}),
                   json.dumps({'fr': {'p.group': 'Nouveau groupe'}})]
        de = solidcraft_catalogue('de', json.dumps(DE), pending, json.dumps({'kit.close': 'Schließen'}))
        self.assertEqual(de, dict(DE, **{'p.group': 'Neue Gruppe', 'kit.close': 'Schließen'}))
        self.assertEqual(solidcraft_catalogue('it', None, pending, None), {})
        for bad in ('[]', '{"de": {"a": 1}}', '{'):
            with self.assertRaises(ValueError):
                solidcraft_catalogue('de', None, [bad], None)

    def test_key_names_and_pieces_of_a_sentence_are_not_labels(self):
        en = {'ui.number_pad_enter': 'Enter', 'prefs.shift': 'Shift', 'cmd.sheet_tab': 'Tab', 'dialog.fallback': 'joints',
              'a': 'Joints'}
        self.assertEqual(solidcraft_labels(en, {'ui.number_pad_enter': '确定', 'prefs.shift': 'Umschalt',
                                                'cmd.sheet_tab': '凸片',  # the sheet metal command, not the key
                                                'dialog.fallback': '关节', 'a': '关节'}), {'Joints': '关节'})

    def test_duplicate_catalogue_keys_are_refused(self):
        duplicates = [
            ('{"a":"first","a":"last"}', [], None),
            (None, ['{"de":{"a":"first","a":"last"}}'], None),
            (None, ['{"de":{},"de":{"a":"last"}}'], None),
            (None, [], '{"a":"first","\\u0061":"last"}'),
        ]
        for main, pending, shared in duplicates:
            with self.subTest(main=main, pending=pending, shared=shared):
                with self.assertRaisesRegex(ValueError, 'duplicate key'):
                    solidcraft_catalogue('de', main, pending, shared)
        self.assertEqual(solidcraft_catalogue(
            'de', '{"a":"first"}', ['{"de":{"a":"fallback","b":"second"}}'], None),
            {'a': 'first', 'b': 'second'})

    def test_no_catalogue_and_bad_catalogue(self):
        self.assertEqual(solidcraft_labels(EN, {})['New Sketch'], 'New Sketch')
        with self.assertRaises(ValueError):
            solidcraft_catalogue('en', '{"a": 1}', [], None)

    def test_address_in_code_before_chinese_text_is_the_same_link(self):
        english = 'Open `http://localhost:8080/`. On another machine, see <https://example.com/cad/>.\n'
        chinese = '打开 `http://localhost:8080/`。在另一台机器上，见 <https://example.com/cad/>。\n'
        self.assertEqual(checks.page_errors(english, chinese), [])
        self.assertTrue(checks.page_errors(english, chinese.replace('8080', '8081')))

    def test_bare_address_ends_at_chinese_or_korean_text(self):
        self.assertEqual(checks.page_errors('See https://example.com/cad/ now.\n', '见https://example.com/cad/。\n'), [])
        self.assertEqual(checks.page_errors('See https://example.com/cad/ now.\n', 'https://example.com/cad/를\n'), [])

    def test_changed_address_with_other_letters_is_found(self):
        for form in ('See <%s>.\n', 'See %s now.\n', 'See [this](%s).\n'):
            source = form % 'https://example.com/über'
            self.assertEqual(checks.page_errors(source, source), [])
            found = checks.page_errors(source, form % 'https://example.com/élan')
            self.assertTrue(any(e.startswith('links: ') for e in found), (form, found))
        self.assertTrue(checks.page_errors('See <https://example.com/图>.\n', 'See <https://example.com/表>.\n'))

    def test_notice_link_is_the_page_on_the_book_site(self):
        self.assertTrue(SOLIDCRAFT.official('docs/book/src', 'guide/parameters.md').endswith(
            'docs.solidcraft.io/guide/parameters.html'))

    def test_the_generated_page_of_the_book_is_declared(self):
        # CamCraftLabs#1585: SolidCraft generates reference/commands.md at build time and gitignores it;
        # the translated book leaves it out, and no other project has a generated page.
        self.assertEqual(SOLIDCRAFT.generated, frozenset({'reference/commands.md'}))
        self.assertEqual(CAMCRAFT.generated, frozenset())


class SolidCraftRun(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.glossary = os.path.join(self.tmp.name, 'glossary')
        self.repo = os.path.join(self.tmp.name, 'repo')
        files = {'glossary/terms.tsv': TERMS,
                 'glossary/de-solidcraft.tsv': HEAD + '1\tsketch\ta 2D drawing\tde\tSkizze\tcatalogue\tmedium\t\n',
                 'glossary/zh-CN.tsv': HEAD + '1\tsketch\ta 2D drawing\tzh-CN\t草图\tTERM 1\tmedium\t\n',
                 'glossary/zh-CN-camcraft.tsv': HEAD + '1\tsketch\ta 2D drawing\tzh-CN\t示意图\tcatalogue\tmedium\t\n',
                 'repo/book/src/guide/a.md': PAGE, 'repo/book/src/other.md': OTHER,
                 'repo/assets/locales/en.json': json.dumps(EN), 'repo/assets/locales/de.json': json.dumps(DE)}
        for name, text in files.items():
            path = os.path.join(self.tmp.name, name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, 'w', encoding='utf-8') as fh:
                fh.write(text)
        subprocess.run(['git', 'init', '-q', self.repo], check=True, capture_output=True)
        self.commit()

    def commit(self):
        for args in (['add', '-A'], ['commit', '-q', '-m', 'x']):
            subprocess.run(['git', '-C', self.repo, '-c', 'user.name=t', '-c', 'user.email=t@example.org', *args],
                           check=True, capture_output=True)

    def run_tool(self, cmd, *extra, page='guide/a.md'):
        folder = self.tmp.name
        args = [cmd, '--repo', self.repo, '--ref', 'HEAD', '--path', 'book/src', '--lang', 'de',
                '--project', 'solidcraft', '--page', page, '--memory', os.path.join(folder, 'memory')]
        args += ['--glossary', self.glossary] if cmd in ('plan', 'apply', 'check') else []
        args += ['--jobs', os.path.join(folder, 'jobs')] if cmd in ('plan', 'apply') else []
        args += ['--out', os.path.join(folder, 'out')] if cmd in ('build', 'check') else []
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = docs_i18n.main(args + list(extra))
        return code, out.getvalue()

    def translate(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        folder = os.path.join(self.tmp.name, 'jobs', 'de')
        with open(os.path.join(folder, '01.json'), encoding='utf-8') as fh:
            job = json.load(fh)
        words = dict(GERMAN, **{SOLIDCRAFT.notice.replace('{{url}}', '⟦1⟧'): NOTICE_DE})
        with open(os.path.join(folder, '01.answer.json'), 'w', encoding='utf-8') as fh:
            json.dump([{'id': s['id'], 'text': words.get(s['text'], s['text'])} for s in job['segments']], fh)
        code, out = self.run_tool('apply', '--model', 'test')
        self.assertEqual(code, 0, out)
        return job

    def page(self):
        with open(os.path.join(self.tmp.name, 'out', 'de', 'guide', 'a.md'), encoding='utf-8') as fh:
            return fh.read()

    def test_only_the_chosen_page_and_the_notice_first_with_its_link(self):
        job = self.translate()
        self.assertEqual({s['page'] for s in job['segments']}, {'guide/a.md'})
        self.assertEqual(self.run_tool('build')[0], 0)
        code, out = self.run_tool('check', '--strict-glossary')
        self.assertEqual(code, 0, out)
        page = self.page()
        banner, rest = page.split('\n\n', 1)
        self.assertTrue(banner.startswith('> **Work in progress.**'), page)
        self.assertTrue(rest.startswith('> Inoffizielle Pilotübersetzung. Maßgeblich ist das englische Original: '
                                        '<https://docs.solidcraft.io/guide/a.html>.\n\n'), page)
        self.assertIn('Klicken Sie auf **Neue Skizze**', page)  # the label as SolidCraft shows it in German
        self.assertFalse(os.path.exists(os.path.join(self.tmp.name, 'out', 'de', 'other.md')))

    def test_check_finds_a_page_without_the_notice(self):
        self.translate()
        self.run_tool('build')
        path = os.path.join(self.tmp.name, 'out', 'de', 'guide', 'a.md')
        banner, _, rest = self.page().split('\n\n', 2)
        with open(path, 'w', encoding='utf-8') as fh:
            fh.write(banner + '\n\n' + rest)
        code, out = self.run_tool('check')
        self.assertEqual(code, 1)
        self.assertIn('notice is missing', out)

    def test_a_label_that_becomes_translated_in_a_pending_file_is_found(self):
        self.translate()
        self.run_tool('build')
        self.assertEqual(self.run_tool('check')[0], 0)
        path = os.path.join(self.repo, 'assets', 'locales', 'pending')
        os.makedirs(path)
        with open(os.path.join(path, 'new.json'), 'w', encoding='utf-8') as fh:
            json.dump({'de': {'ui.new_sketch': 'Skizze anlegen'}}, fh)
        self.commit()
        code, out = self.run_tool('check')
        self.assertEqual(code, 1)
        self.assertIn('the app label "Skizze anlegen" is there 0 times, not 1', out)

    def test_a_page_that_is_not_there_is_an_error(self):
        code, out = self.run_tool('status', page='guide/nothing.md')
        self.assertEqual(code, 2)
        self.assertIn('no page guide/nothing.md', out)

    def test_glossary_rows_of_camcraft_are_left_out(self):
        self.assertEqual(Glossary(self.glossary, 'zh-CN').entries['sketch'].words, ['草图', '示意图'])
        self.assertEqual(Glossary(self.glossary, 'zh-CN', SOLIDCRAFT.skip_origins).entries['sketch'].words, ['草图'])


if __name__ == '__main__':
    unittest.main()
