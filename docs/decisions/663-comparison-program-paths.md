---
issue: 663
summary: "Keep program-path spaces and tabs when comparing checker and interpreter evidence"
---

## CamCraftLabs#663 - Preserve selected program names in comparisons

**Decided.** The comparison CLI preserves leading and trailing spaces and tabs
in each program path. Only empty lines and lines whose first character is `#`
are ignored, matching the shell runner's existing list behavior. JSON structure,
error matching and exit handling are unchanged.

**Why.** Our synthetic CLI regression shows that stripping a selected name can
read a different program and its evidence when both names exist. A name made
only of spaces or tabs can disappear from the result. Selecting the wrong
evidence undermines a checker comparison even when it prints a clean result.
The implementation follows our own shell harness, with no external source.

**Dropped.** Trimming names in the runner as well would change which files are
checked. Rejecting every path containing boundary whitespace would exclude
names that the runner already supports. Neither is necessary to retain program
identity. Broader path validation and report freshness are separate work.

**Cost to change.** A future list format must update every consumer together and
provide a migration for literal whitespace. This does not repair saved reports
and does not expand support for newline characters in filenames.

**Fold-in.** Target CamCraft's external comparison test tooling; no dependency
added. Draft CamCraft issue: "Preserve literal program names when comparing
post-checker and rs274 reports; port the synthetic decoy-file CLI regression."
LinuxCNC remains an external program in its own container, never linked or
vendored. CamCraft's maintainer decides the fold-in.
