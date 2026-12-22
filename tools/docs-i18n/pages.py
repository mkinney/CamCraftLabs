# Provenance: reads the English pages and the app's label catalogue from a CamCraft or SolidCraft checkout with git only; our own code (CamCraftLabs#768).
"""Nothing is written to the checkout, and its working files are not read: only the named commit counts."""

from __future__ import annotations

import os
import posixpath
import subprocess

import mdbook
import segment
from glossary import _tools
from projects import CAMCRAFT, SOLIDCRAFT_LOCALE, Project, solidcraft_catalogue, solidcraft_labels

CATALOGUE = 'assets/i18n/%s.toml'
# The keys of the one complete catalogue are the app's English labels (its format: CamCraft assets/i18n/README.md)
LABELS = CATALOGUE % 'zh-CN'
SOLIDCRAFT_LOCALES = 'assets/locales/%s.json'
SOLIDCRAFT_PENDING = 'assets/locales/pending/'
SOLIDCRAFT_SHARED = 'crates/ui-text/locales/%s.json'
NOTICE = CAMCRAFT.notice


class Source:
    def __init__(self, repo: str, ref: str, path: str, project: Project = CAMCRAFT, only: list[str] | None = None):
        """`only`: the pages below `path` to take, in this order (all when empty)."""
        self.repo, self.path, self.project, self.only = repo, path.strip('/'), project, only or []
        self.commit = self._git('rev-parse', '--verify', ref + '^{commit}').strip()
        self._pending: list[str] | None = None

    def _git(self, *args: str) -> str:
        done = subprocess.run(['git', '-C', self.repo, *args], capture_output=True)
        if done.returncode:
            raise ValueError('git %s: %s' % (' '.join(args[:2]), done.stderr.decode('utf-8', 'replace').strip()))
        try:
            return done.stdout.decode('utf-8')
        except UnicodeDecodeError as e:
            raise ValueError('git %s: output is not valid UTF-8' % ' '.join(args)) from e

    def pages(self) -> dict[str, str]:
        """Path below `path` -> text, for each Markdown file."""
        names = self._git('ls-tree', '-r', '--name-only', '-z', self.commit, self.path + '/').split('\0')
        out = {os.path.relpath(n, self.path): self._git('show', '%s:%s' % (self.commit, n))
               for n in names if n.endswith('.md')}
        if not out:
            raise ValueError('no Markdown page under %s at %s' % (self.path, self.commit[:10]))
        if self.only:
            lost = [p for p in self.only if p not in out]
            if lost:
                raise ValueError('no page %s under %s at %s' % (', '.join(lost), self.path, self.commit[:10]))
            out = {p: out[p] for p in self.only}
        return {p: self._book_page(p, t) for p, t in out.items()} if self.project.mdbook else out

    def _book_page(self, path: str, text: str) -> str:
        """The page as mdBook reads it: the menu, or the text with its includes in place."""
        if path == mdbook.SUMMARY:
            return segment.Summary(text)
        return mdbook.expand(text, posixpath.join(self.path, path),
                             lambda name: self._git('show', '%s:%s' % (self.commit, name)))

    def _has(self, name: str) -> bool:
        return bool(self._git('ls-tree', '--name-only', self.commit, name).strip())

    def _show(self, name: str) -> str | None:
        return self._git('show', '%s:%s' % (self.commit, name)) if self._has(name) else None

    def _solidcraft(self, locale: str) -> dict[str, str]:
        if self._pending is None:
            names = self._git('ls-tree', '-r', '-z', '--name-only', self.commit, SOLIDCRAFT_PENDING).split('\0')
            self._pending = [self._git('show', '%s:%s' % (self.commit, n)) for n in names if n.endswith('.json')]
        return solidcraft_catalogue(locale, self._show(SOLIDCRAFT_LOCALES % locale), self._pending,
                                    self._show(SOLIDCRAFT_SHARED % locale))

    def ui(self, lang: str) -> dict[str, str]:
        """English label -> the label that the app shows: translated when the app has a catalogue of the language."""
        if self.project.name == 'solidcraft':
            english = self._solidcraft('en')
            if not english:
                raise ValueError('no English SolidCraft catalogue at %s' % self.commit[:10])
            return solidcraft_labels(english, self._solidcraft(SOLIDCRAFT_LOCALE.get(lang, lang)))
        _, ct = _tools()
        shown = {k: k for k, _ in ct.catalog_keys(self._git('show', '%s:%s' % (self.commit, LABELS)))}
        name = CATALOGUE % lang
        if self._has(name):
            shown.update(ct.catalog_keys(self._git('show', '%s:%s' % (self.commit, name))))
        return shown


def page_id(path: str) -> str:
    """`guide/operations/drill.md` -> `guide--operations--drill`, the name of its memory file."""
    return path.removesuffix('.md').replace('/', '--')
