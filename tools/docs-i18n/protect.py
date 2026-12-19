# Provenance: hides code, links, issue numbers and app labels of a segment behind tokens, so that a translator cannot change them; our own code (CamCraftLabs#768).
"""`hide` replaces each untouchable span by `⟦n⟧`; `restore` puts the spans back and refuses a lost or doubled token."""

from __future__ import annotations

import re

TOKEN = re.compile(r'⟦(\d+)⟧')
CODE = r'(?P<ticks>`+)(?!`).+?(?<!`)(?P=ticks)(?!`)'
SPANS = re.compile('|'.join([
    CODE,
    r'\{\{.*?\}\}', r'\{%.*?%\}', r'\{#[^}]*\}',       # template calls, heading ids
    r'(?<=\])\((?:[^()\s]|\([^()]*\))*(?:\s+"[^"]*")?\)',  # the target of [text](target)
    r'(?<=\])\[[^\]]+\]',                               # the reference of [text][reference]
    r'<(?:https?://|mailto:)[^>]+>', r'</?[A-Za-z][^>]*>', r'<!--.*?-->',
    r'https?://[^\s)\]]*[^\s)\].,;:]',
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
