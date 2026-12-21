# Provenance: tests of the glossary check, the memory and the whole run plan -> answer -> apply -> build -> check, on a small git repository; our own text (CamCraftLabs#768).
import contextlib
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import docs_i18n  # noqa: E402
from glossary import Glossary, uses, words_of  # noqa: E402
from memory import Memory, key  # noqa: E402

TERMS = ('rank\tterm\trisk\tdomain\tmeaning\tprojects\tcamcraft_strings\tsolidcraft_strings\ttotal_strings\tscore\texample\n'
         '1\tstock\thigh\tcam\tthe raw block\tc\t1\t0\t1\t1\tx\n'
         '2\tface\thigh\tcad\ta surface\tc\t1\t0\t1\t1\tx\n'
         '3\tpost\thigh\tcam\tthe post-processor\tc\t1\t0\t1\t1\tx\n')
ROWS = ('rank\tterm\tmeaning\tlanguage\tnative_term\tsource\tconfidence\tnote\n'
        '1\tstock\tthe raw block\tde\tRohteil; Rohling\tBOOK p. 1\thigh\t\n'
        '2\tface\ta surface\tde\tFläche\tBOOK p. 2\tmedium\t\n'
        '3\tpost\tthe post-processor\tde\tPostprozessor\tBOOK p. 3\tlow\t\n')
PAGE = '# Place the stock\n\nOpen **File** and leave 0.4 mm of stock, see [the part](#place-the-stock).\n\n```\nG0 Z5.\n```\n'
GERMAN = {'Place the stock': 'Rohteil platzieren',
          'Open ⟦1⟧ and leave 0.4 mm of stock, see [the part]⟦2⟧.':
              '⟦1⟧ öffnen und 0.4 mm Rohteil stehen lassen, siehe [den Abschnitt]⟦2⟧.'}


class CanonicalSense(unittest.TestCase):
    def test_card_uses_canonical_sense_even_when_best_native_row_is_narrower(self):
        folder = os.path.join(os.path.dirname(__file__), '..', '..', '..', 'data', 'glossary')
        g = Glossary(folder, 'ru')
        self.assertIn('molding', g.card('undercut')['meaning'])
        self.assertIn('поднутрение', g.entries['undercut'].hints)
        self.assertIn('выточка', g.card('undercut')['use'])


class GlossaryCheck(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        for name, text in (('terms.tsv', TERMS), ('de.tsv', ROWS)):
            with open(os.path.join(self.tmp.name, name), 'w', encoding='utf-8') as fh:
                fh.write(text)
        self.g = Glossary(self.tmp.name, 'de')

    def test_violation_and_inflection(self):
        self.assertEqual(self.g.violations('two stocks', 'zwei Lager', []), ['stock'])
        self.assertEqual(self.g.violations('two stocks', 'zwei Rohlinge', []), [])
        self.assertEqual(self.g.violations('the faces', 'die Flächen', []), [])
        self.assertEqual(self.g.violations('face it', 'planen', ['face']), [])

    def test_low_rows_are_hints(self):
        self.assertEqual(self.g.enforced('the post'), [])
        self.assertEqual(self.g.card('post')['hint'], ['Postprozessor'])

    def test_words(self):
        self.assertEqual(words_of('a b (x); c / d'), ['a b', 'c', 'd'])
        self.assertTrue(uses('毛坯顶面', '毛坯', 'zh-CN'))
        self.assertFalse(uses('坯', '毛坯', 'zh-CN'))


class Pipeline(GlossaryCheck):
    def setUp(self):
        super().setUp()
        self.repo = os.path.join(self.tmp.name, 'repo')
        self.put('docs/a.md', PAGE)
        self.put('assets/i18n/zh-CN.toml', '"File" = "文件"\n')
        self.git('init', '-q')
        self.commit()

    def put(self, name, text):
        path = os.path.join(self.repo, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, 'w', encoding='utf-8') as fh:
            fh.write(text)

    def git(self, *args):
        subprocess.run(['git', '-C', self.repo, '-c', 'user.name=t', '-c', 'user.email=t@example.org', *args],
                       check=True, capture_output=True)

    def commit(self):
        self.git('add', '-A')
        self.git('commit', '-q', '-m', 'x')

    def run_tool(self, cmd, *extra):
        folder = self.tmp.name
        args = [cmd, '--repo', self.repo, '--ref', 'HEAD', '--path', 'docs', '--lang', 'de',
                '--memory', os.path.join(folder, 'memory')]
        args += ['--glossary', folder] if cmd in ('plan', 'apply', 'check') else []
        args += ['--jobs', os.path.join(folder, 'jobs')] if cmd in ('plan', 'apply') else []
        args += ['--out', os.path.join(folder, 'out')] if cmd in ('build', 'check') else []
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = docs_i18n.main(args + list(extra))
        return code, out.getvalue()

    def answer(self, words):
        folder = os.path.join(self.tmp.name, 'jobs', 'de')
        with open(os.path.join(folder, '01.json'), encoding='utf-8') as fh:
            job = json.load(fh)
        rows = [{'id': s['id'], 'text': words.get(s['text'], s['text'] if '⟦' in s['text'] else 'Hinweis')} for s in job['segments']]
        with open(os.path.join(folder, '01.answer.json'), 'w', encoding='utf-8') as fh:
            json.dump(rows, fh)
        return job

    def translate(self, words=GERMAN):
        self.assertEqual(self.run_tool('plan')[0], 0)
        job = self.answer(words)
        return job, self.run_tool('apply', '--model', 'test')

    def test_whole_run_and_one_changed_segment(self):
        job, (code, out) = self.translate()
        self.assertEqual(code, 0, out)
        self.assertEqual([c['term'] for c in job['glossary']], ['stock'])
        self.assertEqual(self.run_tool('build')[0], 0)
        code, out = self.run_tool('check', '--strict-glossary')
        self.assertEqual(code, 0, out)
        with open(os.path.join(self.tmp.name, 'out', 'de', 'a.md'), encoding='utf-8') as fh:
            page = fh.read()
        self.assertIn('<a id="place-the-stock"></a>\n\n# Rohteil platzieren\n\n', page)
        self.assertIn('> Hinweis\n', page)  # the notice, as long as no one has reviewed the page
        self.assertIn('**File** öffnen und 0.4 mm Rohteil', page)
        self.assertIn('```\nG0 Z5.\n```\n', page)
        # English changes: only the changed segment is open again, and the check sees the old page
        self.put('docs/a.md', PAGE.replace('0.4 mm', '0.5 mm'))
        self.commit()
        self.assertIn('de: 1 segments to translate', self.run_tool('status')[1])
        self.assertEqual(self.run_tool('check')[0], 1)

    def test_suffix_layout_keeps_the_english_heading_ids(self):
        self.translate()
        self.assertEqual(self.run_tool('build', '--layout', 'suffix')[0], 0)
        with open(os.path.join(self.tmp.name, 'out', 'a.de.md'), encoding='utf-8') as fh:
            self.assertIn('# Rohteil platzieren {#place-the-stock}\n', fh.read())
        code, out = self.run_tool('check', '--layout', 'suffix')
        self.assertEqual(code, 0, out)

    def test_bold_reference_gets_the_translated_heading(self):
        self.put('docs/a.md', '# Place the stock\n\nText.\n\nSee **Place the stock**.\n')
        self.commit()
        self.translate({'Place the stock': 'Rohteil platzieren', 'See **Place the stock**.': 'Siehe **Place the stock**.'})
        self.run_tool('build')
        self.assertEqual(self.run_tool('check')[0], 0)
        name = os.path.join(self.tmp.name, 'out', 'de', 'a.md')
        with open(name, encoding='utf-8') as fh:
            page = fh.read()
        self.assertIn('Siehe **Rohteil platzieren**.', page)
        with open(name, 'w', encoding='utf-8') as fh:
            fh.write(page.replace('**Rohteil platzieren**', '**Place the stock**'))
        self.assertIn('reference to the section', self.run_tool('check')[1])

    def labelled(self, catalogue):
        """The page with the label `Milling 2D`, and a German catalogue of the app."""
        self.put('docs/a.md', PAGE.replace('**File**', '**Milling 2D**'))
        self.put('assets/i18n/zh-CN.toml', '"Milling 2D" = "二维铣削"\n')
        self.put('assets/i18n/de.toml', catalogue)
        self.commit()

    def page(self):
        with open(os.path.join(self.tmp.name, 'out', 'de', 'a.md'), encoding='utf-8') as fh:
            return fh.read()

    def test_a_label_may_lose_its_digit_and_may_be_renamed(self):
        self.labelled('"Milling 2D" = "Planfräsen"\n')
        _, (code, out) = self.translate()
        self.assertEqual(code, 0, out)
        self.run_tool('build')
        self.assertIn('**Planfräsen** öffnen', self.page())
        self.assertEqual(self.run_tool('check')[0], 0, self.run_tool('check')[1])
        # the app renames the label: the old page fails, and a new build repairs it without a translation
        self.labelled('"Milling 2D" = "Flachfräsen"\n')
        self.assertIn('the app label "Flachfräsen" is there 0 times, not 1', self.run_tool('check')[1])
        self.assertIn('de: 0 segments to translate', self.run_tool('status')[1])
        self.run_tool('build')
        self.assertIn('**Flachfräsen** öffnen', self.page())
        self.assertEqual(self.run_tool('check')[0], 0)

    def test_a_detached_link_is_refused(self):
        source = 'Open ⟦1⟧ and leave 0.4 mm of stock, see [the part]⟦2⟧.'
        _, (code, out) = self.translate(dict(GERMAN, **{
            source: '⟦1⟧ öffnen, 0.4 mm Rohteil, siehe [den Abschnitt] hier ⟦2⟧.'}))
        self.assertEqual(code, 1)
        self.assertIn('does not directly follow its [text]', out)
        self.assertIn('de: 1 segments to translate', self.run_tool('status')[1])

    def test_added_markup_is_refused_and_found_on_the_page(self):
        source = 'Open ⟦1⟧ and leave 0.4 mm of stock, see [the part]⟦2⟧.'
        for bad in ('<!--', '{{ foo() }}'):
            _, (code, out) = self.translate(dict(GERMAN, **{source: GERMAN[source].replace('und', 'und ' + bad)}))
            self.assertEqual(code, 1)
            self.assertIn('HTML or template: new ' + bad, out)
            for name in ('01.json', '01.answer.json'):
                os.remove(os.path.join(self.tmp.name, 'jobs', 'de', name))
        self.translate()
        for layout, name in (('folder', 'de/a.md'), ('suffix', 'a.de.md')):
            self.run_tool('build', '--layout', layout)
            name = os.path.join(self.tmp.name, 'out', name)
            with open(name, encoding='utf-8') as fh:
                page = fh.read()
            self.assertEqual(self.run_tool('check', '--layout', layout)[0], 0)
            for old, new in (('öffnen und', 'öffnen <!-- und'), ('**File** öffnen', '<!-- **File** öffnen'),
                             ('place-the-stock', 'other')):
                self.assertIn(old, page)
                with open(name, 'w', encoding='utf-8') as fh:
                    fh.write(page.replace(old, new, 1))
                self.assertEqual(self.run_tool('check', '--layout', layout)[0], 1, (layout, new))

    def test_a_backslash_before_a_token_is_refused(self):
        source = 'Open ⟦1⟧ and leave 0.4 mm of stock, see [the part]⟦2⟧.'
        for token in ('⟦1⟧', '[den'):
            bad = GERMAN[source].replace(token, '\\' + token)
            _, (code, out) = self.translate(dict(GERMAN, **{source: bad}))
            self.assertEqual(code, 1)
            self.assertIn('backslashes or image marks: new', out)
            for name in ('01.json', '01.answer.json'):
                os.remove(os.path.join(self.tmp.name, 'jobs', 'de', name))

    def test_an_answer_must_fit_a_paragraph_and_a_title(self):
        self.put('docs/a.md', 'Open the part\n')
        self.put('docs/b.md', '+++\ntitle = "Open the part"\n+++\n\nText.\n')
        self.commit()
        _, (code, out) = self.translate({'Open the part': 'Das "Teil" öffnen'})
        self.assertEqual(code, 1)
        self.assertIn('a " inside a front matter value', out)

    def test_a_heading_with_its_own_id_gets_no_second_one(self):
        self.put('docs/a.md', '# Place the stock {#own}\n\nSee [it](#own).\n')
        self.commit()
        self.translate({'Place the stock': 'Rohteil platzieren', 'See [it]⟦1⟧.': 'Siehe [dort]⟦1⟧.'})
        for layout, name in (('folder', 'de/a.md'), ('suffix', 'a.de.md')):
            self.run_tool('build', '--layout', layout)
            with open(os.path.join(self.tmp.name, 'out', name), encoding='utf-8') as fh:
                self.assertIn('# Rohteil platzieren {#own}\n', fh.read())
            code, out = self.run_tool('check', '--layout', layout)
            self.assertEqual(code, 0, out)

    def test_save_leaves_the_files_of_other_pages(self):
        folder = os.path.join(self.tmp.name, 'memory')
        m = Memory(folder, 'de')
        for text in ('one', 'two', 'three', 'four'):
            m.put('other', text, 'x', 'test', '2026-12-19', [])
        m.save([key(t) for t in ('one', 'two', 'three', 'four')])
        name = os.path.join(folder, 'de', 'other.jsonl')
        os.utime(name, (1, 1))
        with open(name, encoding='utf-8') as fh:
            before = fh.read()
        self.translate()
        with open(name, encoding='utf-8') as fh:
            self.assertEqual(fh.read(), before)
        self.assertEqual(os.stat(name).st_mtime, 1)

    def test_refused_answer_is_not_stored(self):
        bad = dict(GERMAN)
        bad['Open ⟦1⟧ and leave 0.4 mm of stock, see [the part]⟦2⟧.'] = '⟦1⟧ öffnen, 0,4 mm Rohteil, [den Teil]⟦2⟧.'
        _, (code, out) = self.translate(bad)
        self.assertEqual(code, 1)
        self.assertIn('numbers: lost 0.4 mm; new 0,4 mm', out)
        self.assertIn('de: 1 segments to translate', self.run_tool('status')[1])

    def test_carriage_returns_in_answers_are_refused_without_changing_memory(self):
        self.put('docs/a.md', 'Open the part\n')
        self.commit()
        memory = Memory(os.path.join(self.tmp.name, 'memory'), 'de')
        memory.put('a', 'Other text', 'Anderer Text', 'test', '2026-12-20', [])
        memory.save([])
        self.assertEqual(self.run_tool('plan')[0], 0)
        folder = os.path.join(self.tmp.name, 'memory', 'de')
        name = os.path.join(folder, 'a.jsonl')
        with open(name, 'rb') as fh:
            before = fh.read()
        source = 'Open the part'
        for newline in ('\r', '\r\n', '\n'):
            with self.subTest(newline=repr(newline)):
                job = self.answer({source: 'Das' + newline + 'Teil öffnen'})
                answer = [{'id': s['id'], 'text': 'Das' + newline + 'Teil öffnen'}
                          for s in job['segments'] if s['text'] == source]
                answer_path = os.path.join(self.tmp.name, 'jobs', 'de', '01.answer.json')
                with open(answer_path, 'w', encoding='utf-8') as fh:
                    json.dump(answer, fh)
                code, out = self.run_tool('apply', '--model', 'test')
                self.assertEqual(code, 1, out)
                self.assertIn('line break or space at an end', out)
                with open(name, 'rb') as fh:
                    self.assertEqual(fh.read(), before)

    def test_glossary_violation_is_reported(self):
        bad = dict(GERMAN, **{'Place the stock': 'Lager platzieren'})
        _, (code, out) = self.translate(bad)
        self.assertEqual(code, 0)
        self.assertIn('1 glossary violations', out)
        self.run_tool('build')
        self.assertEqual(self.run_tool('check')[0], 0)
        self.assertEqual(self.run_tool('check', '--strict-glossary')[0], 1)

    def test_reviewed_segment_is_kept(self):
        folder = os.path.join(self.tmp.name, 'memory')
        m = Memory(folder, 'de')
        m.put('a', 'Text', 'Wort', 'test', '2026-12-19', [])
        m.records[key('Text')]['reviewed'] = 'yes'
        m.save([])
        with self.assertRaises(ValueError):
            Memory(folder, 'de').put('a', 'Text', 'neu', 'test', '2026-12-19', [])

    def test_memory_with_a_changed_source_is_refused(self):
        folder = os.path.join(self.tmp.name, 'memory')
        m = Memory(folder, 'de')
        m.put('a', 'Text', 'Wort', 'test', '2026-12-19', [])
        m.records[key('Text')]['source'] = 'Other'
        m.save([])
        with self.assertRaises(ValueError):
            Memory(folder, 'de')


if __name__ == '__main__':
    unittest.main()
