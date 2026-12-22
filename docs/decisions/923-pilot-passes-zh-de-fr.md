---
issue: 923
summary: "zh-CN, de and fr pilots through the four review passes as ro: two local-model reviews, a Claude final pass, corrections through apply, glossary unchanged (proposals only)"
---

## CamCraftLabs#923 - zh-CN, de and fr pilots through the same review passes as ro

**Decided.** The three pilot languages that #773 drafted now carry the same four-pass record as Romanian (#883):
a meaning review and a page review by the local open model (Qwen4, `qwen4-35b-a3b-nibbler`), and a final pass by
Claude Opus 5.5 that decided every flag with a reason. The agreed and partly-agreed corrections went through
tools/docs-i18n only: each corrected segment was opened again (its memory line deleted) and its new text was an
answer to `plan`/`apply`, with the token, link and number checks of a draft. The `model` of such a segment is
`claude-sonnet-5-5, claude-opus-5-5 final pass`; `reviewed` stays `no`.

- **One PR for the three languages.** The passes share one harness, one verdict format and one regenerated
  `check.json`; splitting would leave the report and the README inconsistent between the three PRs.
- **The glossary is not changed here.** Rows that do not fit these languages (a blind pocket is not a blind hole;
  a wire trim is not a CAD trim; *sortie* is not the verb "exit") are listed in
  `pilot/docs-i18n/<lang>-glossary-proposals.md` for someone who reads the language. `ro-glossary-proposals.md`
  already proposes the same kind of additions.
- **Remaining violations are explained, not hidden.** zh-CN keeps 2, de keeps 5 (one *boundary* was fixed by the
  pass), fr keeps 7; each is explained with its segment in the language's final-pass file.
- **The review model's misses are recorded.** Where the local model collapsed into a placeholder answer, the batch
  was asked again with a stricter prompt; the two flags the agent added itself (de themes, fr themes, both marked
  in the flag files and in the final-pass documents) are in the verdict tables as such.
- **The draft stands.** The #773 translations had 0 page errors and the final pass changed 66 of 1506 segments
  (28 zh-CN, 21 de, 17 fr); no draft was redone. The PR review then found *plate* still translated as steel plate in
  zh-CN; five segments were corrected the same way (four of them new), so 70 segments differ from the draft.

**Why.** The issue asks that every pilot language can go to a native reader in the same shape: banners, notices,
verdicts, explanations of the remaining violations and proposals for the glossary. Corrections through the tool
keep the guarantees of a draft: a corrected segment cannot change a code span, a link, a number or the page
structure without `apply` refusing it. The review model is the configured local model (Qwen4,
`qwen4-35b-a3b-nibbler`); it is not a native speaker, and the documents say so.

**Dropped.** A new draft at a newer CamCraft commit: the pilot pages stay at `1a74f4d42a` for all languages.
Applying the glossary proposals: a native reviewer decides them. Marking the corrected segments `reviewed: yes`:
the final pass is a model, not a native reader. One PR per language: see above.

**Cost to change.** A native reader may overturn verdicts; every correction is a memory record whose `model`
names the final pass, so it can be opened again and re-answered like any segment. The proposals are one file per
language; applying one is a normal glossary PR plus a re-check.
