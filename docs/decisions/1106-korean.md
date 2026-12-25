---
issue: 1106
summary: "Korean completes both Machinability catalogs (1,315 + 329 texts) with no count forms of its own: one word per thing from a 205-entry word list after data/glossary/ko*.tsv, the checks of every language, the page offers 한국어, and the independent reads beside the English"
---

<!-- provenance: decision record for the Korean catalogs (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Korean, first of the remaining languages

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md);
the Russian forms in [1106-russian-forms.md](1106-russian-forms.md). This file records what the Korean PR adds.

**Decided.**

- *Korean first among the rest*, glossary-first: `data/glossary/ko*.tsv` carries 523 filled terms, the most of any
  language SolidCraft has that still lacks a catalog. The order after it (cs and pl; it; ar; hu; pt-BR and pt-PT; tr;
  nb; fi; uk; da; bg; then the small-glossary languages) is in the claim on CamCraftLabs#1106. zh-TW waits for the
  traditional-Chinese mapping in `findings::catalog` to change first.
- *No count forms of its own.* Korean does not mark the plural, so its `x.one` and `x.other` texts are the same text
  (`위치 {n}개` for 1 and for 21), `findings::plural` keeps one and other for it, and no derived id exists.
- *One word for one thing* in `scripts/plugin-text/words/ko.json` (205 entries: the keys of the Russian list, and the
  words that the reviews asked for):
  the word of `data/glossary/ko*.tsv` where the glossary has one in this sense, else an agent's choice, marked
  `(agent)`. Not reviewed by a native speaker.
- *Style.* The register is the polite `-습니다` of Korean technical manuals in full sentences and terse noun phrases
  in labels, limits and measurements; units stay Latin (mm, µm, rpm) and the decimal point stays "."; `deg` stays
  `deg`; the multiplication sign of a ratio stays `x` as the Japanese and Chinese catalogs keep it (`{ratio} x`),
  and a ratio written as a word ("{ratio} times") becomes `배`. A field or data name the user types stays in English.
- *Two terms the checks force.* "nonnegative" is 음이 아닌, not "0 이상", because the check refuses the digit 0 the
  English does not have; "a quarter" is 사분의 일, not `1/4`, for the same reason. The glossary's book words for the
  taps (1번 탭, 2번 탭) carry digits, so the word list names 테이퍼 탭, 플러그 탭 and 보텀 탭 instead; the glossary
  rows stay as they are.
- *The page offers 한국어*, and `the_page_offers_every_language` holds the list against the catalogs.
- *The word for a thing where the glossary's row is an agent's doubt or another sense*: a scallop is 스캘럽, surface
  finish is 표면 거칠기 (정삭 is only the finishing operation), free-cutting is 쾌삭, a built-up edge is 구성인선, and
  flank milling is 측면 절삭, because 이면 is the reverse side.
- *The names of the drawn jaw bodies stay English* (`Fixture: fixed jaw`), as in every catalog: a design is read by them.
- *The independent reads of item 4 ran inside this PR*: one agent that did not translate read all texts beside the
  English, and a second read the texts that warn or limit again. The reviews of the PR then found meanings that these
  reads had missed, so the texts were corrected and two more agents that did not translate read all 1,644 again. What
  was found is held by `tests/text_ko.rs` of each crate and `crates/machinability/tests/text_ko_review.rs`. The
  catalogs say "not natively reviewed" until a native speaker reads them.

**Why.** Korean is the language with the most shop terms to honour after Russian, and the first of the rest whose
glossary is largest; doing it first keeps the glossary-first order of the issue. Korean needs no new plural machinery,
so it also proves that a language after Russian adds only files and the page's option.

**Dropped.** A `text_ko.rs` that repeats the generic checks: the generic checks of `tests/translations.rs` already
hold every language; the Korean file holds only what the two reads corrected and what is Korean's own (the count
text, the tap words, the action names). The glossary's 1번/2번 탭 were dropped from the word list, not from the
glossary, because a translation may not write a digit the English does not have.

**Cost to change.** A native speaker's correction edits the text and adds its id to `_reviewed`, and the tool never
replaces such a text; a change of the word list re-jobs only the texts that name the thing.
