---
issue: 920
summary: "Swedish joins the user-guide pilot and the /docs/ previews, not natively reviewed; Grok draft, two local reviews, Claude final pass; corrections go through apply; glossary changes only proposed; threading verb = träda"
---

## CamCraftLabs#920 - Swedish pilot of the user guide on the docs site

**Decided.** Swedish (`sv`) is a fifth language of `pilot/docs-i18n`: the memory in `memory/sv` (451 segments), the
pages in `pages/sv`, built at the pilot's CamCraft commit (`1a74f4d42a`) with the other four, and checked by the
`pilot` job (`--lang sv`). The site lists it under CamCraft only (`/docs/camcraft/sv/`): `LANGS` in
`scripts/site/docs_lib.py` and `docs_check.py`; the SolidCraft book has no sv pages. The text went through four
passes: a Grok draft (the issue allows "a Gemini or Grok model"; the Gemini CLI is retired), two reviews by a local
open model (65 flags), and a Claude final pass that agreed, disagreed or partly with every flag and stored the 31
corrections through `apply`. `check` reports 0 page errors and 0 glossary violations for sv.

- **Not natively reviewed.** Every segment is `reviewed: no`, so every page has the work-in-progress banner and the
  notice that no native speaker has read it. The sv glossary rows are the #593/#756 passes, not a review of this
  pilot; a native reviewer confirms the terms the pass chose (11 proposals, none applied).
- **Corrections through the tool.** No built page and no memory line was changed by hand: each corrected segment was
  opened again and its new text was an answer to `apply`, with the token, link and number checks of a draft.
  `model` of such a segment is `grok-4.7, claude-opus-5-5 final pass`; `reviewed` stays `no`.
- **The glossary is not changed here.** Rows that do not fit Swedish or the wire EDM sense (slug, die, the threading
  verb and hole, the lead-in, condition, wire guide, offcut, reentrant) are listed in
  `pilot/docs-i18n/sv-glossary-proposals.md` for someone who reads Swedish. The pages declare another sense where
  the tool allows it (the lead-in is *anlopp*, not the thread-lead *stigning*; the wire threading is not *gängning*).
- **The threading verb is *träda*** (present *träder*, imperative *träd*, participle *trädd*; *trädningshål*). The
  final pass argued it twice; the public dictionary (sv.wiktionary, 2026-12-21) confirms the verb *trä* (variant
  *träda*, "to pass a thread, wire or cord through an opening", example with *tråden genom nålsögat*), while *tråda*
  is a different verb (hair removal, dialectal treading). The native reviewer should confirm it first.
- **WCS keeps the enforced expansion.** The glossary row for WCS (medium) gives *arbetsstyckskoordinatsystem* /
  *koordinatsystem*; the pages expand it where the English says WCS, and the app row **WCS** stays English through
  its token. The review flag to keep the bare abbreviation was disagreed with: the check would report it.
- **`check.json` is regenerated whole.** It now carries sv and the current de and fr numbers: the glossary review of
  #756 merged after the ro pilot regenerated the report, so de and fr report a few more violations than the README
  tables. That drift is older than this pilot; only the sv section is new work.

**Why.** The pilot pages are where a Swedish machinist can read the translation and send corrections through the
"Suggest a change" form, before whole books are translated with the same glossary. Building at the pilot's commit
keeps one source commit for all languages of the pilot and its CI job.

**Dropped.** Applying the glossary proposals in this PR: a term without a native reader would replace the draft's
word without evidence. Marking the final pass as `reviewed: yes`: the pass is a model, not a native reader. A native
review or a new pilot folder at a newer CamCraft commit: out of scope until a Swedish reader signs off on this
pilot. Updating `usage.json`: the ro pilot did not, and the sv run had no batch-API token accounting to record.

**Cost to change.** Removing sv: delete `memory/sv` and `pages/sv`, its section of `pages/index.md` and
`check.json`, and the `sv` entries in the site scripts, test and workflow. Applying a glossary proposal later:
change the rows, then `plan` and `apply` the segments they open, and build again.
