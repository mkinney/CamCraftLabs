## README matches main (no issue; the PR refs the issues it names)

**Decided.** README.md is rewritten to describe `origin/main` at 6fa1313 (after PR #63, `graphify-import`, CamCraftLabs#58). The utilities table has one row for each tool with its state and the issue for what remains. Each tool has a short section with a run command. The sections for `nc-lint` (five rule sets, the nightly lane), `ncfacts`, `camcraft-audit`, `nc-sim`, `cl-check`, `never-crash`, `mutation-check`, `hygiene`, `refs` and `formulas`, `review-card` and `review-tui`, `data/`, `schema/` and the council reports are new or updated. Stale "in review" and "Available when PR #N merges" text is removed, and the blank line before "support-status" is restored.

**Why.** The README had fallen behind what merged. A reader could not find half of the tools.

**Dropped.** Per-rule and per-fact counts (they change with each PR and live in their own docs). A rewrite of the Words, Provenance, Rules and Licence sections: they are still correct.

**Cost to change.** None: documentation only. The state column must be updated by each PR that finishes a part of an issue.
