---
issue: 768
summary: "Docs translation: a memory of checked segments in data/docs-i18n, one JSON line each; translated pages are name.<lang>.md next to the English page, as Zola needs"
---

## CamCraftLabs#768 - the translation memory of the docs

**Decided.** The memory is `data/docs-i18n/<lang>/<page path without .md>.jsonl`, with one JSON object per line:

| Field | Value |
|---|---|
| `hash` | first 16 hex digits of the SHA-256 of `source` |
| `source` | the English segment on one line, its line wraps as single spaces |
| `text` | the translation, one line of Markdown |
| `model` | the model id that wrote it, or `human` |
| `date` | `YYYY-MM-DD` |
| `reviewed` | `true` when a person who speaks the language has read it |
| `other_sense` | optional: glossary terms used in another sense here, each with the reason |

A page over 350 segments goes on in `<page>.2.jsonl`. An entry whose English is gone stays in the file, as the start for the new text. A segment uses the entry of its own page first, then one of another page with the same English.

**Decided.** A translated page is `name.<lang>.md` next to `name.md`. CamCraftLabs#768 proposed `site/content/<lang>/...` and asked to check what the site uses. It uses Zola, which takes translations from the file name.

**Decided.** An import with one bad segment writes nothing, and the number check is strict: `0.05 mm` does not become `0,05 mm`. These pages tell a person how deep a tool goes.

**Decided.** Every glossary term of the top 300 must show one of its glossary words, unless the translator names it in `other_sense` with a reason. A native review of a term replaces all other words for it.

**Why.**

- One file per page and language: two translations of different pages never conflict (CamCraftLabs#695).
- The English is stored with the translation, so a reviewer can read the file alone, and CI can check it without a CamCraft checkout.
- CI does not check the glossary words. A glossary change in another pull request would then turn `main` red. The `check` command does it.

**Dropped.**

- gettext PO files with po4a: po4a is GPL, and the checks of numbers and of our glossary would still be our own code.
- Placeholders in place of code and numbers: a translator then cannot read the sentence. The kept parts are compared afterwards.
- A list of "soft" glossary terms that are only a warning: nobody reads warnings of 6,000 segments.

**Cost to change.** A new field needs a line in `memory.py` and a rewrite of the files. A change to how a segment is cut changes its hash, so the translations of those segments need a new hash or a new translation.
