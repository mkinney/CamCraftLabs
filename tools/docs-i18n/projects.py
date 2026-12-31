# Provenance: what differs between the projects whose docs the pipeline translates (CamCraft, SolidCraft): the notice, its place and the app label catalogue; our own code (CamCraftLabs#768).
"""A notice is translated once, as a segment. `{{url}}` in it stands for the English page (see additions.py)."""

from __future__ import annotations

import json
from dataclasses import dataclass
from urllib.parse import quote


@dataclass(frozen=True)
class Project:
    name: str
    notice: str          # English; a quote on each page with an unreviewed segment
    title: str           # the name as the project writes it
    repo: str            # on GitHub
    home: str            # the start of the official docs
    page_url: str        # an official page: `{root}` its folder in the repository, `{page}` its path without `.md`
    notice_first: bool   # the very first lines of the page, else under the first heading (or front matter)
    skip_origins: frozenset[str] = frozenset()  # glossary rows that do not apply (another project's catalogue)
    mdbook: bool = False  # the pages are the source of an mdBook: includes, and SUMMARY.md is the menu (mdbook.py)
    # Pages the project generates at build time and gitignores: the translated book leaves them out (CamCraftLabs#1585).
    generated: frozenset[str] = frozenset()

    def official(self, root: str, path: str) -> str:
        """The address of the official English page."""
        return self.page_url.format(root=root, page=quote(path.removesuffix('.md')))


CAMCRAFT = Project(
    'camcraft',
    'This page is a machine translation. No native speaker has checked it yet. If it differs from the English page, '
    'the English page is right.', 'CamCraft', 'NeoTech/Camcraft', 'https://github.com/NeoTech/Camcraft',
    'https://github.com/NeoTech/Camcraft/blob/main/{root}/{page}.md', False)

# Wording of the SolidCraft pilot brief (CamCraftLabs#768). The book is published at docs.solidcraft.io
# (SolidCraft .github/workflows/pages.yml); its pages are the Markdown paths with `.html`.
SOLIDCRAFT = Project(
    'solidcraft',
    'Unofficial machine-translated PILOT of the SolidCraft book, for evaluation only. Not reviewed by a native '
    'speaker; not endorsed by SolidCraft. The English original is authoritative: <{{url}}>.',
    'SolidCraft', 'tangency-labs/solidcraft', 'https://docs.solidcraft.io/', 'https://docs.solidcraft.io/{page}.html', True,
    frozenset({'camcraft'}), True, generated=frozenset({'reference/commands.md'}))

PROJECTS = {p.name: p for p in (CAMCRAFT, SOLIDCRAFT)}

# Glossary language -> SolidCraft catalogue (assets/locales/<name>.json)
SOLIDCRAFT_LOCALE = {'zh-CN': 'zh', 'pt': 'pt-PT', 'no': 'nb'}


# Bold on a page, these are keys of the keyboard. The app has some of them as another text (the number pad's Enter is the
# zh word for "OK", the sheet metal command Tab is a piece of sheet), so they are never app labels.
KEY_NAMES = frozenset({'Alt', 'Ctrl', 'Enter', 'Esc', 'Escape', 'Shift', 'Tab'})

# Ids (or prefixes, with a dot at the end) whose text SolidCraft does not use for the same English label elsewhere: the
# weld panel's "Fillet" is a fillet weld (crates/ui-text, `READ_BY_ID_ONLY`, at f04d12018c)
BY_ID_ONLY = ('ui.joint_plate_title', 'ui.joint_plate.', 'ui.joint_rules.', 'ui.weld.', 'ui.fit_close', 'ui.fit_normal',
              'ui.cell_grid.web', 'ui.properties.frame', 'ui.sheet_jog.measure', 'ui.model_gdt.measure',
              'render.stage_frame', 'ui.tab_slot.layout', 'ui.drawing_panel.layout', 'update.button')

# Ids that the book means where the same English label has several: "On hover" is the mouse wheel's setting, which the app
# reads by its id (crates/ui-egui/src/prefs/design.rs, at 6bd4f8ebfa), not the window option.
BOOK_IDS = ('prefs.wheel_on_hover',)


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
    for mid in BOOK_IDS:
        if mid in en and mid in tr:
            shown[en[mid]] = tr[mid]
    return shown


def _strings(text: str) -> dict[str, str]:
    return _messages(_json(text))


def _json(text: str) -> object:
    try:
        return json.loads(text, object_pairs_hook=_unique_messages)
    except json.JSONDecodeError as e:
        raise ValueError('a SolidCraft catalogue is not JSON: %s' % e) from e


def _messages(data: object) -> dict[str, str]:
    if not isinstance(data, dict) or not all(isinstance(v, str) for v in data.values()):
        raise ValueError('a SolidCraft catalogue is not an object of strings')
    return data


def _unique_messages(pairs: list[tuple[str, object]]) -> dict[str, object]:
    """Refuse ambiguous catalogues, including duplicate locale names in pending files."""
    out: dict[str, object] = {}
    for name, value in pairs:
        if name in out:
            raise ValueError('a SolidCraft catalogue has a duplicate key: %s' % name)
        out[name] = value
    return out
