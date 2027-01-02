#!/usr/bin/env python3
# Provenance: the word catalogs of the tool pages: list, check and build; our own code (CamCraftLabs#1676).
"""The words of the tool pages in each language (crates/<page>/locales).

  page_texts.py check [<language>]        each text has its entry in each language, and no entry is left over
  page_texts.py tidy                      writes each file again, one line for an entry, in the order of the page
  page_texts.py list <page>               the English texts of a page, by file, as JSON
  page_texts.py build <page> <folder>     writes page-<language>.json for the built page (build.sh)

<page> is machinability-web or moldability-web. English is the source and the key: a text is written once, in
index.html, in a script or in what the site build adds (scripts/site), and its translations stand in crates/<page>/locales/<file>/<language>.json:
shared (both pages), page, presses (the table of the presses) and sketches. from-plugin.json names the texts
that the plugins have already, {English: id}: they are taken from there. README.md has the rest.
"""

from __future__ import annotations

import importlib.util
import json
import re
import sys
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(Path(__file__).parent), str(ROOT / 'scripts/plugin-text'), str(ROOT / 'scripts/site')]

import build_site  # noqa: E402
import catalog_jobs  # noqa: E402
import heroes  # noqa: E402
import sitelib  # noqa: E402
import topbar  # noqa: E402
from find_texts import html_texts, read, script_texts, sketch_phrases  # noqa: E402
from plugin_words import catalogs  # noqa: E402

CRATES = ROOT / 'crates'
PAGES = {
    'machinability-web': {'pictures': 'machinability', 'files': ('shared', 'page', 'sketches')},
    'moldability-web': {'pictures': 'mold', 'files': ('shared', 'page', 'presses', 'sketches')},
}
SHARED = 'machinability-web'
# The design reader's own folder: it gets t() from the page (design-step.js).
READER = CRATES / 'machinability-sc/web/design.js'
MARK = '<!-- PRESSES: build.sh puts the table of presses.py here -->'
# The forms that a count needs (Intl.PluralRules, whole numbers); every other language has one and other.
FORMS = {'ar': ('zero', 'one', 'two', 'few', 'many', 'other'), 'cs': ('one', 'few', 'other'), 'ja': ('other',), 'ko': ('other',),
         'pl': ('one', 'few', 'many'), 'ro': ('one', 'few', 'other'), 'ru': ('one', 'few', 'many'), 'uk': ('one', 'few', 'many'),
         'zh-CN': ('other',)}
# Here "one" is for the number 1 alone, so its text can do without the number; in Russian it is for 21 too.
SAYS_ONE = {'zero', 'one', 'two'}
TAGS = re.compile(r'</?\d+/?>')


def forms(language: str) -> tuple[str, ...]:
    return FORMS.get(language, ('one', 'other'))


def scripts(page: str) -> list[Path]:
    """The scripts that the built page has, by the names in its build.sh."""
    build = read(CRATES / page / 'build.sh')
    own = [CRATES / page / 'web' / name for name in re.findall(r'/web/([\w-]+\.js)"?\s', build)]
    shared = re.search(r'^for f in ([\w -]+); do$', build, re.M)
    return own + [CRATES / SHARED / 'web' / (name + '.js') for name in (shared[1].split() if shared else [])] + [READER]


def presses() -> str:
    spec = importlib.util.spec_from_file_location('presses', CRATES / 'moldability-web/presses.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.html_table(module.presses())


def site(page: str) -> str:
    """What the build of the site adds to the page (CamCraftLabs#1704): the bar, its line, its picture and the build commit."""
    tool = page.removesuffix('-web')
    picture = heroes.strip_hero(tool) if tool in heroes.STRIPS else heroes.part_figure(
        '<svg aria-label=""></svg>', heroes.mold_found(), heroes.MOLD_LABEL, heroes.MOLD_CAPTION)
    return topbar.render(Path(tool, 'index.html'), topbar.web_tools()) + build_site.top_of_page(tool) + picture + sitelib.build_line('0' * 40)


@lru_cache(maxsize=None)
def collect(page: str) -> tuple[dict[str, list[str]], dict[str, str], list[str]]:
    """({file: texts}, {counted text: its text for one}, lines of a script that go around the catalog)."""
    texts, counts, wrong = html_texts(read(CRATES / page / 'web/index.html').replace(MARK, '')), {}, []
    for path in scripts(page):
        found, counted, around = script_texts(read(path))
        texts += [*found, *counted]
        counts |= counted
        wrong += ['%s: %s' % (path.name, line) for line in around]
    texts += html_texts(site(page))
    out = {'page': texts}
    if page == 'moldability-web':
        out['presses'] = html_texts(presses())
    pictures = sorted((ROOT / 'data' / PAGES[page]['pictures'] / 'pictures').glob('*.svg'))
    out['sketches'] = [p for path in pictures for p in sketch_phrases(read(path))]
    seen: set[str] = set()
    for name, rows in out.items():
        out[name] = [x for x in dict.fromkeys(rows) if x not in seen]
        seen |= set(out[name])
    return out, counts, wrong


def split(page: str) -> tuple[dict[str, list[str]], dict[str, str], list[str]]:
    """collect(), with the texts that both pages have in the file `shared`."""
    own, counts, wrong = collect(page)
    other = {x for rows in collect(next(p for p in PAGES if p != page))[0].values() for x in rows}
    both = [x for rows in own.values() for x in rows if x in other]
    return {'shared': both, **{f: [x for x in rows if x not in other] for f, rows in own.items()}}, counts, wrong


def folder(page: str, name: str) -> Path:
    return CRATES / (SHARED if name == 'shared' else page) / 'locales' / name


@lru_cache(maxsize=None)
def from_plugin() -> dict[str, str]:
    return json.loads(read(CRATES / SHARED / 'locales/from-plugin.json'))


def languages(page: str) -> list[str]:
    """The languages of the page's list, without English."""
    select = re.search(r'<select id="language".*?</select>', read(CRATES / page / 'web/index.html'), re.S)[0]
    return [x for x in re.findall(r'<option value="([\w-]+)"', select) if x != 'en']


def entries(page: str, language: str) -> dict[str, object]:
    """Every entry of a page in a language: its own files, then the texts of the plugins."""
    out: dict[str, object] = {}
    for name in PAGES[page]['files']:
        path = folder(page, name) / (language + '.json')
        out |= json.loads(read(path)) if path.is_file() else {}
    return out | {english: plugin_entry(text_id, language) for english, text_id in from_plugin().items() if plugin_entry(text_id, language)}


def plugin_entry(text_id: str, language: str) -> object:
    """The plugin's entry for a text, or None: its languages are not always those of the page. The id of a
    counted text ends in .other; each form that the language needs must be there."""
    def one(text_id):
        return catalogs().get(text_id, ('', {}))[1].get(language)

    if not text_id.endswith('.other') or text_id[:-5] + 'one' not in catalogs():
        return one(text_id)
    found = {form: one(text_id[:-5] + form) for form in forms(language)}
    return found if all(found.values()) else None


def wrong_entry(english: str, one: str | None, entry: object, language: str) -> list[str]:
    """What is wrong with one entry. `one`: the text for one thing, of a counted text."""
    if one is None:
        if not isinstance(entry, str):
            return ['must be a text']
        out = catalog_jobs.errors(english, entry)
        if sorted(TAGS.findall(english)) != sorted(TAGS.findall(entry)):
            out.append('the <1> marks differ')
        return out
    if not isinstance(entry, dict) or set(entry) != set(forms(language)):
        return ['must have the forms ' + ', '.join(forms(language))]
    out = []
    for form, text in entry.items():
        alone = form in SAYS_ONE and language not in ('ru', 'uk') and '{n}' not in text
        like = one if form == 'one' and '{n}' not in one and alone else english
        out += ['%s: %s' % (form, x) for x in catalog_jobs.errors(like.replace('{n}', '').strip() if alone else like, text)]
    return out


def check(page: str, only: str | None = None) -> list[str]:
    texts, counts, out = split(page)
    out = ['%s: shows a text that is not in t(): %s' % (page, line) for line in out]
    plugin = from_plugin()
    for english, text_id in plugin.items():
        if catalogs().get(text_id, ('',))[0] != english:
            out.append('from-plugin.json: %s does not say "%s"' % (text_id, english))
    for language in [x for x in languages(page) if only in (None, x)]:
        have = entries(page, language)
        for name in PAGES[page]['files']:
            path = folder(page, name) / (language + '.json')
            own = json.loads(read(path)) if path.is_file() else {}
            at = '%s %s/%s' % (page, name, language)
            out += ['%s: no entry for "%s"' % (at, x) for x in texts[name] if x not in have]
            out += ['%s: no text of the page is "%s"' % (at, x) for x in own if x not in texts[name]]
            out += ['%s: the plugin has "%s" (from-plugin.json)' % (at, x) for x in own if x in plugin and plugin_entry(plugin[x], language)]
            for english in texts[name]:
                if english in own:
                    out += ['%s: "%s": %s' % (at, english, x) for x in wrong_entry(english, counts.get(english), own[english], language)]
    return out


def build(page: str, target: Path) -> None:
    texts, _, _ = split(page)
    order = [x for rows in texts.values() for x in rows]
    for language in languages(page):
        have = entries(page, language)
        body = json.dumps({x: have[x] for x in order if x in have}, ensure_ascii=False, separators=(',', ':'))
        (target / ('page-%s.json' % language)).write_text(body + '\n', encoding='utf-8')


def tidy() -> None:
    for page in PAGES:
        texts, _, _ = split(page)
        for name, rows in texts.items():
            for path in folder(page, name).glob('*.json'):
                own = json.loads(read(path))
                lines = ['%s: %s' % (json.dumps(x, ensure_ascii=False), json.dumps(own[x], ensure_ascii=False))
                         for x in [*rows, *sorted(set(own) - set(rows))] if x in own]
                path.write_text('{\n' + ',\n'.join(lines) + '\n}\n', encoding='utf-8')


def main(argv: list[str]) -> int:
    if argv == ['tidy']:
        tidy()
        return 0
    if argv[:1] == ['check'] and len(argv) < 3:
        problems = list(dict.fromkeys(x for page in PAGES for x in check(page, *argv[1:])))
        print('\n'.join(problems) or 'every text of the pages has its entry in every language')
        return 1 if problems else 0
    if len(argv) == 2 and argv[0] == 'list' and argv[1] in PAGES:
        print(json.dumps(split(argv[1])[0], ensure_ascii=False, indent=1))
        return 0
    if len(argv) == 3 and argv[0] == 'build' and argv[1] in PAGES:
        build(argv[1], Path(argv[2]))
        return 0
    raise SystemExit(__doc__)


if __name__ == '__main__':
    raise SystemExit(main(sys.argv[1:]))
