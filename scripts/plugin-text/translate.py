#!/usr/bin/env python3
"""Make translation jobs of the Moldability texts and put the answers in locales/ (CamCraftLabs#1107).

  cargo run -p moldability-plugin --example mold_texts > texts.json
  translate.py jobs  --texts texts.json --lang de --out work/de     # job files, about 60 texts each
  translate.py merge --texts texts.json --lang de --answers work/de --by "Claude Sonnet, 2026-12-23"
  translate.py pairs --texts texts.json --lang de --out work/de     # English beside the translation, for the reader
  cargo test -p moldability-plugin --test translations              # what is wrong with a catalog

A job holds only texts that the catalog lacks or that were made from another English text. A text
that a native speaker reviewed is never replaced: `merge` refuses it. A merge that adds or changes
a machine text needs `--by`, which names the model: without it the merge writes nothing for that
catalog, so a review mark never covers a text that nobody named (CamCraftLabs#1690). A catalog
that the merge leaves as it is keeps its `_note`, reviewed or not.
Provenance: our own code; the glossary reader is tools/docs-i18n/glossary.py (CamCraftLabs#768).
"""

import argparse
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
RULES = Path(__file__).with_name("translate-rules.md")
NAMES = {"bg": "Български", "cs": "Čeština", "da": "Dansk", "de": "Deutsch", "es": "Español",
         "fi": "Suomi", "fr": "Français", "hi": "हिन्दी", "hu": "Magyar", "it": "Italiano", "ja": "日本語", "ko": "한국어",
         "nl": "Nederlands", "no": "Norsk bokmål", "pl": "Polski", "pt": "Português (Brasil)",
         "ro": "Română", "ru": "Русский", "sv": "Svenska", "tr": "Türkçe",
         "uk": "Українська", "zh-CN": "简体中文"}
# The languages whose catalogs hold `x.few` and `x.many` beside `x.one` and `x.other`: the same
# set as `findings::plural::has_forms` (CamCraftLabs#1106, #1107).
FORM_LANGS = ("cs", "pl", "ru", "uk")
NOTE = ("Not reviewed by a native speaker. Agent translation ({by}) of the English texts, with the shop "
        "terms of data/glossary; each text was read once more beside the English by another agent. "
        "Corrections welcome. `from` is the key of the English text; `reviewed` marks a text that a "
        "native speaker has read.")
SIZE = 60
WARNS = re.compile(r"\b(danger\w*|collision|collide|tears?|torn|breaks?|broken|cracks?|do not|does not|not|never|only|"
                   r"must|cannot|no|without|unless|at least|at most|unsafe|refused?|burns?|explo\w+|trapped)\b", re.I)


def locale(crate, lang, root=ROOT):
    return root / "crates" / crate / "locales" / f"{lang}.json"


def read(path):
    return json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def write(path, catalog):
    """One line for each entry, sorted, so that a change of one text is a change of one line."""
    lines = [f"  {json.dumps(k)}: {json.dumps(catalog[k], ensure_ascii=False)}" for k in sorted(catalog)]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("{\n" + ",\n".join(lines) + "\n}\n", encoding="utf-8")


def comments(root=ROOT):
    """The comment above each group of texts in mold's English catalog: what the texts are for. The
    plugin's English is a JSON file without comments; `where` says where its texts are shown."""
    out = {}
    for path in sorted((root / "crates/mold/src/catalog").rglob("*.rs")):
        block, fresh = [], False
        for line in path.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if line.startswith("// "):
                block, fresh = ([] if not fresh else block) + [line[3:]], True
            elif match := re.match(r'\("([^"]+)",', line):
                fresh = False
                out[match[1]] = " ".join(block)
    return out


ENDS = {"what": "the problem; follows the rule's title and a colon", "measure": "the measured value",
        "limit": "what the measured value is compared with", "why": "a reason, a full sentence",
        "fix": "what to do", "cost": "what the fix costs", "trade_off": "what the fix costs",
        "title": "a short title", "name": "a name in a list", "numbers": "the numbers of the rule and their sources",
        "todo": "what the user does next", "place": "where on the part"}


def where(crate, key):
    """Where a text is shown."""
    first, end = key.split(".")[0], key.split(".")[-1]
    place = {"button": "button, keep it short", "choice": "entry of a list", "field": "label of a setting",
             "section": "heading of settings", "error": "error message", "status": "status line, short",
             "progress": "progress line", "severity": "severity of a finding"}.get(first, "") if crate != "mold" else ""
    if key.startswith("mold.table") or key.startswith("mold.machine"):
        place = "table of processes, materials or machines"
    return "; ".join(p for p in (place, ENDS.get(end, "")) if p)


def counted_pairs(texts, lang):
    """(crate, base) of each English counted pair `base.one`/`base.other`, for a language whose
    counts need the forms (CamCraftLabs#1107)."""
    if lang not in FORM_LANGS:
        return []
    out = []
    for crate, entries in texts.items():
        out += [(crate, key[: -len(".one")]) for key in entries
                if key.endswith(".one") and f"{key[: -len('.one')]}.other" in entries]
    return out


def wanted(texts, lang, root=ROOT):
    """(crate, id, English, form) of each text to translate; `form` is None, "few" or "many" for a
    derived id of a language whose counts need them (CamCraftLabs#1107)."""
    out = []
    pairs = counted_pairs(texts, lang)
    for crate, entries in texts.items():
        have = read(locale(crate, lang, root))
        for key, text in entries.items():
            old = have.get(key)
            if not old or (old["from"] != text["from"] and not old.get("reviewed")):
                out.append((crate, key, text["en"], None))
        for base in [b for c, b in pairs if c == crate]:
            other = texts[crate][f"{base}.other"]
            for form in ("few", "many"):
                old = have.get(f"{base}.{form}")
                if not old or (old["from"] != other["from"] and not old.get("reviewed")):
                    out.append((crate, f"{base}.{form}", other["en"], form))
    return out


def outdated(texts, lang, root=ROOT):
    """crate/id of each reviewed text whose English has changed: a person must read it again. The
    English of a derived `x.few` or `x.many` is that of `x.other`."""
    out, pairs = [], counted_pairs(texts, lang)
    for crate, entries in texts.items():
        have = read(locale(crate, lang, root))
        forms = {f"{b}.{form}": entries[f"{b}.other"] for c, b in pairs if c == crate for form in ("few", "many")}
        out += [f"{crate}/{k}" for k, t in (entries | forms).items()
                if have.get(k, {}).get("reviewed") and have[k]["from"] != t["from"]]
    return out


def glossary(lang):
    sys.path.insert(0, str(ROOT / "tools" / "docs-i18n"))
    from glossary import Glossary
    return Glossary(str(ROOT / "data" / "glossary"), lang)


def senses(lang):
    """The molding sense of plain words, and the labels of the buttons (senses/<tag>.json)."""
    return read(Path(__file__).with_name("senses") / f"{lang}.json")


def plain(words):
    return {w.strip() for key in words for w in key.split(",")}


def jobs(texts, lang, out):
    terms, notes, todo, own = glossary(lang), comments(), wanted(texts, lang), senses(lang)
    words = own.get("words", {})
    covered = plain(words)
    out.mkdir(parents=True, exist_ok=True)
    for n, start in enumerate(range(0, len(todo), SIZE), 1):
        cards, groups, items = {}, [], []
        for crate, key, en, form in todo[start:start + SIZE]:
            cards.update((t, terms.card(t)) for t in terms.find(en) if t in terms.entries and t not in covered)
            item = {"id": f"{crate}/{key}", "en": en, "where": where(crate, key)}
            if form:
                # Made from the pair's other English text, it holds the forms of `n`
                # (CamCraftLabs#1107, as catalog_jobs.py does for Machinability).
                item["form"] = form
                item["pair"] = f"{key[: -len('.' + form)]}.other"
            if note := notes.get(key):
                groups += [] if note in groups else [note]
                item["group"] = groups.index(note) + 1
            items.append(item)
        job = {"language": lang, "words": words, "buttons": own.get("buttons", {}),
               "glossary": [c for c in cards.values() if "use" in c or "hint" in c],
               "groups": {str(i): note for i, note in enumerate(groups, 1)}, "texts": items}
        text = json.dumps(job, ensure_ascii=False, indent=1)
        (out / f"job-{n:02}.json").write_text(text + "\n", encoding="utf-8")
    return f"{len(todo)} texts in {-(-len(todo) // SIZE)} jobs"


def ends(text):
    """The white space at both ends of a text: it joins the text to the next one."""
    return text[:len(text) - len(text.lstrip())], text[len(text.rstrip()):]


def merge(texts, lang, answers, by, root=ROOT):
    """Puts answer-*.json ({"crate/id": "text"}) in the catalogs; returns what was refused.

    The review mark follows the texts (CamCraftLabs#1690): a catalog that gains or changes a
    machine text loses its "Reviewed" note - with `--by` the note becomes the "Not reviewed" one,
    and without it the merge writes nothing for that catalog. A catalog that the merge leaves as
    it is keeps its note, reviewed or not."""
    catalogs = {crate: read(locale(crate, lang, root)) for crate in texts}
    pairs = counted_pairs(texts, lang)
    changed = {crate: 0 for crate in texts}
    problems = []
    for path in sorted(answers.glob("answer-*.json")):
        for full, text in read(path).items():
            crate, _, key = full.partition("/")
            source = texts.get(crate, {}).get(key)
            if source is None and lang in FORM_LANGS:
                base, _, suffix = key.rpartition(".")
                if suffix in ("few", "many") and f"{base}.other" in texts.get(crate, {}):
                    source = texts[crate][f"{base}.other"]
            if source is None:
                problems.append(f"{path.name}: {full}: no such text")
            elif not isinstance(text, str) or not text.strip() or ends(text) != ends(source["en"]):
                problems.append(f"{path.name}: {full}: empty, or not the spaces of the English at its ends")
            elif catalogs[crate].get(key, {}).get("reviewed"):
                problems.append(f"{path.name}: {full}: a native speaker reviewed it; not replaced")
            else:
                entry = {"from": source["from"], "text": text}
                if catalogs[crate].get(key) != entry:
                    changed[crate] += 1
                catalogs[crate][key] = entry
    for crate, catalog in catalogs.items():
        derived = {f"{base}.{form}" for c, base in pairs if c == crate for form in ("few", "many")}
        for key in [k for k in catalog if k[0] != "_" and k not in texts[crate] and k not in derived]:
            del catalog[key]
        catalog["_language"] = NAMES[lang]
        if changed[crate] and not by:
            problems.append(f"{crate}: {changed[crate]} text(s) are new or changed; without --by the merge "
                            f"names no model, so nothing was written for {crate} and its review mark stands")
            continue
        if changed[crate] or "_note" not in catalog:
            catalog["_note"] = NOTE.format(by=by or "no model named")
        write(locale(crate, lang, root), catalog)
    return problems


def term_warnings(texts, lang):
    """Texts without a word of the glossary for one of their terms: for a person to look at."""
    terms, own, out = glossary(lang), plain(senses(lang).get("words", {})), []
    for crate, entries in texts.items():
        have = read(locale(crate, lang))
        for key, text in entries.items():
            if key in have:
                out += [f"{crate}/{key}: {t}" for t in terms.violations(text["en"], have[key]["text"], []) if t not in own]
    return out


def pairs(texts, lang, out, size=350):
    """The reading files: every text beside the English, and once more those that warn."""
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for crate, entries in texts.items():
        have = read(locale(crate, lang))
        rows += [(f"{crate}/{k}", t["en"], have[k]["text"]) for k, t in entries.items() if k in have]
        for base in [b for c, b in counted_pairs(texts, lang) if c == crate]:
            other = texts[crate][f"{base}.other"]["en"]
            rows += [(f"{crate}/{base}.{form}", other, have[f"{base}.{form}"]["text"])
                     for form in ("few", "many") if f"{base}.{form}" in have]
    warns = [r for r in rows if WARNS.search(r[1])]
    for kind, some in (("read", rows), ("warn", warns)):
        for n, start in enumerate(range(0, len(some), size), 1):
            text = "\n".join(f"{i}\n  en: {en}\n  {lang}: {own}" for i, en, own in some[start:start + size])
            (out / f"{kind}-{n}.txt").write_text(text + "\n", encoding="utf-8")
    return f"{len(rows)} texts to read, {len(warns)} of them warn"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("jobs", "merge", "pairs", "terms"))
    parser.add_argument("--texts", type=Path, required=True)
    parser.add_argument("--lang", choices=sorted(NAMES), required=True)
    parser.add_argument("--out", type=Path, default=Path("."))
    parser.add_argument("--answers", type=Path)
    parser.add_argument("--by", default="")
    args = parser.parse_args(argv)
    texts = read(args.texts)
    if args.command == "jobs":
        print(jobs(texts, args.lang, args.out))
        for key in outdated(texts, args.lang):
            print(f"{key}: a native speaker reviewed it, but its English has changed; read it again")
    elif args.command == "pairs":
        print(pairs(texts, args.lang, args.out))
    elif args.command == "terms":
        print("\n".join(term_warnings(texts, args.lang)))
    else:
        problems = merge(texts, args.lang, args.answers, args.by)
        print("\n".join(problems + [f"{len(wanted(texts, args.lang))} texts still to translate"]))
        return 1 if problems else 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
