---
issue: 1108
summary: "Report a wrong translation: plain links to a public issue form with page, language and segment id only; the site finds the id in the translation memory and gives none when it would be a guess"
---

## CamCraftLabs#1108 - Report a wrong translation on each translated page

**Decided.**
- This holds for the two pilots (`/docs/camcraft/`, `/docs/solidcraft/`) and for the full guide (`/docs/guide/`).
- Each translated text on the Labs site has a flag, a plain link to the form `docs-wrong-translation.yml`. The link fills
  in the page, the language and the segment id (and a title made of the page and the language). The link beside the
  machine translation notice fills in the page and the language; the reader copies the sentence.
- Nothing else is in a link: not the text, not the source commit, nothing of the reader. The site sends nothing itself.
  The issue is public and needs a GitHub account; `/docs/review/` and the form say so or warn about private data.
- The segment id is the `hash` of the translation memory. The site build finds it by comparing the text of the page with
  the memory. When two English texts have one translation, there is no flag.
- An issue changes nothing by itself: `feedback` shows the texts, and stores one only with `--accept`, as before.
- The flag is no text of the page: the style keeps it out of a selection, and `feedback` removes one that was copied from
  both forms. Else a copied sentence is not found, or the flag is stored in a translation.
- `/docs/review/` counts a segment as reviewed only when its record has `reviewed: yes` (when two records fit, both). Open reports come from the
  issues that the site build reads already; without them the page says "not known", not 0.

**Why.** The id names the segment exactly, where a copied sentence can be in two places. Finding it in the memory leaves
the Markdown pages as they are: CI builds the pages again and compares them, and the pages of the full translation need
no second build. The ids were compared with the English pages at the pilot commit: 3,514 texts in 7 languages, 3,505
right, 9 with no id, 0 wrong. For the full guide (600 pages in 8 languages) 51,232 texts were compared in the same way:
50,192 right, 1,040 with no id, 0 wrong.

**The language in a link** is the one of the page (`pt-BR`), not the name in the translation tool (`pt`): else a report
about pt-BR and one about pt-PT are the same. `feedback` reads the memory of the page's language and the glossary of the
tool's name (`TAGS` in `report.py`).

**Known limit.** CamCraft's user guide is on the site twice, as a pilot and in the full guide, with one memory each. A
report about one of its pages does not say which one, so `/docs/review/` counts it for both, and the person who decides
gives `feedback` the memory (`--memory`) whose text is wrong.

**Dropped.**
- Preferring the record of the page's own memory file when two fit: 3 of the 3,514 ids were then wrong, and the person who
  decides would have read the wrong English text.
- The id as a comment or an anchor in the Markdown pages: each page changes, and each open translation branch with it.
- A script that fills in the selected text: the pages have no script of their own, and it would send text of the page.
- One more field in `docs-feedback.yml`: that form needs the paragraph, and issues that exist do not have the field.

**Cost to change.** The labels of the form are in `FIELDS` of `tools/docs-i18n/report.py`, and a test compares them; a new
label makes older issues unreadable for `feedback`. `docs_check.py` refuses a link with any other field.
