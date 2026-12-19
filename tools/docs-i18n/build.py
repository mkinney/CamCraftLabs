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
from pages import NOTICE
from protect import has_words, hide, labels, show_labels, ui_label


def target_path(path: str, lang: str, layout: str) -> str:
    return os.path.join(lang, path) if layout == 'folder' else '%s.%s.md' % (path.removesuffix('.md'), lang)


def linked_ids(pages: dict[str, str]) -> set[str]:
    return {m for text in pages.values() for m in re.findall(r'\]\([^)\s]*#([^)\s]+)\)', text)}


def section_names(text: str, memory: Memory, ui: dict[str, str]) -> dict[str, str]:
    """English heading -> translated heading, for bold references such as `see **Select a die opening** below`.

    A heading that is also an app label is left out: the bold text can be the label."""
    out = {}
    for s in segment.segments(text):
        r = memory.get(s.text) if s.kind == 'heading' and ui_label(s.text, ui) is None else None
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
    """App labels that the built page does not give as the app shows them."""
    shown = Counter(ui_label(label, ui) for s in segment.segments(text) for label in labels(s.text))
    return ['the app label "%s" is there %d times, not %d' % (label, built.count('**%s**' % label), n)
            for label, n in shown.items() if label and built.count('**%s**' % label) < n]


def translate_page(text: str, memory: Memory, ui: dict[str, str], layout: str, linked: set[str]) -> tuple[str, dict]:
    """(translated page, counts). A segment with no record stays English and is counted as missing."""
    count = {'segments': 0, 'missing': 0, 'reviewed': 0}
    names = section_names(text, memory, ui)

    def one(s: segment.Seg) -> str:
        hidden, _ = hide(s.text, ui)
        if not has_words(hidden):
            # only code, numbers and app labels: the labels still change with the language
            return show_labels(s.text, ui)
        count['segments'] += 1
        r = memory.get(s.text)
        if r is None:
            count['missing'] += 1
            return show_labels(s.text, ui)
        count['reviewed'] += r['reviewed'] == 'yes'
        return show_labels(r['text'], ui, names)

    page = _with_ids(text, one, layout, linked)
    if count['reviewed'] < count['segments']:
        page = _with_notice(page, memory)
    return page, count


def _with_ids(text: str, translate, layout: str, linked: set[str]) -> str:
    """The page with its segments translated and the ids of the English headings added."""
    out: list[str] = []
    parts = segment.parse(text)
    for p, after in zip(parts, parts[1:] + ['']):
        if not isinstance(p, segment.Seg):
            out.append(p)
            continue
        done = translate(p)
        if p.kind == 'heading':
            anchor = checks.slug(p.text)
            if layout == 'suffix':
                done += '' if after.lstrip().startswith('{#') else ' {#%s}' % anchor
            elif anchor in linked:
                out.insert(len(out) - 1, '<a id="%s"></a>\n\n' % anchor)
        out.append(done)
    return ''.join(out)


def _with_notice(page: str, memory: Memory) -> str:
    """The notice as a quote: after the front matter, else after the first heading."""
    r = memory.get(NOTICE)
    quote = '> ' + (r['text'] if r else NOTICE) + '\n\n'
    front = re.match(r'\+\+\+\n.*?\n\+\+\+\n\n?', page, re.DOTALL)
    first = front or re.match(r'#[^\n]*\n\n?', page)
    at = first.end() if first else 0
    return page[:at] + quote + page[at:]


def without_notice(page: str, memory: Memory) -> str:
    r = memory.get(NOTICE)
    return page.replace('> ' + (r['text'] if r else NOTICE) + '\n\n', '', 1)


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
                ui: dict[str, str]) -> list[str]:
    """Reads the built files again and compares each with its English page."""
    errors, linked = [], linked_ids(pages)
    for path, text in pages.items():
        name = target_path(path, lang, layout)
        try:
            with open(os.path.join(folder, name), encoding='utf-8') as fh:
                built = fh.read()
        except FileNotFoundError:
            errors.append('%s: the page is not there' % name)
            continue
        try:
            segment.parse(built)
        except segment.SegmentError as e:
            errors.append('%s: %s' % (name, e))
            continue
        english = _with_ids(text, lambda s: show_labels(s.text, ui), layout, linked)
        found = checks.page_errors(english, without_notice(built, memory)) + checks.anchor_errors(built)
        found += reference_errors(text, built, memory, ui) + label_errors(text, built, ui)
        errors += ['%s: %s' % (name, e) for e in found]
    return errors
