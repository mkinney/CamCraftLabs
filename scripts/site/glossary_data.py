"""The data of the glossary page /docs/glossary/ (CamCraftLabs#1225): one entry per term, its words per language.

Provenance: our own code. It joins the files of data/glossary with scripts/glossary/termbase.py; glossary_page.py
writes the page.

How sure a word is (GRADES): 4 checked by a native reader; 3 a book, termbase, maker's manual or a program's reviewed
catalog (`high` or `medium`); 2 a weak source (`low`, or a label of a program); 1 a model only. A term that a native
reader doubted (`unsure`, `see-note`) has no word above 2: no lower source overrides a native doubt (camcraft_terms.py).
"""

from __future__ import annotations

import json
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_lib as dl  # noqa: E402

sys.path.append(str(HERE.parent / "glossary"))  # at the end: this folder's modules come first
import termbase  # noqa: E402

NATIVE, GOOD, WEAK, MODEL = 4, 3, 2, 1
SETTLED = {"confirmed", "reviewer-term", "keep-english"}
TERM_FILES = ("terms.tsv", "terms-more.tsv", "terms-products.tsv")
SOURCE_FILES = ("book-sources.tsv", "book-sources-products.tsv", "vendor-sources.tsv")
# Sources that are not on the page: their terms of reuse could not be read (docs/decisions/1225-glossary-page.md).
LEFT_OUT = ("EURLEX-",)
NAMES = {
    "ar": "Arabic", "bg": "Bulgarian", "bs": "Bosnian", "ca": "Catalan", "cs": "Czech", "da": "Danish", "de": "German",
    "el": "Greek", "es": "Spanish", "eu": "Basque", "fa": "Persian", "fi": "Finnish", "fr": "French", "gl": "Galician",
    "he": "Hebrew", "hi": "Hindi", "hr": "Croatian", "hu": "Hungarian", "id": "Indonesian", "it": "Italian",
    "ja": "Japanese", "ka": "Georgian", "ko": "Korean", "lo": "Lao", "lv": "Latvian", "ms": "Malay", "nl": "Dutch",
    "no": "Norwegian", "pl": "Polish", "pt": "Portuguese", "ro": "Romanian", "ru": "Russian", "sr": "Serbian",
    "sv": "Swedish", "th": "Thai", "tr": "Turkish", "uk": "Ukrainian", "vi": "Vietnamese", "zh-CN": "Chinese",
}


def grade(row: dict) -> int:
    if row["origin"] == "native-review":
        return NATIVE if row["confidence"] in SETTLED else WEAK
    if row["origin"] == "agent":
        return MODEL
    return GOOD if row["confidence"] in ("high", "medium") else WEAK


def note(row: dict, meaning: str) -> str:
    """The note of a row, and what the page would lose otherwise: a doubt, or a source that has another sense."""
    parts = []
    if row["origin"] == "native-review" and row["confidence"] not in SETTLED:
        parts.append("the native reader was not sure" if row["confidence"] == "unsure" else "the native reader disagreed")
    if row["confidence"] == "agent-doubt":
        parts.append("the model is not sure")
    if row["note"]:
        parts.append(row["note"])
    if row["meaning"] != meaning:
        parts.append(f"source meaning: {row['meaning']}")
    return "; ".join(parts)


def words(rows: list[dict], meaning: str) -> list:
    """[[word, grade, [[source, note], ...]], ...] of one term and language, the surest word first. A native doubt
    without a word of its own is an entry with an empty word, at the end."""
    doubt = any(r["origin"] == "native-review" and r["confidence"] not in SETTLED for r in rows)
    out: dict[str, list] = {}
    for r in rows:
        word = " ".join(r["native_term"].split())
        if not word and r["origin"] != "native-review" or r["source"].startswith(LEFT_OUT):
            continue
        if "|" in word:
            raise dl.DocsError(f"data/glossary: {r['language']} {r['term']}: a word with |, which divides a feedback line")
        g = min(grade(r), WEAK) if doubt or not word else grade(r)
        entry = out.setdefault(word, [word, g, []])
        entry[1] = max(entry[1], g)
        entry[2].append([r["source"], note(r, meaning)])
    return sorted(out.values(), key=lambda e: (not e[0], -e[1]))


def load(root: Path = dl.ROOT) -> dict:
    """{langs: {code: [name, own name, terms with a word, with a good source, checked]}, terms: [[term, meaning,
    {code: words}]], cites: {source id: citation}}. Every term of the term files is there, also one with no word in
    any language ({}): there a native speaker can help most (CamCraftLabs#1243)."""
    folder = root / "data" / "glossary"
    terms = [r for name in TERM_FILES for r in termbase.tsv(str(folder / name))]
    entries = {r["term"]: [r["term"], r["meaning"], {}] for r in terms}
    if not entries:
        raise dl.DocsError("data/glossary: no term")
    langs = {}
    for lang in termbase.languages(str(folder)):
        own = dl.LANGS.get(lang) or next((n for code, n in dl.LANGS.items() if dl.tool_tag(code) == lang), None)
        if lang not in NAMES or own is None:
            raise dl.DocsError(f"data/glossary: no language name for {lang} (NAMES in glossary_data.py, dl.LANGS)")
        by_term: dict[str, list] = {}
        for r in termbase.language_rows(str(folder), lang):
            if r["term"] not in entries:
                raise dl.DocsError(f"data/glossary: {lang} has the term {r['term']!r}, which no term file has")
            by_term.setdefault(r["term"], []).append(r)
        best = []
        for term, rows in by_term.items():
            found = words(rows, entries[term][1])
            if found:
                entries[term][2][lang] = found
            if found and found[0][0]:
                best.append(found[0][1])
        name = {"no": "Norsk", "pt": "Português"}.get(lang, own)
        langs[lang] = [NAMES[lang], name, len(best), sum(g >= GOOD for g in best), sum(g == NATIVE for g in best)]
    used = {src.split(" ")[0] for _, _, by in entries.values() for ws in by.values() for w in ws for src, _ in w[2]}
    cites = {r["id"]: r["citation"] for name in SOURCE_FILES for r in termbase.tsv(str(folder / name)) if r["id"] in used}
    for f in sorted(folder.glob("*-web-sources.tsv")):  # one list per language (CamCraftLabs#1223)
        # No address here: check_site.py lets no unknown host on the site. The file has it, with the licence.
        cites.update((r["id"], f"{r['citation']} [read {r['read']}; address and licence: {r['id']} in {f.name}]")
                     for r in termbase.tsv(str(f)) if r["id"] in used)
    return {"langs": langs, "terms": list(entries.values()), "cites": cites}


def open_terms(data: dict) -> list[str]:
    """The terms that have no word in any language yet. glossary.js counts them in the same way."""
    return [t for t, _, by in data["terms"] if not any(w[0] for ws in by.values() for w in ws)]


def script(data: dict) -> str:
    """The data as a script file. No `<` in it, and no line separator that JavaScript reads as a line end."""
    # A note that several rows have is in the file once: a row then has its number.
    seen = Counter(n for _, _, by in data["terms"] for ws in by.values() for w in ws for _, n in w[2] if n)
    number = {n: i for i, n in enumerate(n for n, times in seen.items() if times > 1)}
    terms = [[t, m, {lang: [[w, g, [[s, number.get(n, n)] if n else [s] for s, n in src]] for w, g, src in ws]
                     for lang, ws in by.items()}] for t, m, by in data["terms"]]
    data = {**data, "terms": terms, "notes": list(number)}
    text = json.dumps(data, ensure_ascii=False, separators=(",", ":"))
    for char in "<\u2028\u2029":
        text = text.replace(char, f"\\u{ord(char):04x}")
    return ("// The words of the glossary page (CamCraftLabs#1225), made from data/glossary by scripts/site/glossary_data.py.\n"
            f"window.LABS_GLOSSARY = {text};\n")
