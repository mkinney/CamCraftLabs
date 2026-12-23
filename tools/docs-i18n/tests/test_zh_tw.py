# Provenance: tests that a zh-TW glossary file is a language of its own and that its words are compared whole; our own text (CamCraftLabs#768).
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from glossary import REPO, Glossary, _tools, uses  # noqa: E402

TERMS = ('rank\tterm\trisk\tdomain\tmeaning\tprojects\tcamcraft_strings\tsolidcraft_strings\ttotal_strings\tscore\texample\n'
         '1\tfile\thigh\tsoftware\ta stored document\tc\t1\t0\t1\t1\tx\n')
HEAD = 'rank\tterm\tmeaning\tlanguage\tnative_term\tsource\tconfidence\tnote\n'


class TraditionalChinese(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        for name, text in (('terms.tsv', TERMS),
                           ('zh-CN.tsv', HEAD + '1\tfile\ta stored document\tzh-CN\t文件\tTERM 1\tmedium\t\n'),
                           ('zh-TW.tsv', HEAD + '1\tfile\ta stored document\tzh-TW\t檔案\tTERM 2\tmedium\t\n')):
            with open(os.path.join(self.tmp.name, name), 'w', encoding='utf-8') as fh:
                fh.write(text)

    def test_zh_tw_is_its_own_language(self):
        termbase, _ = _tools()
        self.assertEqual(termbase.languages(self.tmp.name), ['zh-CN', 'zh-TW'])
        self.assertEqual(Glossary(self.tmp.name, 'zh-TW').entries['file'].words, ['檔案'])
        self.assertEqual(Glossary(self.tmp.name, 'zh-CN').entries['file'].words, ['文件'])

    def test_words_are_compared_whole(self):
        self.assertTrue(uses('開啟檔案', '檔案', 'zh-TW'))
        self.assertFalse(uses('開啟檔', '檔案', 'zh-TW'))

    def test_the_repository_glossary_still_reads(self):
        termbase, _ = _tools()
        self.assertIn('zh-CN', termbase.languages(os.path.join(REPO, 'data', 'glossary')))


if __name__ == '__main__':
    unittest.main()
