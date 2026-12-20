# Provenance: what the build adds around a translated page: the work-in-progress banner, the machine translation notice, the "Suggest a change" footer and the index of a preview; our own code (CamCraftLabs#768).
"""The English texts are translated once per language, as segments. A `{{name}}` in them is a token for the translator;
the build puts in the address for each page.

A target says where the pages go. `labs` is a preview: each page starts with the banner, and both footer links open
the issue form of Labs. `project` is the project's own repository: no banner, and the links edit its files.
"""

from __future__ import annotations

import os
import re
from urllib.parse import quote, urlencode

from memory import Memory
from projects import Project

BANNER = ('**Work in progress.** This is a translation preview, not the official documentation. For the real docs, go '
          'to <{{url}}>.')
FOOTER = '**Suggest a change:** [fix the translation]({{translation}}) or [fix the English text]({{content}}).'
TARGETS = ('labs', 'project')
FORM = 'https://github.com/mkinney/CamCraftLabs/issues/new?'  # .github/ISSUE_TEMPLATE/docs-feedback.yml
INDEX = 'index.md'
FRONT = re.compile(r'\+\+\+\n.*?\n\+\+\+\n\n?', re.DOTALL)


def texts(project: Project, target: str) -> tuple[str, ...]:
    """The English texts that each language needs besides the pages."""
    return (project.notice, BANNER, FOOTER) if target == 'labs' else (project.notice, FOOTER)


def target_path(path: str, lang: str, layout: str) -> str:
    return os.path.join(lang, path) if layout == 'folder' else '%s.%s.md' % (path.removesuffix('.md'), lang)


def _after_front(page: str) -> int:
    front = FRONT.match(page)
    return front.end() if front else 0


class Additions:
    def __init__(self, project: Project, target: str, root: str, commit: str, lang: str, layout: str, memory: Memory):
        """`root`: the folder of the English pages in the project's repository; `commit`: the one they are read at."""
        if target not in TARGETS:
            raise ValueError('no target %s' % target)
        self.project, self.target, self.root, self.commit = project, target, root.strip('/'), commit
        self.lang, self.layout, self.memory = lang, layout, memory

    def missing(self) -> int:
        return sum(self.memory.get(t) is None for t in texts(self.project, self.target))

    def _native(self, text: str) -> str:
        r = self.memory.get(text)
        return r['text'] if r else text

    def notice(self, path: str) -> str:
        url = self.project.official(self.root, path)
        return '> ' + self._native(self.project.notice).replace('{{url}}', url) + '\n\n'

    def banner_line(self, url: str) -> str:
        return self._native(BANNER).replace('{{url}}', url)

    def banner(self, path: str) -> str:
        """In the language of the page and in English; empty for the project's own repository."""
        if self.target != 'labs':
            return ''
        url = self.project.official(self.root, path)
        return '> %s\n>\n> %s\n\n' % (self.banner_line(url), BANNER.replace('{{url}}', url))

    def links(self, path: str) -> tuple[str, str]:
        """(fix the translation, fix the English text)."""
        if self.target == 'project':
            edit = 'https://github.com/%s/edit/main/%s/' % (self.project.repo, self.root)
            return edit + quote(target_path(path, self.lang, self.layout)), edit + quote(path)
        return self._form(path, 'translation'), self._form(path, 'English text')

    def _form(self, path: str, what: str) -> str:
        """The issue form of Labs, filled in; the names are the ids of its fields."""
        return FORM + urlencode({
            'template': 'docs-feedback.yml',
            'title': 'docs %s: %s %s (%s)' % (what, self.project.name, path, self.lang),
            'what': what,
            'page': '%s: %s/%s' % (self.project.name, self.root, path),
            'language': self.lang,
            'commit': self.commit}, quote_via=quote, safe='')

    def footer(self, path: str) -> str:
        translation, content = self.links(path)
        text = self._native(FOOTER).replace('{{translation}}', translation).replace('{{content}}', content)
        return '\n---\n\n' + text + '\n'

    def add(self, page: str, path: str, notice: bool) -> str:
        if notice:
            heading = re.match(r'#[^\n]*\n\n?', page)
            at = _after_front(page) or (heading.end() if heading and not self.project.notice_first else 0)
            page = page[:at] + self.notice(path) + page[at:]
        at = _after_front(page)
        return page[:at] + self.banner(path) + page[at:] + self.footer(path)

    def take_off(self, built: str, path: str, notice: bool) -> tuple[str, list[str]]:
        """(the page as it was before `add`, what is not there)."""
        errors, at = [], _after_front(built)
        banner, footer, quoted = self.banner(path), self.footer(path), self.notice(path)
        if built.startswith(banner, at):
            built = built[:at] + built[at + len(banner):]
        else:
            errors.append('the page does not start with its work-in-progress banner')
        if built.endswith(footer):
            built = built.removesuffix(footer)
        else:
            errors.append('the "Suggest a change" footer is missing, or it names another page or commit')
        if quoted in built:
            built = built.replace(quoted, '', 1)
        elif notice:
            errors.append('the machine translation notice is missing')
        return built, errors


def index_page(all_adds: list[Additions], titles: dict[str, dict[str, str]]) -> str:
    """The first page of a preview: the banner in each language and in English, then the pages of each language.

    `titles`: language -> page path -> translated title."""
    project = all_adds[0].project
    lines = [a.banner_line(project.home) for a in all_adds] + [BANNER.replace('{{url}}', project.home)]
    out = '> ' + '\n>\n> '.join(lines) + '\n\n# %s docs: translation preview\n' % project.title
    for a in all_adds:
        out += '\n## %s\n\n' % a.lang
        out += ''.join('- [%s](%s)\n' % (re.sub(r'([\[\]])', r'\\\1', title),
                                         quote(target_path(path, a.lang, a.layout).replace(os.sep, '/')))
                       for path, title in titles[a.lang].items())
    return out


def index_errors(text: str, a: Additions, pages: list[str]) -> list[str]:
    """What the index lacks for one language. It may have more languages and pages than this run has."""
    head = text.split('\n\n', 1)[0].split('\n>\n')
    home = a.project.home
    errors = []
    if '> ' + a.banner_line(home) not in head or '> ' + BANNER.replace('{{url}}', home) not in head:
        errors.append('%s: it does not start with the work-in-progress banner in %s and English' % (INDEX, a.lang))
    errors += ['%s: no link to %s' % (INDEX, name) for name in (target_path(p, a.lang, a.layout) for p in pages)
               if '](%s)' % quote(name.replace(os.sep, '/')) not in text]
    return errors
