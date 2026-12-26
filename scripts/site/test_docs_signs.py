"""Tests that a sign in the Arabic guide stays on its side of the number (docs_signs.py, CamCraftLabs#768).

Provenance: our own tests.
"""

import re
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_signs as sg  # noqa: E402


def runs(html: str, lang: str = "ar") -> list[str]:
    return re.findall(r'<bdi dir="ltr">(.*?)</bdi>', sg.put(html, lang))


class SignTests(unittest.TestCase):
    def test_a_signed_value_is_one_run(self):
        for text in ("-0.375", "+X", "\u00b1200", "\u22121", "-360000", "-90..90", "-45..225", "-1.00, 0", "3+1", "1/8",
                     "+X, -Y, +Z", "-0.5, -0.16"):
            with self.subTest(text=text):
                self.assertEqual(runs(f"<p>عند {text} تدور</p>"), [text])
                self.assertEqual(runs(f"<td>{text}</td>"), [text])

    def test_a_sign_directly_after_an_arabic_letter(self):
        self.assertEqual(runs("<p>عند -1 و-0.375 وبين +Xو-Z</p>"), ["-1", "-0.375", "+X", "-Z"])

    def test_each_point_of_a_list_is_kept(self):
        self.assertEqual(runs("<p>(-20, 0) / (20, 0)</p>"), ["-20, 0", "20, 0"])

    def test_other_text_stays(self):
        for html in ("<p>قطر 0.680 in وG54 X0</p>", "<p>Tormach 770MX, microARC 4</p>", "<p>G-code و4-محاور</p>",
                     '<p><a href="../a-1/#p-2">نص</a></p>', "<p>X-1 وAGIE-2</p>", "<p>&#39;نص&#39;</p>",
                     "<pre>G0 X-1</pre>", "<p><code>-0.5</code></p>", '<bdi dir="rtl">-1</bdi>'):
            with self.subTest(html=html):
                self.assertEqual(sg.put(html, "ar"), html)

    def test_no_text_is_lost_and_no_other_language_changes(self):
        html = '<h2 id="a-1">من -1 إلى 3</h2>\n<p>A <strong>-90..90</strong> / <code>-2</code></p>'
        self.assertEqual(re.sub(r"</?bdi[^>]*>", "", sg.put(html, "ar")), html)
        self.assertEqual(sg.put(html, "he"), html)
        self.assertEqual(sg.put(html, "de"), html)


if __name__ == "__main__":
    unittest.main()
