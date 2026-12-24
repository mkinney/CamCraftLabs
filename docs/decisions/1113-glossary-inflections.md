---
issue: 1113
summary: "docs-i18n: the glossary check accepts the regular inflected forms of a glossary word from closed lists per language, compared with whole words; a shorter stem is not used"
---

## CamCraftLabs#1113 - Inflected forms in the glossary check of the docs translation

**Decided.** `uses` in `tools/docs-i18n/glossary.py` keeps its rule (the first letters of the word are in the text). When that
fails, `inflect.py` gives the regular forms of the word in its language, and one of them must be a whole word of the text.
Dutch and Swedish nouns may also end a compound. A verb counts for its noun only when both name a machining operation.

**Why.** The check reported `spanen` for `spaan`, `osy` for `osa` and `осей` for `ось`, and the real violations were lost among
them. What the old rule accepts stays accepted. What it reports and the new one does not was read word by word on the full
translation memories; forms that are also another word (`kolem`, `sneden`, the noun `Schnitt`) were taken out.

**Dropped.** A shorter stem (`spa`, `ос`, `дн`): it is in many other words, so wrong terms would pass. A stemmer or a
dictionary: a new dependency, and most have a licence to check. The verb of any noun (`réglez` for `réglage`, setup): it is a
common word, so a missing term would pass.

**Cost to change.** Small: a language is a function or a row in `inflect.py` and its examples in `tests/test_inflections.py`.
No stored data has these forms.
