---
issue: 1244
summary: "The open review rows of #1266: cusp and skim lowered as near senses, bar keeps its general word, controller shares the word of control, and what goes to #1310"
---

<!-- provenance: decision record for the review rows of the web check of doubtful glossary words (CamCraftLabs#1244); our own text. -->
## CamCraftLabs#1244 - The review rows of the web check

**Decided.** The reviews of #1266 left five rows open; this PR settles them as the rule of
[1244-web-check.md](1244-web-check.md) says:

- ja *cusp* カスプハイト and ja *skim* セカンドカット, and ko *skim* 2차 가공, are `low` with the near-sense
  reason in the note: each is the word for one kind or number of the passes, and it would be the only word the
  check accepts. A test case in `test_web_near_senses.py` keeps each of them out of the card's words.
- ja *bar* keeps 棒材 (high, two publishers) and gains 棒 (medium) from the same Citizen section that the report
  already quotes: Citizen's lathe page writes 長い棒（例えば3ｍ）の材料 and 棒をつかみ替え for bar work, so the
  bare word is not an error and the term no longer refuses it.
- ja *controller* gains 制御装置 (medium) in `ja-vendor-2.tsv`, the row that *control* has from the same manual
  and page (SIEMENS-840D-PGF-JA-2018 p. 74); the two terms name the same unit.
- What the reviews could not settle from what was read goes to #1310 as a comment: ja コントローラ, ja setup
  sheet, es mill-turn, it trunnion, it chip load, it insert, and the other senses of it tavola and ponticello.

**Why.** The near-sense rule of 1244-web-check.md makes a word for one part or kind of the thing `low` when it
would be the only word the check accepts; the reviews showed these five rows break it and give false reports in
the stored guides (ja cusp 15, ja bar 88, ja skim 7, ko skim 7, ja controller 50). The reports of #1266 already
carry the evidence for 棒 and for the width of each near sense, so no new reading was needed. The Siemens manual
has no URL in this repository (the book and vendor sources are citations only), and the search engines refused
this agent, so the controller row lives in the vendor file, beside the row of *control*, instead of a web row
that `test_web_sources.py` would require a URL for.

**Dropped.** Lowering 棒材 instead of adding 棒: the term would keep no enforced word and the 88 reports of the
stored guides would stay. A web row for 制御装置 citing the Siemens manual: it needs a URL in
`ja-web-sources.tsv` that no file of this repository has, and the reading of the page is the vendor pass's
(2026-12-19), recorded in `ja-vendor-2.tsv`. A question card for ja cusp: the review says listing it in #1310 is
a fair answer, and the cards stay at most 25 per language, the most useful first.

**Cost to change.** A lowered row has its old value in the report and the reason in the note; raising one back
needs a second publisher or a native reader. The 棒 and 制御装置 rows can move to another file when a page with
a URL is found. #1310 can take any of these terms as its own rows.
