---
issue: 1600
summary: "A listener writes at most a fixed number of cells on a design without a current check, the buttons first: the end of a very long list of an earlier check can stay below the empty rows"
---

## CamCraftLabs#1600 - A very long list of an earlier check

**Decided.** This is an exception to [1597-unchecked-design.md](1597-unchecked-design.md), which empties every row that
an earlier check left. In one run on a listener's fuel a plugin writes at most `LISTENER_CELLS` cells (its
`src/lists.rs`: 460 in Moldability, 300 in Machinability): first the page and every button that goes off, then the
empty rows of the short tables, then those of the longest one as far as the cells go. The end of a longer list stays
below the empty rows until the next **Check part** or, in Moldability, the next step into the workspace. A press runs
on the fuel of its entry and empties every row.

**Why.** Each emptied row costs fuel and SolidCraft stops a listener at 1,000,000. A run that is stopped draws nothing,
so the old buttons looked on. After a failed check of another design, 1,500 rows took 1,541,584 fuel. The CI measures
both plugins with 1,500 rows in every language, beside a check and without one, under the limits that it had before
(500,000, and 650,000 for the step into the workspace). With 360 cells Machinability took up to 538,209 (Japanese), and
18 of 23 languages were over the limit.

**Dropped.**
- One more listener for the rest of the rows: it needs an entry more, and Machinability has no room for one.
- A line that says that old rows follow: the status above the list says already that the design was not checked.

**Cost to change.** One number in each plugin. More cells need cheaper cells: the CI log has the fuel of each run.
