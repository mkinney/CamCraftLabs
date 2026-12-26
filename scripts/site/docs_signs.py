"""Signed numbers, coordinates and ranges in the Arabic guide read from left to right (CamCraftLabs#768).

Provenance: our own code, from the behaviour that Unicode Standard Annex #9 (the bidirectional algorithm) gives a sign in
text that goes from right to left: a browser shows "-0.375" as "0.375-", "+X" as "X+" and "-90..90" as "90..90-". For a
machinist that is another value or an unclear one. `<bdi dir="ltr">` keeps each such text together and in its own order.
The Hebrew translation has an invisible left-to-right mark in its texts instead, so Hebrew is not in LANGS.
"""

from __future__ import annotations

import re

LANGS = {"ar"}
NUMBER = r"\d+(?:[.,]\d+)*"
VALUE = rf"(?:[-+\u2212\u00b1](?:{NUMBER}|[A-CU-Z](?![A-Za-z0-9_-]))|{NUMBER})"
# ASCII letters only: Arabic writes "and" directly before the sign.
# One value, or more with only a separator between them: `(-20, 0)`, `-90..90`, `3+1`, `1/8`, `+X, -Y, +Z`.
RUN = re.compile(rf"(?<![A-Za-z0-9_.,/#+\u2212\u00b1\u200e-]){VALUE}(?:(?:\.\.|, ?| ?/ ?| x |[-+\u2013]){VALUE})*")
CODE_OR_TAG = re.compile(r"(<(pre|code|bdi)\b.*?</\2>|<[^>]*>)", re.S)


def isolate(text: str) -> str:
    """TEXT, which has no tag, with each run marked. A number alone with no sign needs nothing."""
    return RUN.sub(lambda m: m[0] if re.fullmatch(NUMBER, m[0]) else f'<bdi dir="ltr">{m[0]}</bdi>', text)


def put(html: str, lang: str) -> str:
    """The article HTML in LANG with its signs in place; code is left to right by the style and stays as it is."""
    if lang not in LANGS:
        return html
    out, at = [], 0
    for m in CODE_OR_TAG.finditer(html):
        out += [isolate(html[at:m.start()]), m[0]]
        at = m.end()
    return "".join([*out, isolate(html[at:])])
