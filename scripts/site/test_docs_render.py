"""Tests of the Markdown renderer of the translated docs previews (CamCraftLabs#768): docs_md.py, docs_lib.render.

Provenance: our own tests, split from test_docs_site.py (under 400 lines a file). Everything is escaped: raw HTML is
text, only https links and plain anchors pass.
"""

import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_lib as dl  # noqa: E402
import docs_md  # noqa: E402


class EscapingTests(unittest.TestCase):
    def render(self, text: str) -> str:
        page = dl.Page(dl.CAMCRAFT, "de", "a.md", "docs/camcraft/de/a")
        return dl.render(page, text, {}, page.site)[0]

    def test_raw_html_is_text(self):
        html = self.render('<script>alert(1)</script>\n\nA <b onclick="x">b</b> <iframe src="x"></iframe>.\n')
        self.assertNotIn("<script", html)
        self.assertNotIn("<b ", html)
        self.assertNotIn("<iframe", html)
        self.assertIn("&lt;script&gt;alert(1)&lt;/script&gt;", html)
        self.assertIn("&lt;b onclick=", html)

    def test_pictures_in_html_lose_their_attributes(self):
        html = self.render('<img src="x.png" alt="a &quot;b&quot; &lt;c&gt;" onerror="alert(1)">\n')
        self.assertNotIn("<img", html)
        self.assertNotIn("onerror", html)
        self.assertIn('href="https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/x.png"', html)
        self.assertIn('a "b" &lt;c&gt; (x.png)</a>', html)
        # A tag that the picture rule cannot read whole stays text.
        html = self.render('<img src="x.png" alt="<c>" onerror="alert(1)">\n')
        self.assertNotIn("<img", html)
        self.assertIn("&lt;img src=", html)

    def test_relative_links_to_folders_and_files_outside_the_docs(self):
        def link(p, page, url):
            return dl.official_link(p, "de", page, url, {})
        self.assertEqual(link(dl.CAMCRAFT, "a.md", "../app/"), "https://github.com/NeoTech/Camcraft/tree/main/docs/app")
        self.assertEqual(link(dl.SOLIDCRAFT, "introduction.md", "app/"), "https://docs.solidcraft.io/app/")
        self.assertEqual(link(dl.SOLIDCRAFT, "guide/a.md", "../../../../crates/x.rs#L1"),
                         "https://github.com/tangency-labs/solidcraft/blob/main/crates/x.rs#L1")
        self.assertIsNone(link(dl.CAMCRAFT, "a.md", "../../../../outside.md"))
        self.assertIsNone(link(dl.CAMCRAFT, "a.md", "mailto:someone"))

    def test_only_https_links_and_anchors_without_attributes(self):
        html = self.render('[a](javascript:alert(1)) [b](http://x.example/) [c](https://x.example/"onmouseover=y)\n\n'
                           '<a id="ok"></a>\n\n<a id="x" onclick="y"></a>\n')
        self.assertNotIn("javascript:", html.replace("&lt;", ""))
        self.assertNotIn('href="http://', html)
        self.assertNotIn('"onmouseover', html)
        self.assertIn('<span id="ok"></span>', html)
        self.assertIn("&lt;a id=&quot;x&quot; onclick=", html.replace('"', "&quot;"))

    def test_code_tables_and_headings_are_escaped(self):
        html = self.render('# a"b<c\n\n```html\n</code></pre><script>x</script>\n```\n\n| a | b |\n|---|---|\n'
                           '| <i>x</i> | `<y>` |\n')
        self.assertIn('<h1 id="abc">a&quot;b&lt;c</h1>', html.replace("a\"b", "a&quot;b"))
        self.assertIn("&lt;/code&gt;&lt;/pre&gt;&lt;script&gt;", html)
        self.assertIn("<td>&lt;i&gt;x&lt;/i&gt;</td><td><code>&lt;y&gt;</code></td>", html)


class MarkdownTests(unittest.TestCase):
    def render(self, text: str) -> str:
        return docs_md.Renderer(lambda u: u, lambda s, a: a).render(text)

    def test_lists(self):
        html = self.render("3. one\n   - a\n   - b\n4. two\n\n- x\n\n- y\n")
        self.assertIn('<ol start="3">\n<li>one\n<ul>\n<li>a</li>\n<li>b</li>\n</ul></li>\n<li>two</li>\n</ol>', html)
        self.assertIn("<ul>\n<li><p>x</p></li>\n<li><p>y</p></li>\n</ul>", html)

    def test_inline(self):
        html = self.render("**bold** *em* _em_ snake_case_name `a*b*c` [t](u) <https://x.example/> a\\*b\n")
        self.assertEqual(html, '<p><strong>bold</strong> <em>em</em> <em>em</em> snake_case_name <code>a*b*c</code> '
                               '<a href="u">t</a> <a href="https://x.example/">https://x.example/</a> a*b</p>')

    def test_bold_right_after_bold(self):
        self.assertEqual(self.render("**走刀。****光刀**在后。\n"), "<p><strong>走刀。</strong><strong>光刀</strong>在后。</p>")
        self.assertEqual(self.render("a **** b **c**\n"), "<p>a **** b <strong>c</strong></p>")

    def test_table_alignment_and_pipes_in_code(self):
        html = self.render("| a | b |\n|:--|--:|\n| `x|y` | 2 |\n")
        self.assertIn('<td class="al-left"><code>x|y</code></td><td class="al-right">2</td>', html)

    def test_a_comment_ends_at_its_last_mark_not_at_the_next_blank_line(self):
        self.assertEqual(self.render("<!-- x:start -->\n**Bold** [a](https://a.example/)\n<!-- x:end -->\n\nText.\n"),
                         '\n<p><strong>Bold</strong> <a href="https://a.example/">a</a></p>\n\n<p>Text.</p>')
        self.assertEqual(self.render("<!-- one\n\ntwo -->\n**Bold**\n").strip(), "<p><strong>Bold</strong></p>")
        self.assertEqual(self.render("<!-- x --> <b>\nText.\n"), "<p>&lt;b&gt;</p>\n<p>Text.</p>")
        # A comment that never ends does not hide the rest of the page.
        self.assertEqual(self.render("<!-- x\n\nText.\n"), "<p>&lt;!-- x</p>\n<p>Text.</p>")

    def test_heading_ids_like_github(self):
        r = docs_md.Renderer(lambda u: u, lambda s, a: a)
        r.render("# Part\n\n## Part\n\n## 起始页\n")
        self.assertEqual(r.ids, ["part", "part-1", "起始页"])
        self.assertEqual(r.title, "Part")


if __name__ == "__main__":
    unittest.main()
