"""Tests of the picture at the top of each tool page (CamCraftLabs#1490).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network and no tool is run: the tool answers are the fixtures below, in the shape the real
commands and the site-hero command give. The pictures they make are checked for the words of the
real answer, for the sketch drawn to the computed sizes, and for what goes into the pages.
"""

import re
import sys
import tempfile
import unittest
from math import sqrt
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import hero_draw  # noqa: E402
import heroes  # noqa: E402
import sitelib  # noqa: E402

# The shape of the nc-lint JSON answer for the seeded example, fanuc-0if-mc (one finding of two).
NC = {
    "schema_version": 1,
    "findings": [
        {
            "rule_id": "FANUC-0IF-MC-01",
            "severity": "will_fail",
            "what": "no decimal point: X55",
            "location": {"file": "crates/nclint-web/web/example.nc", "line": 5,
                         "block": "G01 X55 Y10. F200."},
            "why": {"source": {"document": "D74F-0210-PB11-02.1-2018", "page": 98}},
        }
    ],
}
# The shape of the post checker JSON the page reads (one error and one warning of the example).
POST = {
    "findings": [
        {"line": 10, "block": "G2 X1 Y0 I0.6 J0", "check": "arc-radius", "severity": "warning",
         "message": "radii differ", "cite": {"source": "Tormach UM10564", "page": 173}},
        {"line": 12, "block": "G83 X2 Y0 Z-0.5 R0.1 F5", "check": "cycle-words", "severity": "error",
         "message": "G83 with no Q given in this cycle run",
         "cite": {"source": "Tormach Knowledge Base: Programming - 1100MX", "page": 18}},
    ],
}
# The shape of the site-hero formulas answer for scallop-height with R = 5 and s = 6.
FORM = {
    "info": {
        "id": "scallop-height",
        "title": "Cusp height from stepover (ball end, flat floor)",
        "relation": "h = R - sqrt(R^2 - (s/2)^2)",
        "source": "Qu, Xiuzhi; Stucker, Brent E. (2001)",
        "page": "4",
    },
    "compute": {"ok": True, "id": "scallop-height",
                "results": [{"sym": "h", "label": "cusp (scallop) height", "unit": "mm", "value": 1.0}]},
}
PAGE = ('<!doctype html>\n<html><head><title>t</title></head>\n<body>\n<h1>tool</h1>\n'
        "<p class=\"lead\">lead</p>\n<section>\n<label>x</label>\n</section>\n</body></html>\n")
HOME = ('<html><head><title>CamCraft Labs</title></head><body><ul class="tool-list">\n'
        '<li><a class="tool" href="nclint-web/">nc-lint</a></li>\n'
        '<li><a class="tool" href="postcheck-web/">Post checker</a></li>\n'
        '<li><a class="tool" href="formulas-web/">Formulas</a></li>\n'
        '<li><a class="tool" href="machinability/">Machinability</a></li>\n'
        '<li><a class="tool" href="moldability/">Moldability</a></li>\n'
        "</ul></body></html>\n")
RENDER_PAGE = ('<html><head><title>machinability: p.brep.json</title></head><body>'
               '<h2>Pictures</h2>\n'
               '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 440" width="640" height="440" '
               'role="img" aria-label="p.brep.json seen from the Iso view, 3 finding(s) marked">'
               '<rect class="mv-bg" width="640" height="440" fill="#ffffff"/>'
               '<polygon points="100.0,50.0 300.0,50.0 200.0,350.0" fill="#d55e00"/>'
               '<g><title>1 MACH-A: Sharp inside corner: edge 3 &amp; 4</title><circle cx="310.0" cy="60.0" r="10"/></g>'
               '<g><title>1 MACH-A: Sharp inside corner: edge 5</title><circle cx="200.0" cy="60.0" r="10"/></g>'
               '<g><title>2 MACH-B: Thin wall: 1 mm</title><circle cx="200.0" cy="90.0" r="10"/></g>'
               "</svg>\n<svg viewBox=\"0 0 10 10\"><rect/></svg></body></html>\n")


class TextHeroes(unittest.TestCase):
    def test_nc_lint_hero_shows_the_line_and_the_finding(self):
        hero = heroes.nclint_hero(NC)
        self.assertIn("G01 X55 Y10. F200.", hero)
        self.assertIn(">5</span>", hero)
        self.assertIn("Will fail", hero)
        self.assertIn("no decimal point: X55", hero)
        self.assertIn("D74F-0210-PB11-02.1-2018 p.98", hero)
        self.assertIn('class="labs-hero"', hero)
        self.assertIn("<figcaption>", hero)

    def test_postcheck_hero_shows_the_refused_block_with_the_manual_page(self):
        hero = heroes.postcheck_hero(POST)
        self.assertIn("G83 X2 Y0 Z-0.5 R0.1 F5", hero)  # the error, not the warning before it
        self.assertNotIn("G2 X1 Y0", hero)
        self.assertIn("G83 with no Q given in this cycle run", hero)
        self.assertIn("Tormach Knowledge Base: Programming - 1100MX p.18", hero)

    def test_the_label_names_the_rules_that_the_caption_names(self):
        # A phone and a low window hide the caption, and role="img" hides it from a screen reader (CamCraftLabs#1523).
        for hero in (heroes.nclint_hero(NC), heroes.postcheck_hero(POST)):
            label = re.search(r'aria-label="([^"]*)"', hero).group(1)
            rules = re.search(r"<figcaption>.*? (with the .+? rules) ", hero).group(1)
            self.assertIn(rules, label)

    def test_postcheck_hero_needs_an_error(self):
        with self.assertRaises(heroes.HeroError):
            heroes.postcheck_hero({"findings": [POST["findings"][0]]})

    def test_formulas_hero_shows_the_formula_and_the_computed_result(self):
        hero = heroes.formulas_hero(FORM["info"], FORM["compute"])
        self.assertIn("h = R - sqrt(R^2 - (s/2)^2)", hero)
        self.assertIn("R = 5 mm, s = 6 mm", hero)
        self.assertIn("h = 1 mm", hero)
        self.assertIn("Qu, Xiuzhi; Stucker, Brent E. (2001), p.4", hero)

    def test_formulas_hero_needs_a_computed_result(self):
        with self.assertRaises(heroes.HeroError):
            heroes.formulas_hero(FORM["info"], {"ok": False, "error": "R must be > 0"})

    def test_the_balls_stand_on_the_floor_and_cross_at_the_computed_height(self):
        for small in (False, True):
            for r, s in ((5, 6), (4, 3)):
                h = r - sqrt(r * r - s * s / 4)
                svg = heroes.sketch_svg(r, s, h, small)
                k = hero_draw.SCALE
                num = r"(-?[\d.]+)"
                balls = re.findall(rf'labs-hero-ball" d="M {num} {num} A {num} {num} 0 0 0 {num} {num} Z"', svg)
                self.assertEqual(2, len(balls))  # sweep 0 from left to right: the lower half of the circle
                mark = re.search(rf'labs-hero-dim" x1="{num}" y1="{num}" x2="{num}" y2="{num}"', svg)
                x, floor, x_top, top = map(float, mark.groups())
                self.assertEqual(x, x_top)
                centres = []
                for ball in balls:
                    xa, ya, rx, ry, xb, yb = map(float, ball)
                    self.assertEqual((ya, rx, xb - xa), (yb, ry, 2 * rx))  # the centre is halfway
                    self.assertAlmostEqual(r * k, rx, places=3)
                    self.assertAlmostEqual(floor, ya + ry, places=2)  # the ball stands on the floor
                    centres.append(((xa + xb) / 2, ya, rx))
                (x1, y1, rk), (x2, _, _) = centres
                self.assertAlmostEqual(s * k, x2 - x1, places=2)
                self.assertAlmostEqual((x1 + x2) / 2, x, places=2)
                crossing = y1 + sqrt(rk ** 2 - ((x2 - x1) / 2) ** 2)
                self.assertAlmostEqual(crossing, top, places=2)  # the mark ends where the balls cross
                self.assertAlmostEqual(h * k, floor - top, places=2)
                self.assertIn(f"{x:g} {top:g}", re.search(r'labs-hero-stock" d="([^"]*)"', svg).group(1))

    def test_a_height_that_the_balls_do_not_give_is_refused(self):
        with self.assertRaises(heroes.HeroError):
            heroes.sketch_svg(5, 6, 2)

    def test_the_words_of_the_sketch_do_not_lie_over_each_other(self):
        svg = heroes.sketch_svg(5, 6, 1)
        words = re.findall(r'<text class="labs-hero-word" x="([\d.]+)" y="([\d.]+)">([^<]+)<', svg)
        self.assertEqual({"R = 5 mm", "s = 6 mm", "h = 1 mm"}, {w for _, _, w in words})
        spans = [(float(y), float(x) - len(w) * 4.7, float(x) + len(w) * 4.7) for x, y, w in words]  # 15 px type
        for i, (y, left, right) in enumerate(spans):
            self.assertGreaterEqual(left, 0)
            for y2, left2, right2 in spans[i + 1:]:
                self.assertTrue(abs(y - y2) > 18 or right < left2 or right2 < left, (y, left, right, left2, right2))

    def test_the_formula_and_its_sketch_stand_in_one_row(self):
        self.assertIn('<div class="labs-hero-formula">', heroes.formulas_hero(FORM["info"], FORM["compute"]))


class PartHeroes(unittest.TestCase):
    def test_part_hero_takes_the_first_svg_and_names_the_part(self):
        hero = heroes.part_hero(RENDER_PAGE, "p.brep.json", "the part", "the part", "caption")
        self.assertIn('role="img" aria-label="the part"', hero)
        self.assertNotIn("p.brep.json", hero)
        self.assertNotIn('width=', re.search(r'<svg[^>]*>', hero).group(0))  # the CSS gives the size
        self.assertNotIn("w3.org", hero)  # an SVG in HTML needs no namespace; the page names no other host
        self.assertEqual(1, hero.count("<svg"))  # the first SVG only, not the second
        self.assertIn('<svg class="labs-hero-svg" viewBox="86 36 238 328"', hero)  # the class of the size, cut to the part
        self.assertIn("<figcaption>caption</figcaption>", hero)

    def test_part_hero_says_what_the_check_found_in_its_words(self):
        hero = heroes.part_hero(RENDER_PAGE, "p.brep.json", "the part", "A part.", "caption")
        self.assertIn("<ul><li>Sharp inside corner</li><li>Thin wall</li></ul>", hero)
        # The picture says its own words and its marks say the headings; the list is text for a screen reader too.
        self.assertEqual(["A part."], re.findall(r'aria-label="([^"]*)"', hero))
        self.assertEqual(["Sharp inside corner", "Sharp inside corner", "Thin wall"], re.findall(r"<title>([^<]*)</title>", hero))
        self.assertNotIn("role=", hero[: hero.index("<svg")])

    def test_the_words_of_the_mold_picture_are_those_that_the_page_translates(self):
        svg = RENDER_PAGE.replace("p.brep.json", "undercut.brep.json")
        with mock.patch.object(heroes, "run", return_value=svg), self.assertRaisesRegex(heroes.HeroError, "MOLD_RULES"):
            heroes.moldability_hero("mold")  # the check finds other things: the catalogs would lack them
        with mock.patch.object(heroes, "run", return_value=svg), mock.patch.object(heroes, "mold_found", return_value=["Sharp inside corner", "Thin wall"]):
            self.assertIn(f'aria-label="{heroes.MOLD_LABEL}"', heroes.moldability_hero("mold"))

    def test_part_hero_needs_a_marked_finding(self):
        with self.assertRaises(heroes.HeroError):
            heroes.part_hero(re.sub(r"<g>.*</g>", "", RENDER_PAGE), "p.brep.json", "n", "l", "c")

    def test_the_machinability_part_shows_its_problem_faces(self):
        # The undercut part hides them in its slot; the pocket of this one is open to the corner view.
        self.assertTrue(heroes.MACH_PART.endswith("/sharp_corner.brep.json"))

    def test_part_hero_needs_its_svg(self):
        with self.assertRaises(heroes.HeroError):
            heroes.part_hero("<html><body>no svg</body></html>", "p.brep.json", "n", "l", "c")

    def test_part_hero_needs_the_input_it_names(self):
        with self.assertRaises(heroes.HeroError):
            heroes.part_hero(RENDER_PAGE, "other.brep.json", "n", "l", "c")

    def test_the_words_of_the_small_pictures_are_whole_and_fit(self):
        for thumb, said in ((heroes.nclint_thumb(NC), "G01 X55 Y10. F200. no decimal point: X55"),
                            (heroes.postcheck_thumb(POST), POST["findings"][1]["block"] + " " + POST["findings"][1]["message"])):
            self.assertIn(f'viewBox="0 0 {hero_draw.THUMB_W} ', thumb)
            lines = re.findall(r"<text[^>]*>([^<]*)</text>", thumb)
            for line in lines:
                self.assertLessEqual(len(line) * 7.6 + 6, hero_draw.THUMB_W)
                for word in line.split():
                    self.assertIn(word, [*said.split(), "..."])  # never a part of a word
        self.assertIn("given in this ...", heroes.postcheck_thumb(POST))

    def test_wrap_marks_what_it_leaves_out(self):
        self.assertEqual(["short"], hero_draw.wrap("short"))
        self.assertEqual(["one two three four", "five six ..."], hero_draw.wrap("one two three four five six seveneight nine"))
        self.assertEqual(["..."], hero_draw.wrap("x" * 40))


class IntoPages(unittest.TestCase):
    def test_inject_goes_before_the_first_section(self):
        out = heroes.inject(PAGE, "<figure>x</figure>", "tool")
        self.assertLess(out.index("<figure>"), out.index("<section"))
        self.assertIn("<p class=\"lead\">lead</p>", out)

    def test_inject_replaces_an_earlier_hero(self):
        hero_x = '<figure class="labs-hero">x</figure>'
        hero_y = '<figure class="labs-hero">y</figure>'
        once = heroes.inject(PAGE, hero_x, "tool")
        twice = heroes.inject(once, hero_y, "tool")
        self.assertEqual(once.replace(hero_x, hero_y), twice)
        self.assertEqual(1, twice.count("<figure"))

    def test_inject_needs_a_section(self):
        with self.assertRaises(heroes.HeroError):
            heroes.inject("<html><body>no section</body></html>", "<figure/>", "tool")

    def test_the_start_control_comes_right_after_the_lead(self):
        between = '<p class="examples">e</p>\n<p class="privacy">p</p>\n'
        page = PAGE.replace("<section>", between + '<section>\n<div id="drop"><input id="file"></div>\n<p>more</p>', 1)
        out = heroes.inject(heroes.start_first(page, "tool"), "<figure>x</figure>", "tool")
        order = [out.index(x) for x in ('class="lead"', "<figure>", "<section", 'id="file"', 'class="examples"',
                                        'class="privacy"', "<p>more</p>", "</section>")]
        self.assertEqual(sorted(order), order)
        self.assertEqual(1, out.count('class="privacy"'))
        self.assertEqual(heroes.start_first(page, "tool"), heroes.start_first(heroes.start_first(page, "tool"), "tool"))
        no_file = heroes.start_first(PAGE.replace("<section>", between + "<section>", 1), "tool")
        self.assertLess(no_file.index("<label>"), no_file.index('class="privacy"'))
        self.assertLess(no_file.index('class="privacy"'), no_file.index("</section>"))

    def test_start_first_needs_a_lead(self):
        with self.assertRaises(heroes.HeroError):
            heroes.start_first(PAGE.replace("lead", "x"), "tool")

    def test_the_chooser_of_a_file_fits_a_small_phone(self):
        for crate in ("nclint-web", "postcheck-web"):
            css = (heroes.ROOT / "crates" / crate / "web" / "style.css").read_text(encoding="utf-8")
            self.assertIn(".drop input { max-width: 100%; }", css)

    def test_home_thumb_goes_at_the_start_of_the_line(self):
        out = heroes.home_thumb(HOME, "nclint-web/", "<svg class=\"labs-thumb\"></svg>")
        self.assertIn('<li><svg class="labs-thumb"></svg><a class="tool" href="nclint-web/"', out)

    def test_home_thumb_needs_one_link(self):
        with self.assertRaises(heroes.HeroError):
            heroes.home_thumb(HOME, "support/", "<svg/>")
        with self.assertRaises(heroes.HeroError):
            heroes.home_thumb(HOME + '<li><a class="tool" href="nclint-web/">x</a></li>',
                              "nc-lint-web/", "<svg/>")

    def test_link_css_is_added_once(self):
        once = heroes.link_css(PAGE)
        self.assertIn(f'<link rel="stylesheet" href="{heroes.CSS_NAME}">', once)
        self.assertEqual(once, heroes.link_css(once))


class Check(unittest.TestCase):
    def write_site(self, root: Path) -> None:
        for tool in heroes.TOOLES:
            folder = root / tool
            folder.mkdir(parents=True)
            page = heroes.link_css(heroes.inject(PAGE, '<figure class="labs-hero">x</figure>', tool), "../")
            (folder / "index.html").write_text(page, encoding="utf-8")
        html = heroes.link_css(HOME)
        for tool in heroes.TOOLES:
            html = heroes.home_thumb(html, f"{tool}/", '<svg class="labs-thumb"/>')
        (root / "index.html").write_text(html, encoding="utf-8")
        (root / heroes.CSS_NAME).write_text("/* x */", encoding="utf-8")

    def test_a_complete_site_has_no_problem(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            self.write_site(root)
            self.assertEqual([], heroes.check(root))

    def test_a_missing_picture_is_a_problem(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            self.write_site(root)
            (root / "nclint-web" / "index.html").write_text(PAGE, encoding="utf-8")
            (root / heroes.CSS_NAME).unlink()
            html = (root / "index.html").read_text(encoding="utf-8").replace(
                '<svg class="labs-thumb"/>', "", 1)
            (root / "index.html").write_text(html, encoding="utf-8")
            bad = heroes.check(root)
            self.assertTrue(any("nclint-web" in b for b in bad))
            self.assertTrue(any(heroes.CSS_NAME in b for b in bad))
            self.assertTrue(any("small pictures" in b for b in bad))


if __name__ == "__main__":
    unittest.main()
