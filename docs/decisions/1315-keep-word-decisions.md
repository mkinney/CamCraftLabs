---
issue: 1315
summary: "Docs translation: the word decisions of the meaning reads are translator rules in `rules.d/<lang>.md`, and a later run adds a section to the report instead of replacing it"
---

<!-- provenance: decision record for the word decisions and reports of later docs translation runs (CamCraftLabs#1315); our own text. -->
## CamCraftLabs#1315 - A new run keeps the decisions of the earlier ones

**Decided.** Each language with a report in `pilot/docs-full` has a file `tools/docs-i18n/rules.d/<lang>.md`, so each later job
holds its word decisions.

- The first line of a file says who made the rules. All but the Dutch ones come from meaning reads by a model. They are the words
  that a run keeps, not a native reader's answer: they change no row of the glossary, and a native reader's answer replaces them.
  So the rule of [1244-web-check.md](1244-web-check.md) about words that `rules.d` refuses still holds for Dutch only.
- The pipeline names both Portuguese variants `pt`. `plan --lang pt` stops until `--rules pt-BR` or `--rules pt-PT` names one.
- A later run is its own section in `REPORT.md`. The overwritten records of it, ko, pl and pt-BR are back from the git history.
- `scripts/site/test_docs_reports.py` fails when a report has lost a read or a run, or when a language has no rules.
- Russian words that no decision or source settles are question cards in `data/glossary/questions/ru.md`. A bull-nose tool has one
  name now, and a card too.

**Why.** The second Russian run lost decisions of the first one, and its reviews found that. The same comparison for the other
later runs found 3 such segments in Italian, 6 in Korean, 2 in Brazilian Portuguese and none in Polish. The issue names it and ko;
pl and pt-BR had lost their records in the same way.

**Dropped.** Only Russian rules: the other languages would lose their decisions at the next run. One `pt.md` for both variants:
each would get words of the other. The decisions as `high` glossary rows: a model's choice is no source. Uniform Russian words for
gauge length, flute length and ball-nose: that would be a guess in many segments.

**Cost to change.** A rule is one line in one file; the memory keeps the old word until a run or a reader changes the segment.
