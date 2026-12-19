---
issue: 34
summary: "Findings for users: one shared form (what, why, severity, suggestions, rule id), `findings` crate, renderers, nc-lint guidance for all 20 rules"
---

## CamCraftLabs#34 - Findings for users: one common form

**Decided.** A new crate `findings` holds one finding form for all tools: `tool`, `rule_id`, `severity`, `what`, `location` (file, line, block, detail for operation/face/edge), `why` (text, measured, limit, source), `suggestions` (fix, trade-off, sure or unsure) and `no_safe_suggestion`. A finding has suggestions or a reason for none, never both and never neither (`Finding::validate`). The crate has a terminal renderer, a Markdown renderer (most serious first) and a JSON `Report` with `schema_version` 1 as the data for the web pages. The severity scale is `unsafe`, `will_fail`, `costly`, `note`.

**Decided.** nc-lint rules get four new optional keys: `impact` (the shared scale), `why`, `suggest` (list of `fix`, `trade_off`, `sure`) and `no_safe_suggestion`. The existing rule `severity` (error, warning) stays the gate that fails a lint run; `impact` only says how serious the problem is for the user. All 20 shipped rules have guidance, and a test fails if a shipped rule has none. `nc-lint lint --format brief|text|markdown|json` picks the output; `brief` is the old line and stays the default, so the lane and the pilot scripts do not change.

**Decided.** Rule files are read with the guidance keys optional. A rule without guidance still gives a valid finding: the why falls back to the rule's fact and it says "no guidance written yet". Rule files of other open PRs therefore still load; the test over the shipped files makes the gap visible when they are merged.

**Why.** One form means that a machinist reads every tool the same way, and the web pages and PR comments need no per-tool code. Requiring "suggestions or a stated reason for none" stops a tool from guessing a fix it cannot know (a missing T word, a mistyped word). `sure = false` carries the "the tool is not sure" rule of the issue into the data. `serde` and `serde_json` are already used by `ncfacts`, so there is no new dependency.

**Dropped.** Making the guidance keys required: it would break the rule files of PRs that are open at the same time. Replacing the rule `severity` by the shared scale: the gate and the user's view are two questions, and the lane and its reports depend on error/warning. A Markdown table renderer: one list reads better in a PR comment when a finding has several fixes. Measured value and limit for every rule: only the numeric checks (`word_range`, `max_per_block`) measure a number; for the others the field is left out instead of invented.

**Cost to change.** Adding a field to the form: raise `SCHEMA_VERSION` and update the renderers; the validator and the seeded-case test point out every tool that must fill it. The severity names are in the JSON, so renaming one breaks the pages.

**Not done here (remains on CamCraftLabs#34).** cl-check (draft PR #21) and the formula checks (draft PR #30) are not on `main`, so they cannot emit the form yet; each needs `findings` as a dependency, a seeded case per rule and a README example when its PR merges. The README example for those two, and the web page data consumers (#27, #31, #33), follow with them.
