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
        self.assertEqual(topbar.web_tools(tools), [('https://example.org/tool/', 'Remote', 'help', '')])

    def test_menu_order_and_docs_current(self):
        tools = topbar.web_tools()
        keys = [t.id for t in tools]
        self.assertEqual(keys[-4:], ['docs', 'docs/glossary', 'formulas-web', 'support'])
        for path, mark in [('docs/index.html', 'page'), ('docs/de/guide.html', 'true')]:
            bar = topbar.render(Path(path), tools)
            up = '../' * (len(Path(path).parts) - 1)
            self.assertIn(f'href="{up}docs/" aria-current="{mark}"', bar)
            self.assertIn('href="https://mkinney.github.io/nc2sc/"', bar)
            self.assertIn('href="https://mkinney.github.io/pdf2sc/"', bar)

    def test_index_lists_external_tool_without_local_page(self):
        entries = bs.compute_entries('', registry.load(), {'issues': [], 'prs': []})
        for name in ('nc2sc', 'pdf2sc'):
            with self.subTest(name=name):
                entry = next(e for e in entries if e['id'] == name)
                html = bs.status_html([entry], 'mkinney/CamCraftLabs', 'abc1234')
                self.assertIn(f'href="https://mkinney.github.io/{name}/"', html)
                self.assertIn('independent of tangency labs', html.lower())
                self.assertNotIn(f'href="{name}/"', html)

    def test_checker_limits_the_external_exception_to_registered_anchors(self):
        import tempfile
        import test_topbar
        import check_site
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            test_topbar.build(out)
            self.assertEqual(check_site.check(out), [])
            page = out / 'index.html'
            original = page.read_text()
            for bad in ['<a href="https://mkinney.github.io/elsewhere/">other</a>',
                        '<script src="https://mkinney.github.io/nc2sc/"></script>']:
                page.write_text(original.replace('</body>', bad + '</body>'))
                self.assertTrue(check_site.check(out))
