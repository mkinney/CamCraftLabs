---
issue: 883
summary: "Romanian joins the user-guide pilot and the /docs/ previews, not natively reviewed; final-pass corrections go through apply; glossary changes only proposed; setup = amplasare"
---

## CamCraftLabs#883 - Romanian pilot of the user guide on the docs site

**Decided.** Romanian (`ro`) is a fourth language of `pilot/docs-i18n`: the memory in `memory/ro`, the pages in
`pages/ro`, built at the pilot's CamCraft commit (`1a74f4d42a`) with the other three, and checked by the
`docs-i18n-pilot` job (`--lang ro`). The site lists it under CamCraft only (`/docs/camcraft/ro/`): `LANGS` in
`scripts/site/docs_lib.py` and `docs_check.py`; the SolidCraft book has no ro pages. Merging publishes the pages,
like the rest of `/docs/` (the `pages` job deploys `main`).

- **Not natively reviewed.** Every segment is `reviewed: no`, so every page has the tool's notice that no native
  speaker has read it, under the work-in-progress banner; the site adds its own "Unofficial. A machine translation"
  notice. Only the glossary terms had a native review (`data/glossary/ro-review.tsv`).
- **Corrections through the tool.** The final pass changed no built page and no memory line by hand: each corrected
  segment was opened again and its new text was an answer to `apply`, with the token, link and number checks of a
  draft. `reviewed` stays `no`; `model` names the draft model and the final pass.
- **The glossary is not changed here.** Rows that do not fit Romanian (an MCP *tool* is not a *sculă*; wire
  *threading* is not *filetare*; inflected forms the check cannot match) are listed in
  `pilot/docs-i18n/ro-glossary-proposals.md` for someone who reads Romanian. The pages declare another sense where
  the tool allows it, and `ro-final-pass.md` explains each of the 21 remaining violations.
- **Setup = *amplasare*.** The glossary marks the native reviewer's *amplasare* as the word to use for setup
  (`data/glossary/ro.tsv`). The draft mixed *prindere*, *așezare* and *amplasare*; the pages now use *amplasare*,
  and *poziționare* for placing a part or fixture (Locate), so that the two do not share a word.
- **Offset stays *offset*.** The same glossary note asks for the reviewer's *compensa* for offset. This pass did not
  apply it: *compensa* is a verb, and the pages already use *compensarea* for compensation next to the offsets. The
  question is first on the reviewer sheet; *offset* is also the word of the Romanian HEIDENHAIN cycle manual.
- **A count with a thousands comma gets words.** The number check keeps `2,048` as written, and a Romanian reader
  takes the comma for a decimal sign. The segment (answered again through `apply`) adds the count in words after the
  number: "2,048 (două mii patruzeci și opt) de vârfuri". Dropped: `2048` or `2.048`, which the check refuses.

**Why.** The pilot pages are where a Romanian machinist can read the translation and send corrections through the
"Suggest a change" form, before whole books are translated with the same glossary. Building at the pilot's commit
keeps one source commit for all languages of the pilot and its CI job.

**Dropped.** A new pilot folder for ro at a newer CamCraft commit: a second set of pages, index and CI job for the
same 8 pages. Applying the glossary proposals in this PR: a reviewer's term would be replaced by ours without a native
reader. Marking the final pass as `reviewed: yes`: the pass is a model, not a native reader.

**Cost to change.** Removing ro: delete `memory/ro` and `pages/ro`, its section of `pages/index.md` and `check.json`,
and the `ro` entries in the site scripts, test and workflow. Applying a glossary proposal later: change the rows,
then `plan` and `apply` the segments it opens, and build again.
