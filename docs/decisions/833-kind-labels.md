---
issue: 833
summary: "each new issue gets exactly one kind label (`bug`, `enhancement`, `documentation`); the issue forms add it next to their own label (docs feedback: `documentation`; support report and help offer: `enhancement`), and the pick file is unchanged"
---

## CamCraftLabs#833 - every new issue gets a kind label

**Decided.** AGENTS.md asks for exactly one kind label on each new issue. The forms add it
themselves: `docs-feedback.yml` adds `documentation`; `support-report.yml` and `help-offer.yml`
(made by `support/gen_form.py`) add `enhancement`. Each keeps its own label.

**Why.** `coor next` gives no issue that lacks a label its pick order ranks
(NeoTech/agent-swarm#534). A label set by the form is visible in the repository. A support report
and a help offer add something (a support row, a tester for an ask); neither is a defect in our
code. A report of unsafe output goes to CamCraft as a bug, as the form says.

**What this does not change.** Only a person accepts a support report (`support-accepted`,
CamCraftLabs#105). An agent that is given a report or an offer must not add that label. If only
a person can take the next step, the agent marks the issue `needs-owner`, which the pick order
skips. Issues opened before this change, or without a form, keep the labels they have.

**Dropped.** Ranking `docs-feedback`, `support-help` and `support-report` in the pick file: the
file is outside this repository, and each new form would need another entry there.

**Cost to change.** One label in a form or in `support/gen_form.py`, and the test that reads the
docs feedback form.
