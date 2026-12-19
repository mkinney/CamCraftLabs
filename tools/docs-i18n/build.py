# Provenance: writes the translated pages from the memory and checks them against the English pages; our own code (CamCraftLabs#768).
"""Layouts: `folder` gives `<out>/<lang>/<path>.md`, `suffix` gives `<out>/<path>.<lang>.md`.

Heading ids: a link to `#english-heading` must still find its heading. In the `suffix` layout (Zola) each heading gets
`{#id}`; in the `folder` layout (GitHub) a linked heading gets `<a id>` on the line above it.
"""

from __future__ import annotations

import os
import re
from collections import Counter

import checks
import segment
from glossary import Glossary
from memory import Memory
from projects import CAMCRAFT, Project
from protect import has_words, hide, ui_label


def _records(text: str, memory: Memory) -> list[dict]:
    return [r for r in map(memory.get, (s.text for s in segment.segments(text))) if r]


def target_path(path: str, lang: str, layout: str) -> str:
    return os.path.join(lang, path) if layout == 'folder' else '%s.%s.md' % (path.removesuffix('.md'), lang)


def linked_ids(pages: dict[str, str]) -> set[str]:
    return {m for text in pages.values() for m in re.findall(r'\]\([^)\s]*#([^)\s]+)\)', text)}


def section_names(text: str, memory: Memory, ui: dict[str, str]) -> dict[str, str]:
    """English heading -> translated heading, for bold references such as `see **Select a die opening** below`.

    A heading that is also an app label is left out: the bold text can be the label."""
    out = {}
    for s in segment.segments(text):
        r = memory.get(s.text) if s.kind == 'heading' and s.text not in ui else None
        if r:
            out[s.text] = r['text']
    return out


def reference_errors(text: str, built: str, memory: Memory, ui: dict[str, str]) -> list[str]:
    """Bold references to a section of the page that do not give the translated heading."""
    errors = []
    for name, native in section_names(text, memory, ui).items():
        want = len(re.findall(re.escape('**%s**' % name), ' '.join(s.text for s in segment.segments(text))))
        if built.count('**%s**' % native) < want:
            errors.append('the reference to the section "%s" does not give its translated heading' % name)
    return errors


def label_errors(text: str, built: str, ui: dict[str, str]) -> list[str]:
    """Bold app labels that the page does not show as the app does. The memory keeps the label of the day of the
    translation, so a new or newly read catalogue text is found here."""
    bold = re.compile(r'\*\*([^*]+)\*\*')
    want = Counter(filter(None, (ui_label(b, ui) for s in segment.segments(text) for b in bold.findall(s.text))))
    lost = want - Counter(b for s in segment.segments(built) for b in bold.findall(s.text))
    return ['the app label "%s" is not on the page as the app shows it' % b for b in sorted(lost)]


def translate_page(text: str, memory: Memory, ui: dict[str, str], layout: str, linked: set[str],
                   path: str = '', project: Project = CAMCRAFT) -> tuple[str, dict]:
    """(translated page, counts). A segment with no record stays English and is counted as missing."""
    count = {'segments': 0, 'missing': 0, 'reviewed': 0}
    names = section_names(text, memory, ui)

    def one(s: segment.Seg) -> str:
        hidden, _ = hide(s.text, ui)
        if not has_words(hidden):
            # only code, numbers and app labels: the labels still change with the language
            return re.sub(r'\*\*([^*]+)\*\*', lambda m: '**%s**' % ui.get(m.group(1), m.group(1)), s.text)
        count['segments'] += 1
        r = memory.get(s.text)
        if r is None:
            count['missing'] += 1
            return s.text
        count['reviewed'] += r['reviewed'] == 'yes'
        return re.sub(r'\*\*([^*]+)\*\*', lambda m: '**%s**' % names.get(m.group(1), m.group(1)), r['text'])

    out: list[str] = []
    for p in segment.parse(text):
        if not isinstance(p, segment.Seg):
            out.append(p)
            continue
        done = one(p)
        if p.kind == 'heading':
            anchor = checks.slug(p.text)
            if layout == 'suffix':
                done += ' {#%s}' % anchor
            elif anchor in linked:
                out.insert(len(out) - 1, '<a id="%s"></a>\n\n' % anchor)
        out.append(done)
    page = ''.join(out)
    if count['reviewed'] < count['segments']:
        page = _with_notice(page, memory, project, path)
    return page, count


def _quote(memory: Memory, project: Project, path: str) -> str:
    r = memory.get(project.notice)
    return '> ' + project.notice_for(r['text'] if r else project.notice, path) + '\n\n'


def _with_notice(page: str, memory: Memory, project: Project, path: str) -> str:
    """The notice as a quote: first on the page, or after the front matter, else after the first heading."""
    quote = _quote(memory, project, path)
    if project.notice_first:
        return quote + page
    front = re.match(r'\+\+\+\n.*?\n\+\+\+\n\n?', page, re.DOTALL)
    first = front or re.match(r'#[^\n]*\n\n?', page)
    at = first.end() if first else 0
    return page[:at] + quote + page[at:]


def without_additions(page: str, memory: Memory, project: Project = CAMCRAFT, path: str = '') -> str:
    """The page as it was before the notice and the heading ids were added."""
    page = page.replace(_quote(memory, project, path), '', 1)
    return re.sub(r'(?m)^(#{1,6} .*) \{#[^}\n]*\}$', r'\1', re.sub(r'<a id="[^"]*"></a>\n\n', '', page))


def glossary_report(pages: dict[str, str], memory: Memory, ui: dict[str, str], glossary: Glossary) -> dict:
    """Uses of enforced terms: ok, declared as another sense, and the violations with their segment."""
    out: dict = {'uses': 0, 'ok': 0, 'other_sense': 0, 'violations': []}
    seen = set()
    for path, text in pages.items():
        for s in segment.segments(text):
            r = memory.get(s.text)
            if r is None or r['hash'] in seen:
                continue
            seen.add(r['hash'])
            hidden, _ = hide(s.text, ui)
            english, native = checks.without_kept_labels(hidden, r['text'])
            terms = glossary.enforced(english)
            bad = glossary.violations(english, checks.drop_spans(native), r['other_sense'])
            declared = [t for t in terms if t in r['other_sense']]
            out['uses'] += len(terms)
            out['other_sense'] += len(declared)
            out['ok'] += len(terms) - len(declared) - len(bad)
            out['violations'] += [{'page': path, 'hash': r['hash'], 'term': t} for t in bad]
    return out


def check_pages(pages: dict[str, str], folder: str, lang: str, layout: str, memory: Memory,
                ui: dict[str, str], project: Project = CAMCRAFT) -> list[str]:
    """Reads the built files again and compares each with its English page."""
    errors = []
    for path, text in pages.items():
        name = target_path(path, lang, layout)
        try:
            with open(os.path.join(folder, name), encoding='utf-8') as fh:
                built = fh.read()
        except FileNotFoundError:
            errors.append('%s: the page is not there' % name)
            continue
        found = checks.page_errors(text, without_additions(built, memory, project, path)) + checks.anchor_errors(built)
        if _quote(memory, project, path) not in built and any(r['reviewed'] != 'yes' for r in _records(text, memory)):
            found.append('the machine translation notice is missing')
        found += reference_errors(text, built, memory, ui) + label_errors(text, built, ui)
        errors += ['%s: %s' % (name, e) for e in found]
    return errors
