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


# Bold on a page, these are keys of the keyboard. The app has some of them as the text of a button (the number pad's
# Enter is the zh word for "OK"), so they are never app labels.
KEY_NAMES = frozenset({'Alt', 'Ctrl', 'Enter', 'Esc', 'Escape', 'Shift'})

# Ids (or prefixes, with a dot at the end) whose text SolidCraft does not use for the same English label elsewhere: the
# weld panel's "Fillet" is a fillet weld (crates/ui-text, `READ_BY_ID_ONLY`, at f04d12018c)
BY_ID_ONLY = ('ui.joint_plate_title', 'ui.joint_plate.', 'ui.joint_rules.', 'ui.weld.', 'ui.fit_close', 'ui.fit_normal',
              'ui.cell_grid.web', 'ui.properties.frame', 'ui.sheet_jog.measure', 'ui.model_gdt.measure',
              'render.stage_frame', 'ui.tab_slot.layout', 'ui.drawing_panel.layout', 'update.button')


def _by_id_only(mid: str) -> bool:
    return any(mid.startswith(e) if e.endswith('.') else mid == e for e in BY_ID_ONLY)


def solidcraft_catalogue(locale: str, main: str | None, pending: list[str], shared: str | None) -> dict[str, str]:
    """Message id -> text of one locale, from the three places that the app reads: `assets/locales/<locale>.json`,
    the files of `assets/locales/pending` (locale -> messages) and the shared messages of `crates/ui-text/locales`."""
    out = _strings(main) if main is not None else {}
    parts = []
    for text in pending:
        data = _json(text)
        if not isinstance(data, dict):
            raise ValueError('a pending SolidCraft catalogue is not an object of locales')
        parts.append(_messages(data.get(locale, {})))
    if shared is not None:
        parts.append(_strings(shared))
    for part in parts:
        for mid, text in part.items():
            out.setdefault(mid, text)
    return out


def solidcraft_labels(en: dict[str, str], tr: dict[str, str]) -> dict[str, str]:
    """English label -> the label that SolidCraft shows, from the English and the language's catalogue (id -> text).

    As `Locale::label` of crates/ui-text does it: a translated id that is its own English text wins, then the last
    translated id, in byte order, with the same English text; else the label stays English. Key names and texts with
    no capital letter (a piece of a sentence, such as "joints") are not labels."""
    shown: dict[str, str] = {}
    for mid in sorted(en, key=str.encode):
        text = en[mid]
        if text in KEY_NAMES or text == text.lower():
            continue
        shown.setdefault(text, text)
        if mid in tr and not _by_id_only(mid):
            shown[text] = tr[mid]
    for text in shown:
        if en.get(text) == text and text in tr:
            shown[text] = tr[text]
    return shown


def _strings(text: str) -> dict[str, str]:
    return _messages(_json(text))


def _json(text: str) -> object:
    try:
        return json.loads(text)
    except json.JSONDecodeError as e:
        raise ValueError('a SolidCraft catalogue is not JSON: %s' % e) from e


def _messages(data: object) -> dict[str, str]:
    if not isinstance(data, dict) or not all(isinstance(v, str) for v in data.values()):
        raise ValueError('a SolidCraft catalogue is not an object of strings')
    return data
