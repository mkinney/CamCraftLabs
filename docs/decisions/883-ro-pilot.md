---
issue: 883
summary: "Romanian joins the docs translation pilot: ro memory and pages at the pilot commit, ro in the pilot CI and the site previews, a glossary-proposal file, and the check regenerated for all four languages"
---

## CamCraftLabs#883 - Romanian pilot of the user guide

**Decided.** Romanian becomes the fourth language of the `pilot/docs-i18n` pilot, built the same way as zh-CN,
de and fr: `tools/docs-i18n` at CamCraft `1a74f4d42a`, the job files, the glossary of `data/glossary`, and the
work-in-progress banner and the unreviewed notice on every page. The ro memory (451 segments) is committed under
`pilot/docs-i18n/memory/ro`, the pages under `pilot/docs-i18n/pages/ro`, and `ro` joins the pilot CI job,
`LANGS` of `scripts/site/docs_lib.py` and the languages of `scripts/site/docs_check.py`, so the site serves
`/docs/camcraft/ro/`. The glossary rows stay as they are: the changes the pass proposes are in
`data/glossary/ro-proposals-883.md`, for a Romanian reader to decide. `pilot/docs-i18n/check.json` is
regenerated for all four languages on today's glossary.

**Why.** The issue asked for the pilot language with the site preview, the proposal file and the decision file;
ro is in the plan's group 2 (PLAN.md) with a native reviewer in the glossary work. The check runs on the
glossary of `main` because the pilot CI fetches no glossary of its own; the de and fr numbers moved with the
glossary passes of #756, #781 and #810, and the README says so.

One agent (`labs-q883-qwen4`) translated and checked; the four-pass review of the issue (Gemini draft, two
local reviews, a Claude final pass) was not run. The pages keep the banner and the notice that no native
speaker has read them, and the README and the PR say this plainly, so the owner can decide whether the passes
still matter before any fold-in.

**Dropped.** Bending the translation to the glossary where a row has no word for the sense the guide uses: the
23 ro violations stand, each explained in the pilot README and proposed a fix in the proposal file (the same
choice the zh-CN and de pilots made). Applying any glossary row: the issue says the rows stay until a Romanian
reader decides. `--target project`: the pilot pages stay Labs previews. Adding ro to the SolidCraft book pilot:
that pilot has no ro memory, and the site builds a language per project from what exists.

**Cost to change.** Low: ro is additive — one memory folder, one pages folder, one name in two `LANGS` sets and
one `--lang ro` in the CI step. Dropping ro later removes those and nothing else changes. A fold-in to CamCraft
would repeat the pilot's fold-in path (its AGENTS.md, a CamCraft issue linking here).
