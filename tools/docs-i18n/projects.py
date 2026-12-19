# Provenance: what differs between the projects whose docs the pipeline translates (CamCraft, SolidCraft): the notice, its place and the app label catalogue; our own code (CamCraftLabs#768).
"""A notice is translated once, as a segment. `{{url}}` in it stands for the English page and is a token for the
translator; the build puts in the address of each page."""

from __future__ import annotations

import json
from dataclasses import dataclass

URL = '{{url}}'


@dataclass(frozen=True)
class Project:
    name: str
    notice: str          # English; a quote on each page with an unreviewed segment
    page_url: str        # `%s` is the page path without `.md`; '' when the notice has no link
    notice_first: bool   # the very first lines of the page, else under the first heading (or front matter)
    skip_origins: frozenset[str] = frozenset()  # glossary rows that do not apply (another project's catalogue)

    def notice_for(self, text: str, path: str) -> str:
        """The (translated) notice with the address of the English page."""
        if not self.page_url:
            return text
        return text.replace(URL, self.page_url % path.removesuffix('.md'))


CAMCRAFT = Project(
    'camcraft',
    'This page is a machine translation. No native speaker has checked it yet. If it differs from the English page, '
    'the English page is right.', '', False)

# Wording of the SolidCraft pilot brief (CamCraftLabs#768). The book is published at docs.solidcraft.io
# (SolidCraft .github/workflows/pages.yml); its pages are the Markdown paths with `.html`.
SOLIDCRAFT = Project(
    'solidcraft',
    'Unofficial machine-translated PILOT of the SolidCraft book, for evaluation only. Not reviewed by a native '
    'speaker; not endorsed by SolidCraft. The English original is authoritative: <' + URL + '>.',
    'https://docs.solidcraft.io/%s.html', True, frozenset({'camcraft'}))

PROJECTS = {p.name: p for p in (CAMCRAFT, SOLIDCRAFT)}

# Glossary language -> SolidCraft catalogue (assets/locales/<name>.json)
SOLIDCRAFT_LOCALE = {'zh-CN': 'zh', 'pt': 'pt-PT', 'no': 'nb'}


def solidcraft_labels(english: str, native: str | None) -> dict[str, str]:
    """English label -> the label that SolidCraft shows, from `en.json` and the language's catalogue (JSON objects,
    message id -> text).

    SolidCraft shows English for an id that its catalogue lacks, unless another id with the same English text is
    translated: then it borrows that text (crates/ui-text, `Locale::label`). An id that is its own English text wins,
    then the first such id in file order."""
    en = _strings(english)
    tr = _strings(native) if native is not None else {}
    shown: dict[str, str] = {}
    for mid, text in sorted(en.items(), key=lambda kv: kv[0] != kv[1]):
        if mid in tr and text not in shown:
            shown[text] = tr[mid]
    for text in en.values():
        shown.setdefault(text, text)
    return shown


def _strings(text: str) -> dict[str, str]:
    try:
        data = json.loads(text)
    except json.JSONDecodeError as e:
        raise ValueError('a SolidCraft catalogue is not JSON: %s' % e) from e
    if not isinstance(data, dict) or not all(isinstance(v, str) for v in data.values()):
        raise ValueError('a SolidCraft catalogue is not an object of strings')
    return data
