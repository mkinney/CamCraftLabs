---
issue: 921
summary: "Dutch joins the user-guide pilot and the /docs/ previews, not natively reviewed; Grok draft because the Gemini CLI is refused; final-pass corrections go through apply; glossary changes only proposed"
---

## CamCraftLabs#921 - Dutch pilot of the user guide on the docs site

**Decided.** Dutch (`nl`) is a fifth language of `pilot/docs-i18n`: the memory in `memory/nl`, the pages in
`pages/nl`, built at the pilot's CamCraft commit (`1a74f4d42a`) with the other four, and checked by the
`docs-i18n-pilot` job (`--lang nl`). The site lists it under CamCraft only (`/docs/camcraft/nl/`): `nl` is added to
`LANGS` in `scripts/site/docs_lib.py` and `docs_check.py` and to `CAMCRAFT_LANGS` in the site test; the SolidCraft
book has no nl pages. Merging publishes the pages, like the rest of `/docs/` (the `pages` job deploys `main`).

- **Draft on Grok, not Gemini.** The issue names a Gemini or Grok model. The Gemini CLI on the machine that did the
  work is refused by Google ("IneligibleTierError ... no longer supported for Gemini Code Assist for individuals"),
  so the draft ran on the `grok` CLI (model `grok-4.7`), 474 segments in 8 jobs. The claim comment notes this; the
  owner may object, and a Gemini re-draft can replace `memory/nl` before merge.
- **Not natively reviewed.** Every segment is `reviewed: no`, so every page has the tool's notice that no native
  speaker has read it, under the work-in-progress banner; the site adds its own "Unofficial. A machine translation"
  notice. No native term review exists for nl yet (unlike ro's `ro-review.tsv`).
- **Corrections through the tool.** The final pass changed no built page and no memory line by hand: each corrected
  segment was opened again and its new text was an answer to `apply`, with the token, link and number checks of a
  draft. `reviewed` stays `no`; `model` is `grok-4.7, labs-q921-qwen4 final pass`.
- **A Claude final pass over the first decisions.** The agent `labs-q921-qwen4` decided the flags first, but its name
  does not show a Claude model, and the issue asks for one. Claude Opus 5.5 then read each flagged segment, kept all
  61 decisions and corrected 22 segments (`model`: `grok-4.7, claude-opus-5-5 final pass`). `nl-final-pass.md` keeps
  both steps apart. Dropped: renaming the first pass, which would say something that nobody can show.
- **The glossary is not changed here.** Rows that do not fit Dutch (plate compounds *schrootplaat* and *opspanplaat*;
  the wire *offset* loanword; wire *threading* as *inrijgen*, not *schroefdraadsnijden*; inflected forms the check
  cannot match) are listed in `pilot/docs-i18n/nl-glossary-proposals.md` for someone who reads Dutch. The pages
  declare another sense where the tool allows it, and `nl-final-pass.md` explains each of the 4 remaining violations.
- **The wire offset keeps the loanword *offset*.** The glossary's *lengtecorrectie* and *gereedschapslengtecorrectie*
  are tool-length corrections (SIEMENS-840D-PGA-NL-2012 pp. 448, 504). A wire EDM offset is the path offset of the
  wire; the pages use *offset*, *draadoffset* and *baanoffset*, declared another sense. Dropped: forcing
  *lengtecorrectie* into these segments, which is what the draft did and what the final pass corrected.
- **Wire threading stays *inrijgen* / *inrijggat*.** The review model asked for *schroefdraadgat* (tapped hole)
  eleven times; the wire is threaded through a start hole, it is not tapped. The ro pilot kept *înfilare* the same
  way. Dropped: *schroefdraadgat* / *schroefdraadpunt*.

**Why.** The pilot pages are where a Dutch machinist can read the translation and send corrections through the
"Suggest a change" form, before whole books are translated with the same glossary. Building at the pilot's commit
keeps one source commit for all languages of the pilot and its CI job.

**Dropped.** A new pilot folder for nl at a newer CamCraft commit: a second set of pages, index and CI job for the
same 8 pages. Applying the glossary proposals in this PR: no native Dutch reader has decided them yet. Marking the
final pass as `reviewed: yes`: the pass is an agent, not a native reader. A Gemini draft: the CLI is refused on this
machine; the owner can ask for a re-draft on another machine before merge.

**Cost to change.** Removing nl: delete `memory/nl` and `pages/nl`, its section of `pages/index.md` and
`check.json`, and the `nl` entries in the site scripts, test and workflow. Applying a glossary proposal later:
change the rows, then `plan` and `apply` the segments it opens, and build again.
