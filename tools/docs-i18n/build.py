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
import links
import mdbook
import segment
from additions import INDEX, Additions, index_errors, index_page, target_path
from glossary import Glossary
from links import linked_ids
from memory import Memory
import report
from protect import has_words, hide, labels, show_labels, ui_label

# Headings of a page that are also a name in the app that CamCraft's catalogue does not have. In bold they are that name,
# which the app shows in English, and not a reference to the section: the **Recipes** column of the tool list.
APP_NAMES = frozenset({'Recipes'})


def _unreviewed(text: str, adds: Additions, ui: dict[str, str]) -> bool:
    """True when a segment of the page with words has no reviewed translation: the page needs the notice. On the Labs
    preview a text that the page does not show does not count: no reader can have read it there."""
    hidden = segment.not_shown(text) if adds.target == 'labs' else set()
    found = (adds.memory.get(s.text) for s in segment.segments(text)
             if s.text not in hidden and has_words(hide(s.text, ui)[0]))
    return any(r is None or r['reviewed'] != 'yes' for r in found)


def section_names(text: str, memory: Memory, ui: dict[str, str]) -> dict[str, str]:
    """English heading -> translated heading, for bold references such as `see **Select a die opening** below`.

    A heading that is also an app label or in APP_NAMES is left out: the bold text can be the label."""
    out = {}
    for s in segment.segments(text):
        r = memory.get(s.text) if s.kind == 'heading' and ui_label(s.text, ui) is None else None
        if r and s.text not in APP_NAMES:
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


def shown_text(source: str, text: str, ui: dict[str, str], names: dict[str, str]) -> str:
    """The translation `text` of `source` as the page shows it: app labels and names of sections in the language."""
    # Only the labels of the English text: a translated word can be spelled like another English label
    shown = {label: ui_label(label, ui) for label in labels(source)}
    return show_labels(text, {k: v for k, v in shown.items() if v is not None}, names)


def translate_page(text: str, memory: Memory, ui: dict[str, str], layout: str, linked: set[str],
                   path: str, adds: Additions) -> tuple[str, dict]:
    """(translated page, counts). A segment with no record stays English and is counted as missing."""
    if isinstance(text, segment.Summary):
        return mdbook.translate_summary(text, memory, ui)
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
        return shown_text(s.text, r['text'], ui, names)

    page = _with_ids(text, one, layout, linked)
    return adds.add(page, path, _unreviewed(text, adds, ui)), count


def _with_ids(text: str, translate, layout: str, linked: set[str]) -> str:
    """The page with its segments translated and the ids of the English headings added."""
    out: list[str] = []
    parts = segment.parse(text)
    ids = iter(checks.heading_ids(parts))
    for p in parts:
        if not isinstance(p, segment.Seg):
            out.append(p)
            continue
        done = translate(p)
        if p.kind == 'heading':
            anchor, own = next(ids)
            if layout == 'suffix':
                done += '' if own else ' {#%s}' % anchor
            elif anchor in linked and not own:
                out.insert(len(out) - 1, '<a id="%s"></a>\n\n' % anchor)
        out.append(done)
    return ''.join(out)


def shown(pages: dict[str, str]) -> dict[str, str]:
    """The pages that a reader opens: all but the menu of a book."""
    return {p: t for p, t in pages.items() if not isinstance(t, segment.Summary)}


def write_index(folder: str, pages: dict[str, str], all_adds: list[Additions]) -> None:
    """The first page of a preview, with the translated title of each page."""
    titles: dict[str, dict[str, str]] = {}
    for a in all_adds:
        for path, text in shown(pages).items():
            title = next((s.text for s in segment.segments(text) if s.kind in ('front', 'heading')), path)
            r = a.memory.get(title)
            titles.setdefault(a.lang, {})[path] = r['text'] if r else title
    with open(os.path.join(folder, INDEX), 'w', encoding='utf-8', newline='\n') as fh:
        fh.write(index_page(all_adds, titles))


def check_index(folder: str, pages: dict[str, str], adds: Additions) -> list[str]:
    try:
        with open(os.path.join(folder, INDEX), encoding='utf-8') as fh:
            return index_errors(fh.read(), adds, list(shown(pages)))
    except FileNotFoundError:
        return ['%s: the index is not there' % INDEX]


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


def write_pages(pages: dict[str, str], folder: str, ui: dict[str, str], adds: Additions) -> dict[str, dict]:
    """Writes each page in the language of `adds`: name of the file -> counts."""
    linked, counts = linked_ids(pages), {}
    for path, text in pages.items():
        page, count = translate_page(text, adds.memory, ui, adds.layout, linked, path, adds)
        target = os.path.join(folder, target_path(path, adds.lang, adds.layout))
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(target, 'w', encoding='utf-8', newline='\n') as fh:
            fh.write(page)
        counts[target] = count
    return counts


def on_one_line(built: str, memory: Memory) -> str:
    """The page without the line breaks of a reader, so that its structure can be compared with the English page."""
    parts = report.joined(segment.parse(built), memory.records.values())
    return segment.render(parts, lambda s: checks.one_line(s.text))


def check_pages(pages: dict[str, str], folder: str, lang: str, layout: str, memory: Memory,
                ui: dict[str, str], adds: Additions) -> list[str]:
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
        if isinstance(text, segment.Summary):
            errors += ['%s: %s' % (name, e) for e in mdbook.summary_errors(text, built, ui)]
            continue
        try:
            segment.parse(built)
        except segment.SegmentError as e:
            errors.append('%s: %s' % (name, e))
            continue
        english = _with_ids(text, lambda s: show_labels(s.text, ui), layout, linked)
        bare, found = adds.take_off(built, path, _unreviewed(text, adds, ui))
        found += checks.page_errors(english, on_one_line(bare, memory)) + checks.anchor_errors(built)
        found += reference_errors(text, built, memory, ui) + label_errors(text, built, ui)
        errors += ['%s: %s' % (name, e) for e in found]
    return errors + (check_index(folder, pages, adds) if adds.target == 'labs' else [])


def check_built(pages: dict[str, str], folder: str, ui: dict[str, str], adds: Additions) -> tuple[list[str], int, int]:
    """(errors, links that lead to a translated page, links to a page with no translation) of the built files.

    All that `check` refuses in the pages. `feedback` calls it too, before it stores a text (rendered.py)."""
    lang, project = adds.lang, adds.project
    errors = check_pages(pages, folder, lang, adds.layout, adds.memory, ui, adds)
    lost, good, without = links.check(pages, folder, lang, adds.layout, adds.root)
    errors += lost
    errors += ['the page %s is on the generated list, but the book has it as a source page now: the list is '
               'stale, take the page out of it and translate it' % p for p in sorted(project.generated & set(pages))]
    if mdbook.SUMMARY in pages and project.mdbook:
        errors += ['the menu names %s, which is not in the folder: mdBook stops or writes an empty page' % c
                   for c in mdbook.not_there(pages[mdbook.SUMMARY], os.path.join(folder, lang), project.generated)]
    return errors, good, without
