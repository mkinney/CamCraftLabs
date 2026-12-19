## CamCraftLabs#695 - Changelog fragment release inputs

**Decided.** User-facing plugin changes can be recorded as separate issue-named
Markdown files under changelog.d, assembled into a separate release input by
scripts/fragments/assemble.py. Historical changelogs remain intact. No fragment
is consumed automatically. There are no new dependencies.

**Why.** Independent change entries should not edit the same Unreleased lines.
A separate output lets release preparation review exactly what it will publish.

**Dropped.** Automatic deletion or publication: release cuts remain maintainer
work. This first piece does not change decision indexing or rule registries.

**Cost to change.** Update the assembler and fragment documentation together;
refresh open PRs to move changelog additions into their own fragment files.
