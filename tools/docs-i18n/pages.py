# Provenance: reads the English pages and the app's label catalogue from a CamCraft checkout with git only; our own code (CamCraftLabs#768).
"""Nothing is written to the CamCraft checkout, and its working files are not read: only the named commit counts."""

from __future__ import annotations

import os
import subprocess

from glossary import _tools

CATALOGUE = 'assets/i18n/%s.toml'
# The keys of the one complete catalogue are the app's English labels (its format: CamCraft assets/i18n/README.md)
LABELS = CATALOGUE % 'zh-CN'
NOTICE = ('This page is a machine translation. No native speaker has checked it yet. If it differs from the English '
          'page, the English page is right.')


class Source:
    def __init__(self, repo: str, ref: str, path: str):
        self.repo, self.path = repo, path.strip('/')
        self.commit = self._git('rev-parse', '--verify', ref + '^{commit}').strip()

    def _git(self, *args: str) -> str:
        done = subprocess.run(['git', '-C', self.repo, *args], capture_output=True)
        if done.returncode:
            raise ValueError('git %s: %s' % (' '.join(args[:2]), done.stderr.decode('utf-8', 'replace').strip()))
        return done.stdout.decode('utf-8')

    def pages(self) -> dict[str, str]:
        """Path below `path` -> text, for each Markdown file."""
        names = self._git('ls-tree', '-r', '--name-only', self.commit, self.path + '/').split('\n')
        out = {os.path.relpath(n, self.path): self._git('show', '%s:%s' % (self.commit, n))
               for n in names if n.endswith('.md')}
        if not out:
            raise ValueError('no Markdown page under %s at %s' % (self.path, self.commit[:10]))
        return out

    def ui(self, lang: str) -> dict[str, str]:
        """English label -> the label that the app shows: translated when CamCraft has a catalogue of the language."""
        _, ct = _tools()
        shown = {k: k for k, _ in ct.catalog_keys(self._git('show', '%s:%s' % (self.commit, LABELS)))}
        name = CATALOGUE % lang
        if self._git('ls-tree', '--name-only', self.commit, name).strip():
            shown.update(ct.catalog_keys(self._git('show', '%s:%s' % (self.commit, name))))
        return shown


def page_id(path: str) -> str:
    """`guide/operations/drill.md` -> `guide--operations--drill`, the name of its memory file."""
    return path.removesuffix('.md').replace('/', '--')
