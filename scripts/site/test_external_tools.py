"""External navigation regressions; our own synthetic cases for CamCraftLabs#994."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_site as bs
import tool_registry as registry
import topbar


class ExternalTools(unittest.TestCase):
    def test_address_validation(self):
        for value in ['http://example.org/', '//example.org/', 'https://user@example.org/',
                      'https://example.org:bad/', 'https://example.org/\n',
                      'https:///missing', 'javascript:alert(1)', 'https://-bad.org/']:
            with self.subTest(value=value), self.assertRaises(ValueError):
                registry.external_url(value)
        self.assertEqual(registry.external_url('https://example.org/tool/'), 'https://example.org/tool/')

    def test_external_entry_from_legacy_registry_shape(self):
        tools = {'tool': [{'id': 'remote', 'row': 'Remote', 'group': 'check', 'web': True,
                          'url': 'https://example.org/tool/', 'issues': []}]}
        entries = bs.compute_entries('## Utilities\n| Tool | Description | Status |\n| --- | --- | --- |\n| Remote | A tool | yes |\n', tools, {'issues': [], 'prs': []})
        self.assertEqual(entries[0]['url'], 'https://example.org/tool/')
        # web_tools accepts the same schema whether loaded from tools.toml or a fragment.
        self.assertEqual(topbar.web_tools(tools), [('https://example.org/tool/', 'Remote', 'help', '', False)])

    def test_menu_order_and_docs_current(self):
        tools = topbar.web_tools()
        keys = [t.id for t in tools]
        self.assertEqual(keys[-4:], ['docs', 'docs/glossary', 'formulas-web', 'support'])
        for path, mark in [('docs/index.html', 'page'), ('docs/de/guide.html', 'true')]:
            bar = topbar.render(Path(path), tools)
            up = '../' * (len(Path(path).parts) - 1)
            self.assertIn(f'href="{up}docs/" aria-current="{mark}"', bar)
            self.assertIn(f'href="{up}nc2sc/"', bar)
            self.assertIn(f'href="{up}pdf2sc/"', bar)

    def test_the_status_page_lists_a_tool_of_another_repository(self):
        facts = {'mkinney/nc2sc': {'tag': 'v9.8.7', 'published': '2031-02-03T04:05:06Z', 'merged': 41}}
        entries = bs.compute_entries('', registry.load(), {'issues': [], 'prs': [], 'tools': facts})
        for name, state in (('nc2sc', 'pilot'), ('pdf2sc', 'alpha')):
            with self.subTest(name=name):
                entry = next(e for e in entries if e['id'] == name)
                html = bs.status_html([entry], 'mkinney/CamCraftLabs', 'abc1234')
                self.assertIn(f'href="../{name}/"', html)
                self.assertIn('independent of tangency labs', html.lower())
                # CamCraftLabs#1615: its word and its own numbers, not the empty issue list of this repository.
                self.assertIn(f'>{state}</span>', html)
                self.assertIn(f'Repository: <a href="https://github.com/mkinney/{name}">', html)
                self.assertNotIn('Tracked issues', html)
                for said in ('v9.8.7</a> (2031-02-03)', 'Merged pull requests: <a href="https://github.com/mkinney/nc2sc/pulls?q=is%3Apr+is%3Amerged">41</a>'):
                    (self.assertIn if name == 'nc2sc' else self.assertNotIn)(said, html)

    def test_a_word_that_is_not_one_of_the_list_is_refused(self):
        from unittest import mock
        with mock.patch.object(registry, 'STATES', ('pilot',)), self.assertRaisesRegex(ValueError, 'state must be'):
            registry.load()

    def test_checker_limits_the_external_exception_to_registered_anchors(self):
        import tempfile
        import test_topbar
        import check_site
        from unittest import mock
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(check_site, 'EXTERNAL_TOOLS', {'https://example.org/tool/'}):
            out = Path(folder)
            test_topbar.build(out)
            self.assertEqual(check_site.check(out), [])
            page = out / 'index.html'
            original = page.read_text()
            page.write_text(original.replace('</body>', '<a href="https://example.org/tool/">tool</a></body>'))
            self.assertEqual(check_site.check(out), [])
            for bad in ['<a href="https://example.org/elsewhere/">other</a>',
                        '<script src="https://example.org/tool/"></script>']:
                page.write_text(original.replace('</body>', bad + '</body>'))
                self.assertTrue(check_site.check(out))
