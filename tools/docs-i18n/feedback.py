# Provenance: takes a "Suggest a change" issue of a translated page back into the translation memory; our own code (CamCraftLabs#768).
"""The issue is text from anybody on the internet. It is read from a file, it only says which segment is meant and what
its new text may be, and nothing is stored until a person has seen the result and runs the command with `--accept`."""

from __future__ import annotations

import json
import re
import unicodedata
from collections import Counter
from dataclasses import dataclass
from difflib import SequenceMatcher

import build
import checks
import report
import segment
from glossary import Glossary
from jobs import walk
from memory import Memory, key
from protect import SPANS, has_words, hide, labels, ui_label

# id of a field in .github/ISSUE_TEMPLATE/docs-feedback.yml -> its label, the heading in the issue; a test compares them
FIELDS = {'what': 'What to fix', 'page': 'Page', 'language': 'Language', 'commit': 'Source commit',
          'paragraph': 'The paragraph, as it is now', 'suggestion': 'Your suggestion'}
EMPTY = '_No response_'
MARKER = re.compile(r'\s*(?:(?:#{1,6}|[-*+]|\d{1,9}[.)]|>)\s+)+')  # of a heading, list item or quote, copied with it
JOINERS = '\u200c\u200d'  # Persian and the Indic languages need them: shown as codes, not refused
# What Unicode lists as "default ignorable" (DerivedCoreProperties.txt) outside the categories that `unsafe` names:
# the grapheme joiner, the Hangul and Khmer fillers and the variation selectors; and the empty Braille cell.
BLANK = re.compile('[\u034f\u115f\u1160\u17b4\u17b5\u180b-\u180f\u2800\u3164\ufe00-\ufe0f\uffa0\U000e0100-\U000e01ef]')


@dataclass
class Place:
    """A segment of the page that the issue names, with its translation."""
    seg: segment.Seg
    record: dict
    pairs: list[tuple[str, str]]   # each bold text of the record: (as the page shows it, as the memory is to hold it)
    text: str                      # as the page shows it, in Markdown


def read_issue(path: str) -> tuple[str, dict[str, str]]:
    """(issue number, field id -> text) of a file that `gh issue view N --json number,body` wrote, from either form:
    docs-feedback.yml, or docs-wrong-translation.yml (report.py), which has a field for the id of the segment."""
    def unique_fields(pairs):
        fields = {}
        for name, value in pairs:
            if name in fields:
                raise ValueError('%s: duplicate feedback field %r' % (path, name))
            fields[name] = value
        return fields

    try:
        with open(path, encoding='utf-8') as fh:
            data = json.load(fh, object_pairs_hook=unique_fields)
    except json.JSONDecodeError as e:
        raise ValueError('%s: invalid feedback JSON at line %d column %d: %s' %
                         (path, e.lineno, e.colno, e.msg)) from e
    except UnicodeDecodeError as e:
        raise ValueError('%s: feedback file is not valid UTF-8' % path) from e
    except RecursionError as e:
        raise ValueError('%s: feedback JSON nesting exceeds the parser limit; '
                         'export the issue again with `gh issue view N --json number,body`' % path) from e
    if not isinstance(data, dict) or not isinstance(data.get('body'), str) or type(data.get('number')) is not int:
        raise ValueError('%s: expected a string body and a positive integer issue number from '
                         '`gh issue view N --json number,body`' % path)
    if data['number'] <= 0:
        raise ValueError('%s: expected a positive integer issue number' % path)
    body, at, starts = data['body'].replace('\r\n', '\n'), 0, []
    flagged = body.lstrip().startswith('### %s\n' % report.FIELDS['page'])  # each form has its own first field
    fields = report.FIELDS if flagged else FIELDS
    for label in fields.values():
        m = re.compile(r'^### %s[ \t]*$' % re.escape(label), re.MULTILINE).search(body, at)
        if not m:
            raise ValueError('issue %d: no field "%s"; it is not from the docs feedback form' % (data['number'], label))
        starts.append(m)
        at = m.end()
    ends = [m.start() for m in starts[1:]] + [len(body)]
    found = {name: body[m.end():end].strip() for name, m, end in zip(fields, starts, ends)}
    given = {name: '' if text == EMPTY else text for name, text in found.items()}
    for name in ('paragraph', 'suggestion'):  # both are copied from the page, in both forms
        given[name] = report.without_flags(given[name]).strip()
    if flagged:
        if given['segment'] and not report.SEGMENT.fullmatch(given['segment']):
            raise ValueError('issue %d: "%s" is not the id of a segment' % (data['number'], printable(given['segment'])))
        if not given['segment'] and not given['paragraph']:
            raise ValueError('issue %d names no segment and no sentence: ask which text is wrong' % data['number'])
        given = {'what': 'translation', 'commit': '', **given}
    return str(data['number']), given


def page_of(field: str, project: str, root: str, pages: dict[str, str]) -> str:
    """The page below `--path` that the field `Page` names."""
    start = '%s: %s/' % (project, root)
    if not field.startswith(start):
        raise ValueError('the issue is about "%s", not about a page of "%s": use its --project and --path' % (
            printable(field), start))
    path = field.removeprefix(start)
    if path not in pages:
        raise ValueError('there is no page %s now' % printable(path))
    return path


def printable(text: str) -> str:
    """The text with each character as a code that a person does not see, or that changes the terminal or the order."""
    return ''.join(('\\u%04x' if ord(c) < 0x10000 else '\\U%08x') % ord(c) if unsafe(c) or c in JOINERS else c
                   for c in text)


def unsafe(c: str) -> bool:
    """Control, format (also direction), surrogate, private and unassigned characters, line separators and blanks."""
    return c not in JOINERS and (unicodedata.category(c)[0] == 'C' or unicodedata.category(c) in ('Zl', 'Zp')
                                 or BLANK.match(c) is not None)


def plain(text: str) -> str:
    """What a reader sees and copies: no marks, no link targets, one space between words."""
    text = re.sub(r'(?<=\])(?:\((?:[^()\s]|\([^()]*\))*(?:\s+"[^"]*")?\)|\[[^\]]*\])', '', MARKER.sub('', text, count=1)
                  if MARKER.match(text) else text)
    text = re.sub(r'</?[A-Za-z][\w-]*(?:\s[^>]*)?/?>|\\(?=[!-/:-@\[-`{-~\n])|[*`\[\]<>]', '', text)
    return ' '.join(text.split())


def app_labels(source: str, ui: dict[str, str]) -> Counter:
    return Counter(label for label in labels(source) if ui_label(label, ui) is not None)


def label_pairs(source: str, record: str, text: str, ui: dict[str, str]) -> list[tuple[str, str]]:
    """The `pairs` of a place. The first pilot records have some app labels in the language: these get the English."""
    lost = app_labels(source, ui) - Counter(labels(record))
    out = []
    for shown, held in zip(labels(text), labels(record)):
        english = next((label for label in lost.elements() if ui_label(label, ui) == held), None)
        if english is not None:
            lost[english] -= 1
        out.append((shown, held if english is None else english))
    return out


def places(path: str, pages: dict[str, str], memory: Memory, ui: dict[str, str], extra: tuple[str, ...],
           url: str) -> list[Place]:
    """Each translated text of the page once, also the banner, the notice and the footer."""
    names, out, seen = build.section_names(pages[path], memory, ui), [], set()
    for _, _, s in walk({path: pages[path]}, extra):
        r = memory.get(s.text)
        if r is None or r['hash'] in seen or not has_words(hide(s.text, ui)[0]):
            continue
        seen.add(r['hash'])
        text = build.shown_text(s.text, r['text'], ui, names)
        out.append(Place(s, r, label_pairs(s.text, r['text'], text, ui), text.replace('{{url}}', url)))
    return out


def find(paragraph: str, found: list[Place]) -> list[Place]:
    """The places with this text; when there is none, those that have it as a part."""
    want = plain(paragraph)
    if not want:
        return []
    return ([p for p in found if plain(p.text) == want]
            or [p for p in found if want in plain(p.text)])


def nearest(paragraph: str, found: list[Place]) -> Place | None:
    """The most similar place, for the message when no place has the text."""
    want = plain(paragraph)
    return max(found, key=lambda p: SequenceMatcher(None, want, plain(p.text), autojunk=False).ratio(), default=None)


def whole(paragraph: str, suggestion: str, place: Place) -> str:
    """The new text of the whole segment. Raises when the issue gives only a part that cannot be put in its place."""
    suggestion = suggestion.strip()
    if MARKER.match(suggestion) and not MARKER.match(place.text):
        suggestion = MARKER.sub('', suggestion, count=1)
    if plain(paragraph) in ('', plain(place.text)):  # '': the issue names the segment by its id
        return suggestion
    if place.text.count(paragraph.strip()) != 1:
        raise ValueError('the issue has only a part of the paragraph; write the whole new paragraph to a file and give '
                         'it with --text')
    return place.text.replace(paragraph.strip(), suggestion)


def stored(text: str, place: Place, url: str) -> str:
    """The text as the memory holds it: app labels and names of sections in English, `{{url}}` for the address."""
    left = list(place.pairs)

    def one(m: re.Match) -> str:
        pair = next((p for p in left if p[0] == m.group('label')), None)
        if pair is None:
            return m.group(0)
        left.remove(pair)
        return '**%s**' % pair[1]

    text = SPANS.sub(one, text)
    return text.replace(url, '{{url}}') if '{{url}}' in place.seg.text else text


def errors(place: Place, text: str, kinds: list[str], ui: dict[str, str]) -> list[str]:
    """What refuses the new text: the checks of a machine translation, the app labels, and hidden characters."""
    if set(kinds) == {'paragraph'}:
        text = checks.one_line(text)  # a reader may break a paragraph into lines; a machine translation may not
    out = checks.text_errors(place.seg.text, text, *kinds)
    fixed = app_labels(place.seg.text, ui)
    here = Counter(label for label in labels(text) if label in fixed)
    out += checks.diff('app labels', fixed, here)
    hidden = sorted({'U+%04X' % ord(c) for c in text if unsafe(c)})
    return out + (['characters that a reader does not see: ' + ', '.join(hidden)] if hidden else [])


def violations(place: Place, text: str, other: list[str], ui: dict[str, str], glossary: Glossary) -> list[str]:
    english, native = checks.without_kept_labels(hide(place.seg.text, ui)[0], text)
    return glossary.violations(english, checks.drop_spans(native), other)


def uses(h: str, pages: dict[str, str], extra: tuple[str, ...]) -> tuple[list[str], list[str]]:
    """(the pages that have this segment, its kinds of place). All pages have the texts that the build adds."""
    if h in map(key, extra):
        return list(pages), ['paragraph']
    found = [(path, s.kind) for path, _, s in walk(pages, ()) if key(s.text) == h]
    return list(dict.fromkeys(p for p, _ in found)), list(dict.fromkeys(k for _, k in found))
