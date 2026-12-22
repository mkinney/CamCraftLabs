---
issue: 663
summary: "Preserve trailing line breaks in the postcheck harness and rs274 lane program-root paths"
---

## CamCraftLabs#663 - Preserve the selected program root

**Decided.** Both the postcheck harness and external rs274 lane capture the
physical program-root path with a trailing slash sentinel, then remove only
that sentinel. Shell command substitution cannot strip a newline belonging to
the directory name.

**Why.** Capturing `pwd` directly strips trailing newlines. With sibling roots
`parts` and `parts` followed by a newline, both tools could read the first root
when the caller selected the second, producing evidence for another program.
Independent subprocess regressions use different contents in these two roots.

**Dropped.** Refusing newline roots: the shell can preserve them without adding
a dependency or changing the list format. Fixing only the harness: the lane
would shorten the path again before creating its input archive.

**Cost to change.** Two shell path captures and their regression tests. No report
schema, controller rule, dependency or GPL boundary changes. This does not
claim arbitrary newline support for other path arguments or list entries.

**Fold-in.** Carry both captures and tests into CamCraft's external interpreter
test tooling alongside the harness from `663-post-checker.md`. No new dependency.
