# Provenance: hides code, links, file names, issue numbers and app labels of a segment behind tokens, so that a translator cannot change them; our own code (CamCraftLabs#768).
"""`hide` replaces each untouchable span by `⟦n⟧`; `restore` puts the spans back and refuses a lost or doubled token."""

from __future__ import annotations

import re

TOKEN = re.compile(r'⟦(\d+)⟧')
CODE = r'(?P<ticks>`+)(?!`).+?(?<!`)(?P=ticks)(?!`)'
EXTENSIONS = ('md|rs|toml|jsonl|json|nc|ngc|tap|cps|mch|mmg|mpf|camproj|scad|cc|step|stp|stl|obj|dxf|svg|png|jpg|pdf|exe|'
              'zip|txt|tsv|csv|html|js|py|sh|ps1|yml|yaml|log|ini')
# settings.toml, docs/a.md, *.nc, .step; ~/x, ./x and C:\x also without an extension
FILE = (r'(?P<file>(?<![A-Za-z0-9_.~/\\-])(?:'
        r'(?:[A-Za-z]:\\|~/|\.{1,2}/)[A-Za-z0-9_./\\-]*[A-Za-z0-9_]'
        r'|(?:\*(?=\.))?[A-Za-z0-9_./\\-]*\.(?i:%s)(?![A-Za-z0-9_])))' % EXTENSIONS)
SPANS = re.compile('|'.join([
    CODE,
    r'\{\{.*?\}\}', r'\{%.*?%\}', r'\{#[^}]*\}',       # template calls, heading ids
    r'(?<=\])\((?:[^()\s]|\([^()]*\))*(?:\s+"[^"]*")?\)',  # the target of [text](target)
    r'(?<=\])\[[^\]]+\]',                               # the reference of [text][reference]
    r'<(?:https?://|mailto:)[^>]+>', r'</?[A-Za-z][^>]*>', r'<!--.*?-->',
    r'https?://[^\s)\]]*[^\s)\].,;:]',
    FILE,
    r'(?<![A-Za-z0-9_&])#\d+(?![A-Za-z0-9_])',                                # an issue number
    r'\*\*(?P<label>[^*]+)\*\*',                        # bold: hidden only when it is an app label
]))


def ui_label(label: str, ui: dict[str, str]) -> str | None:
    """The label as the app shows it in the target language, None when it is not an app label.

    `ui` maps each English string of the app to the string shown. `A > B` and `A / B` are paths of labels."""
    if label in ui:
        return ui[label]
    for sep in (' > ', ' / '):
        pieces = label.split(sep)
        if len(pieces) > 1 and all(p in ui for p in pieces):
            return sep.join(ui[p] for p in pieces)
    return None


def hide(text: str, ui: dict[str, str]) -> tuple[str, list[str]]:
    """(text with tokens, the spans to put back)."""
    if TOKEN.search(text):
        raise ValueError('the source text has a token of its own: %r' % text[:60])
    spans: list[str] = []

    def one(m: re.Match) -> str:
        span = m.group(0)
        if m.group('label') is not None:
            shown = ui_label(m.group('label'), ui)
            if shown is None:
                # still hide code and links inside the bold text
                inner = SPANS.sub(one, m.group('label'))
                return '**' + inner + '**'
            span = '**' + shown + '**'
        spans.append(span)
        return '⟦%d⟧' % len(spans)

    return SPANS.sub(one, text), spans


def labels(text: str) -> list[str]:
    """The bold texts outside code and links."""
    return [m.group('label') for m in SPANS.finditer(text) if m.group('label') is not None]


def show_labels(text: str, ui: dict[str, str], names: dict[str, str] | None = None) -> str:
    """The text with each bold app label as the app shows it, and each bold text in `names` replaced."""
    def one(m: re.Match) -> str:
        label = m.group('label')
        if label is None:
            return m.group(0)
        return '**%s**' % (ui_label(label, ui) or (names or {}).get(label, label))

    return SPANS.sub(one, text)


def files(text: str) -> list[str]:
    """The file names and paths outside code and links, also those in bold text."""
    out = []
    for m in SPANS.finditer(text):
        if m.group('label') is not None:
            out += files(m.group('label'))
        elif m.group('file') is not None:
            out.append(m.group('file'))
    return out


def fixed_spans(text: str) -> list[str]:
    """The code, links, issue numbers, HTML and template calls of a text, also those in bold text."""
    out = []
    for m in SPANS.finditer(text):
        if m.group('label') is not None:
            out += fixed_spans(m.group('label'))
        elif m.group('file') is None:
            out.append(m.group(0))
    return out


def link_errors(answer: str, spans: list[str]) -> list[str]:
    """Link targets that do not directly follow their `[text]`: the built page would lose the link."""
    errors = []
    for m in TOKEN.finditer(answer):
        n = int(m.group(1))
        if not 1 <= n <= len(spans) or spans[n - 1][0] not in '([':
            continue
        before, depth = answer[:m.start()], 0
        for c in reversed(before if before.endswith(']') else ''):
            depth += (c == ']') - (c == '[')
            if depth == 0:
                break
        if depth or not before.endswith(']'):
            errors.append('link: ⟦%d⟧ does not directly follow its [text]' % n)
    return errors


def token_errors(answer: str, count: int) -> list[str]:
    got = sorted(int(n) for n in TOKEN.findall(answer))
    want = list(range(1, count + 1))
    if got == want:
        return []
    lost = [n for n in want if n not in got]
    extra = sorted({n for n in got if n not in want or got.count(n) > 1})
    return ['tokens: ' + '; '.join(
        (['lost ' + ' '.join('⟦%d⟧' % n for n in lost)] if lost else []) +
        (['unknown or twice ' + ' '.join('⟦%d⟧' % n for n in extra)] if extra else []))]


def restore(answer: str, spans: list[str]) -> str:
    errors = token_errors(answer, len(spans))
    if errors:
        raise ValueError(errors[0])
    return TOKEN.sub(lambda m: spans[int(m.group(1)) - 1], answer)


def has_words(hidden: str) -> bool:
    """False for a segment that is only code, numbers and signs: it is copied, not translated."""
    return bool(re.search(r'[^\W\d_]{2,}', TOKEN.sub('', hidden)))
