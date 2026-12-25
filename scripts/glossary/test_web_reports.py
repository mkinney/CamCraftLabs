# Provenance: checks that the reports of the web check (<lang>-web.md, CamCraftLabs#1244) agree with their files; our own code.
import os
import re
import sys
import unittest
from urllib.parse import urlsplit

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import termbase as tb  # noqa: E402
from camcraft_terms import tsv  # noqa: E402

REFUSED = re.compile(r'^- Left out: `([^`]+)`.*: robots\.txt refuses automated reading\.$', re.M)
COUNTS = {
    'high': r'^\| have a word from two publishers \(`high`\) \| (\d+) \|$',
    'medium': r'^\| from one publisher \(`medium`\) \| (\d+) \|$',
    'low': r'^\| only a translated page, a near sense or a weak page \(`low`\) \| (\d+) \|$',
    'sources': r'^\| pages and documents cited \| (\d+) \|$',
}


def read(name):
    with open(os.path.join(tb.GLOSSARY, name), encoding='utf-8') as fh:
        return fh.read()


def reports():
    """language -> the report, for the languages of CamCraftLabs#1244 (they count the terms looked up)."""
    names = sorted(n for n in os.listdir(tb.GLOSSARY) if n.endswith('-web.md'))
    return {n[:-len('-web.md')]: text for n in names if '| Terms looked up |' in (text := read(n))}


def host(name):
    return name.lower().removeprefix('www.')


class WebReports(unittest.TestCase):
    def test_no_source_is_on_a_site_that_the_report_names_as_refusing(self):
        found = {lang: {host(h) for h in REFUSED.findall(text)} for lang, text in reports().items()}
        self.assertIn('mapal.com', found['it'])
        for lang, refused in found.items():
            cited = {host(urlsplit(s['url']).netloc) for s in tsv(os.path.join(tb.GLOSSARY, lang + '-web-sources.tsv'))}
            self.assertEqual(cited & refused, set(), lang)

    def test_the_counts_are_those_of_the_files(self):
        self.assertTrue(reports())
        for lang, text in reports().items():
            best = {}
            for r in tsv(os.path.join(tb.GLOSSARY, lang + '-web.tsv')):
                best.setdefault(r['term'], set()).add(r['confidence'])
            want = {'high': 0, 'medium': 0, 'low': 0,
                    'sources': len(tsv(os.path.join(tb.GLOSSARY, lang + '-web-sources.tsv')))}
            for have in best.values():
                want[next(c for c in ('high', 'medium', 'low') if c in have)] += 1
            got = {k: int(re.search(p, text, re.M).group(1)) for k, p in COUNTS.items()}
            self.assertEqual(got, want, lang)


if __name__ == '__main__':
    unittest.main()
