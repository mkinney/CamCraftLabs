---
issue: 1585
summary: "The SolidCraft book run: the generated command reference is left out of the translated book, and the run goes one language per pull request, every language from one commit of SolidCraft's main"
---

## CamCraftLabs#1585 - the whole SolidCraft book, one language per pull request

**Decided.**

- *The generated page is left out* (Done means item 3). `reference/commands.md` is not a source page: SolidCraft
  generates it at book build time with `cargo xtask book` from `docs/book/command-guides/` and gitignores it
  (`docs/book/.gitignore`: `/src/reference/commands.md`). The translated book leaves it out. The tool knows it as
  the SolidCraft project's `generated` page (projects.py): the menu check skips it (`mdbook.not_there`), and
  `check` fails when the book has it as a source page any more, so the list cannot go stale unnoticed. The page's
  entry stays in the translated menu, as the English menu has it; the Labs site renders only the pages that exist,
  and every page already links its official English original.
- *The run goes one language per pull request* (items 1, 2 and 4). This pull request is the foundation: item 3
  above, the tool tests, and this plan. Then one pull request per language for de, fr and zh-CN (the whole book,
  the passes of the CamCraft guide), then nl, sv, ro, ja, es — the issue asks for one language in one pull
  request for those — and after them the other languages of the CamCraft guide.
- *The first language pull request also extends the CI pilot job.* `build --target labs` rewrites
  `pilot/scbook/index.md` from the languages and pages of the run, and the pilot job rebuilds the committed pages
  and fails on any difference; its SolidCraft step must cover the whole book of that run, or the index of the run
  and the index of the job must be kept apart.
- *One commit for the run.* Every language of the de, fr, zh-CN run translates from the same commit of
  SolidCraft's main: the commit at the start of the first language pull request, named in that run's
  `<lang>-check.json` (`commit`) and counted by `behind.py` against main. The other languages of later runs take
  the commit their run starts from, and say which.
- *The notice.* The pilot pages keep the pilot notice until a language pull request rebuilds them. The whole book
  carries the issue's notice — "not natively reviewed", the licences and the count of pages behind — set when the
  first language pull request changes the project notice for its language; the exact words are the issue's and
  the owner's, not this file's.

**Why.** At SolidCraft main `6bd4f8eb` (2026-12-30) the book is 44 pages, 265,936 words and 10,384 segments;
with the four pilot pages in the memory, each language still needs 231,343 words and 6,690 segments translated.
The pilot costed the whole book at about 2.6 translator hours and USD 27-34 list price per language
(pilot/scbook/README.md). The CamCraft guide run with the same tool went as one pull request per language
(CamCraftLabs#768, `pilot/docs-full`), and the issue asks for one language per pull request for item 4. A
language with pages still untranslated cannot pass the tool's own `check` — a missing segment fails it — so a
half language is not mergeable, and three languages in one pull request would be neither reviewable nor in
keeping with the runs before it. The generated page has no source file to anchor a translation memory to;
making it "the way it makes them" would mean carrying SolidCraft's Rust generator and translating its 31 command
guides (26,378 words per language), pages that are not of the book.

**Dropped.** One pull request for all three languages (unreviewable, against the per-language precedent of
CamCraftLabs#768). Partial-language pull requests (the tool's `check` fails a missing segment). Generating
`reference/commands.md` like SolidCraft does (above). Translating the menu's own titles by hand: they are
segments of `SUMMARY.md` and the run translates them like the rest.

**Cost to change.** If SolidCraft ships the page as a source page, `check` fails with the stale-list error; then
take it out of `generated` and the run translates it like any other page. A different pull-request unit needs no
tool change: the memory is shared, so a language pull request translates only what is open.
