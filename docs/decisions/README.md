# docs/decisions - one file per PR

Each PR records the decisions that it made in its own file:

    docs/decisions/<issue>-<slug>.md      e.g. docs/decisions/2-kg-facts-schema.md

The format is the same as in CamCraft (`docs/decisions/` there), so a file moves into CamCraft with its code at fold-in:

- a `## #N - <title>` heading;
- **Decided:** what was chosen;
- **Why:** the reason, with evidence;
- **Dropped:** what was considered and not chosen, and why;
- **Cost to change:** what a later change would need.

One PR, one file. A review fix on the same PR edits that PR's file, never the file of a different PR.

## Decision index

| Issue | Decision | File |
|---|---|---|
| #1 | nc-lint pilot: dialect rules as TOML data, rs274 read-back as a non-blocking lane | [1-nc-lint-pilot.md](1-nc-lint-pilot.md) |
