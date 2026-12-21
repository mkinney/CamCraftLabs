---
issue: 922
summary: "Japanese joins the user-guide pilot and the /docs/ previews, not natively reviewed; Grok draft because the Gemini CLI cannot run here; final-pass corrections go through apply; glossary changes only proposed"
---

## CamCraftLabs#922 - Japanese pilot of the user guide on the docs site

**Decided.** Japanese (`ja`) is a fifth language of `pilot/docs-i18n`: the memory in `memory/ja`, the pages in
`pages/ja`, built at the pilot's CamCraft commit (`1a74f4d42a`) with the other four, and checked by the
`docs-i18n-pilot` job (`--lang ja`). The site lists it under CamCraft only (`/docs/camcraft/ja/`): `ja` is added to
`LANGS` in `scripts/site/docs_lib.py` and `docs_check.py` and to `CAMCRAFT_LANGS` in the site test; the SolidCraft
book has no ja pages. Merging publishes the pages, like the rest of `/docs/`.

- **Draft on Grok, not Gemini.** The issue names a Gemini or Grok model. The Gemini CLI cannot run from this
  agent's sandbox (EPERM on its own credential file), and the sv/nl pilots report Google refusing it, so the draft
  ran on the `grok` CLI (model `grok-4.7`), 451 segments in 7 jobs. The claim comment notes this; the owner may
  object, and a Gemini re-draft can replace `memory/ja` before merge.
- **Not natively reviewed.** Every segment is `reviewed: no`, so every page has the tool's notice that no native
  speaker has read it, under the work-in-progress banner; the site adds its own "Unofficial. A machine translation"
  notice. No native term review exists for ja yet (unlike ro's `ro-review.tsv`).
- **Corrections through the tool.** The final pass changed no built page and no memory line by hand: each corrected
  segment was opened again and its new text was an answer to `apply`, with the token, link and number checks of a
  draft. `reviewed` stays `no`; `model` is `grok-4.7, labs-q922-qwen4 final pass`. 16 segments were corrected:
  11 from the review flags and 5 of the same kinds the page review had missed (found by a sweep of the pages).
- **A Claude final pass over the first decisions.** The agent `labs-q922-qwen4` decided the flags first, but its name
  does not show a Claude model, and the issue asks for one. Claude Opus 5.5 then read all 451 segments, kept 58 of the
  60 decisions and corrected 56 segments (`model`: `grok-4.7, claude-opus-5-5 final pass`). `ja-final-pass.md` keeps
  both steps apart. Dropped: renaming the first pass, which would say something that nobody can show.
- **The glossary is not changed here.** Rows that do not fit Japanese (the wire *threading* sense, *kerf*, the MCP
  *tool* sense, the app *control* sense, *occurrences*, *flutes* as a part, the app's *tool library*) are listed in `pilot/docs-i18n/ja-glossary-proposals.md`
  for someone who reads Japanese. The pages declare another sense where the tool allows it, and the ja check ends
  with 0 violations, so nothing remains to explain.
- **The wire threading hole keeps the draft's *結線穴*.** The glossary's *ねじ切り* is the screw-thread sense; the
  hole is predrilled and the wire is threaded through it, so the review model's *ねじ穴* (a tapped hole) was
  refused. *結線穴*/*結線点*/*結線します* are consistent over the two wire pages; the term is proposal 1 for a
  native reader. Dropped: *ねじ穴*.
- **MCP tools are *ツール*, app controls are *コントロール*.** The glossary enforces *工具* and *制御装置* for both
  senses; the MCP page and the UI segments declare another sense and use the software words, as the ro pilot did
  for its software *tool*. Dropped: keeping *工具* for MCP tools, which reads as hardware.
- **The review model's noise was not acted on.** 37 of its 59 page flags listed a glossary term and concluded
  "Correct" itself. Two more were first refused because the glossary enforces *刃数* and *工具管理*; the Claude final
  pass agreed with both, because the glossary words have another sense there.

**Why.** The pilot pages are where a Japanese machinist can read the translation and send corrections through the
"Suggest a change" form, before whole books are translated with the same glossary. Building at the pilot's commit
keeps one source commit for all languages of the pilot and its CI job.

**Dropped.** A new pilot folder for ja at a newer CamCraft commit: a second set of pages, index and CI job for the
same 8 pages. Applying the glossary proposals in this PR: no native Japanese reader has decided them yet. Marking
the final pass as `reviewed: yes`: the pass is an agent, not a native reader. A Gemini draft: the CLI cannot run on
this machine; the owner can ask for a re-draft on another machine before merge.

**Cost to change.** Removing ja: delete `memory/ja` and `pages/ja`, its section of `pages/index.md` and
`check.json`, and the `ja` entries in the site scripts, test and workflow. Applying a glossary proposal later:
change the rows, then `plan` and `apply` the segments it opens, and build again.
