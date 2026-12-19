# docs/decisions - one file per PR

Each PR records the decisions that it made in its own file:

    docs/decisions/<issue>-<slug>.md      e.g. docs/decisions/2-ncfacts-schema.md for CamCraftLabs#2

The entry format follows CamCraft's `docs/decisions/README.md`: a heading, then what was decided, why, what was considered and dropped, and what it would cost to change later. CamCraft's own files write these as short bold-led paragraphs; use the same:

```markdown
## CamCraftLabs#N - <title>

**Decided.** What was chosen.

**Why.** The reason, with evidence.

**Dropped.** What was considered and not chosen, and why.

**Cost to change.** What a later change would need.
```

Only for critical decisions: the list is in [AGENTS.md](../../AGENTS.md) ("Decisions: critical ones only"). One PR, one file. A review fix on the same PR edits that PR's file, never the file of a different PR. A PR that decides nothing (a typo, a CI tweak) needs no file.

**Issue numbers.** Labs and CamCraft number their issues separately. Write each Labs reference as `CamCraftLabs#N`, never a bare `#N`. At fold-in, the CamCraft PR removes the front matter, renames the file to `<CamCraft issue>-<slug>.md`, adds a `## #<CamCraft issue> - <title>` heading above the Labs one, and keeps the `CamCraftLabs#N` references. CamCraft's release cut then gathers the file into its `RECOMMENDED.md`.

## Decision index

The index is not a file. This command makes it from the decision files, newest issue first:

```sh
python3 scripts/layout/decisions.py            # the table
python3 scripts/layout/decisions.py --check    # what CI runs
```

Each file gives its own index line in front matter, above the heading:

```markdown
---
issue: 695
summary: "one line for the index, in double quotes (a JSON string)"
---

## CamCraftLabs#695 - <title>
```

A file without front matter is listed with its heading. Nobody adds a row here: every PR would change the same place ([layout.md](../layout.md)).
