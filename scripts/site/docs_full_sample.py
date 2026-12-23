"""A small sample of pilot/docs-full for the tests of docs_full.py (CamCraftLabs#1114).

Provenance: our own code and text. The tests write pages in the layout of the `labs/docs-<lang>` PRs of
CamCraftLabs#768: pilot/docs-full/<lang>/site/<lang>/ (CamCraft's Zola site) and .../user-guide/<lang>/, with the
pipeline's own files beside them (index.md of each part, REPORT.md, <part>-check.json, and memory/<lang>/). Banner,
notice, footer and index come from tools/docs-i18n itself (additions.py, target `labs`, layout `folder`), so the
sample has the form that the pipeline writes. The German and Japanese sentences are ours, short, and not CamCraft's text.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent / "tools" / "docs-i18n"))

import additions  # noqa: E402
import projects  # noqa: E402

SOURCE_COMMIT = "1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98"
NATIVE = {  # language -> English text of the pipeline -> its translation (as the translation memory holds it)
    "de": {
        additions.BANNER: "**In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. "
                          "Die offizielle Dokumentation finden Sie unter <{{url}}>.",
        additions.FOOTER: "**Änderung vorschlagen:** [Übersetzung korrigieren]({{translation}}) oder "
                          "[englischen Text korrigieren]({{content}}).",
        projects.CAMCRAFT.notice: "Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch "
                                  "nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.",
    },
    "ja": {
        additions.BANNER: "**作業中です。**これは翻訳プレビューであり、公式のドキュメントではありません。"
                          "実際のドキュメントについては<{{url}}>へ移動してください。",
        additions.FOOTER: "**変更を提案:** [翻訳を直す]({{translation}})または[英語の本文を直す]({{content}})。",
        projects.CAMCRAFT.notice: "このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。"
                                  "英語のページと異なる場合は、英語のページが正しいです。",
    },
}
ROOTS = {"site": "site/content", "user-guide": "docs/user-guide"}

# (language, part, path) -> page before the build adds banner, notice and footer
PAGES = {
    ("de", "site", "_index.md"): '+++\ntitle = "CamCraft"\nsort_by = "weight"\ntemplate = "index.html"\n+++\n\n'
    "CamCraft ist ein CAM-Programm. Lesen Sie zuerst das [Handbuch](@/guide/_index.md).\n",
    ("de", "site", "guide/_index.md"): '+++\ntitle = "Handbuch"\nsort_by = "weight"\nweight = 1\n+++\n\n'
    "Beginnen Sie mit den [Werkzeugen](@/guide/set-up/tools.md) und dem "
    "[Werkstück-Nullpunkt](@/guide/set-up/setups.md#work-offset). "
    "Begriffe: [Glossar](@/guide/reference/glossary.md).\n",
    ("de", "site", "guide/model-to-machine.md"): '+++\ntitle = "Vom Modell zur Maschine"\nweight = 0\n+++\n\n'
    "Fünf Schritte vom Modell zum Programm.\n",
    ("de", "site", "guide/set-up/_index.md"): '+++\ntitle = "Den Auftrag einrichten"\nsort_by = "weight"\n'
    "weight = 2\n+++\n\nZuerst die [Aufspannungen](@/guide/set-up/setups.md), dann die [Werkzeuge](tools/).\n",
    ("de", "site", "guide/set-up/setups.md"): '+++\ntitle = "Aufspannungen"\nweight = 1\n+++\n\n'
    '<a id="work-offset"></a>\n\n## Werkstück-Nullpunkt\n\nDer Nullpunkt gehört zur Aufspannung.\n',
    ("de", "site", "guide/set-up/tools.md"): '+++\ntitle = "Werkzeuge und Werkzeugbibliotheken"\nweight = 3\n'
    'aliases = ["guide/tools/"]\n+++\n\n## Ein Werkzeug anlegen {#create-a-tool}\n\n'
    'Öffnen Sie {{ <icon name="tools" /> }} **Tools**. Siehe [oben](#create-a-tool).\n\n'
    "![Das Werkzeug im Halter](../../../guide-pictures/tool-holder.svg)\n\n"
    "Weiter: [Vom Modell zur Maschine](../../model-to-machine/).\n",
    ("de", "user-guide", "work-origin.md"): "# Wo der Werkstück-Nullpunkt liegt\n\n"
    "Siehe [Startoptionen](start-options.md) und [Werkzeuge](../../site/content/guide/set-up/tools.md#create-a-tool)."
    "\n\n> Ein Zitat im Text bleibt im Text.\n",
    ("ja", "site", "guide/_index.md"): '+++\ntitle = "ユーザーガイド"\nsort_by = "weight"\nweight = 1\n+++\n\n'
    "[用語集](@/guide/reference/glossary.md)と[工具](@/guide/set-up/tools.md)を読んでください。\n",
    ("ja", "site", "guide/reference/glossary.md"): '+++\ntitle = "用語集"\nweight = 2\n+++\n\n'
    "> 引用で始まるページ。\n\nCamCraftの用語。[ガイド](@/guide/_index.md)へ戻る。\n",
}


class _Memory:
    def __init__(self, lang: str):
        self.lang = lang

    def get(self, text: str) -> dict | None:
        native = NATIVE[self.lang].get(text)
        return {"source": text, "text": native} if native else None


def adds(lang: str, part: str, commit: str = SOURCE_COMMIT) -> additions.Additions:
    return additions.Additions(projects.CAMCRAFT, "labs", ROOTS[part], commit, lang, "folder", _Memory(lang))


def page(lang: str, part: str, path: str, body: str, notice: bool = True, commit: str = SOURCE_COMMIT) -> str:
    """BODY with what tools/docs-i18n adds for the Labs preview."""
    return adds(lang, part, commit).add(body, path, notice)


def write_memory(root: Path, lang: str) -> None:
    """The three texts that each page has from the translation memory: banner, footer and notice."""
    f = root / "pilot" / "docs-full" / "memory" / lang / "_index.jsonl"
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text("".join(json.dumps({"source": source, "text": text}, ensure_ascii=False) + "\n"
                         for source, text in NATIVE[lang].items()), encoding="utf-8")


def write(root: Path, pages: dict | None = None) -> Path:
    """Write the sample (or PAGES: (lang, part, path) -> body) to ROOT/pilot/docs-full; returns that folder."""
    folder = root / "pilot" / "docs-full"
    pages = PAGES if pages is None else pages
    for (lang, part, path), body in pages.items():
        f = folder / lang / part / lang / path
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(page(lang, part, path, body), encoding="utf-8")
    for lang, part in sorted({(lang, part) for lang, part, _ in pages}):
        titles = {path: path for la, pa, path in pages if (la, pa) == (lang, part)}
        (folder / lang / part / "index.md").write_text(
            additions.index_page([adds(lang, part)], {lang: titles}), encoding="utf-8")
        (folder / lang / f"{part}-check.json").write_text(json.dumps({"commit": SOURCE_COMMIT}), encoding="utf-8")
        (folder / lang / "REPORT.md").write_text("# Report of the run\n", encoding="utf-8")
        write_memory(root, lang)
    return folder
