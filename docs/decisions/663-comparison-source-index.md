---
issue: 663
summary: "Index source blocks once when locating interpreter diagnostics"
---

## CamCraftLabs#663 - Index comparison source blocks

**Decided.** Build one map from trimmed, upper-case, nonempty source blocks to
all their 1-based line numbers per program. Locate each interpreter diagnostic
through that map. Keep every candidate, even beyond the five-line display
preview; only a unique candidate may agree with a checker finding. A diagnostic
without block text stays unlocated, including when the program has blank lines.

**Why.** Repeatedly splitting and scanning the entire program for each diagnostic
made the harness quadratic in program lines and diagnostic count. Synthetic
runs with one diagnostic per distinct block took 35.47/138.70/568.49 ms for
1,000/2,000/4,000 blocks before this change and 0.40/0.75/1.59 ms after it
(three-run medians on one host). Old and new comparison results matched exactly.
The regression mixes 2,000 distinct blocks, a case-normalized duplicate, blank
lines and a diagnostic without block text to preserve conservative matching.
These inputs are our own synthetic programs; no controller output is copied.

**Dropped.** Keeping only the first matching line could falsely claim agreement
for repeated blocks. Keeping only five candidates would understate ambiguity.
Rescanning each program preserves semantics but scales poorly.

**Cost to change.** The index uses memory proportional to source text and line
count. A future streaming implementation must preserve normalization, complete
candidate counts, unique-line agreement and the existing comparison JSON format.
The GPL interpreter remains an external program in its own container. No new
dependency, schema or machine-output acceptance rule is introduced.
