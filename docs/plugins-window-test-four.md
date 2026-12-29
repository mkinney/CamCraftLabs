# The fourth window test (CamCraftLabs#1515): owner checks

The seven points of the third window test are answered on `main`: five are mended in code, each
with a test (PR #1535 and its two review fixes), and two were answered as SolidCraft limits
([decisions/1515-window-test-three.md](decisions/1515-window-test-three.md)). The issue's
"Done means" asks for one more thing: a window test with both plugins installed, at both sizes,
that no longer finds them.

An agent job ran that test on 2026-12-29 in the real app, on a hidden screen, at both sizes and with
a restart: [the run](https://github.com/mkinney/CamCraftLabs/issues/1515#issuecomment-8169590942)
(SolidCraft 0.76.0, both plugins built from `2ef819aa`). Its results are in the table. **Still open
are four things:**

- point 2: the row at both sizes, and your verdict on the view;
- point 3: your verdict;
- point 5: the casting mold at both sizes.

A person at a screen, or a job with a hidden screen, can fill in the empty cells. Only the owner gives
the verdicts. "After the run" says when #1515 can be closed.

## How to answer

- **"yes"** means: every step of the row was done at that size, and you saw everything that the row
  expects. Anything else is a **"no"**, also a step that was not tried and a point that is only partly
  gone. Write what you saw beside a "no". An empty cell is not an answer.
- **"yes (run)"** is a result of the run above, for the commit it names. It counts as a "yes". You may
  do the row again; the newer result then replaces it.
- A dash means that nothing is asked at that size.

## Setup

- The SolidCraft version that `tools/solidcraft-cli/pin.env` names at the commit you test (0.76.0
  since CamCraftLabs#1552; the plugins do not install in an older one), with both plugins
  installed: the artifacts `machinability-plugin` and `moldability-plugin` of the CI run of that
  commit of `main`. Write the commit here: ____
- The window at **1920 x 1080**, then again at **1280 x 720**.
- The parts and settings of each row are named in the row. They were measured on `main` at `93694a83`
  through the plugins' own check, without a window. `deep_slot.step` is in
  `data/machinability/solidcraft/`; `undercut.step`, `clean.step` and `boss.step` are in
  `data/mold/solidcraft/`.
- Machinability has its default settings.
- Moldability keeps its settings from one row to the next, so set them for each row (**Settings**, then
  **Run**, which saves them and checks the open design). The mold opens upwards (+Z), except in row 7.
  "The injection settings" are the plastic PP, injection molding and the machine PIM-Shooter 150A. "The
  casting settings" are the material "Aluminium casting alloy (A356 and similar)" and the way of making
  "Gravity, permanent metal mold". Not the sand process: **Make mold** makes no mold for it.

## The seven points

| # | Point | Steps | Expected | 1920 x 1080 | 1280 x 720 |
|---|---|---|---|---|---|
| 1 | Make it on an empty design (Machinability) | Open an empty design, enter the workspace Machinability, press **Make it**, answer the three questions | No box "The plugin did not run". The panel says that the design has no body to rate, and "Open a design with a solid body, then press Check part." Held by the package test `make-it-empty-design` | yes (run) | yes (run) |
| 2 | The deep narrow slot, tab Fix (Machinability) | Open `deep_slot.step`, **Check part**. The tab Fix shows step 1 of 6, "Deep and narrow pocket or slot". The line under "Where:" is the Wireframe line, without pressing **Why?**. Then do what that line says | The line is "Hidden behind others? Set SolidCraft's Visual Style to Wireframe.", and with Wireframe on, the slot's faces are in the picture in blue. The view **before** Wireframe is not part of this "yes" or "no": it is verdict 2 below. The line is held by `crates/machinability-plugin/tests/steps.rs` | | |
| 3 | 1280 x 720, tab Fix, a reason of four lines (both plugins) | Only to look at before verdict 3: open `undercut.step`, the injection settings, Moldability's **Check part**. The line above step 1 of 3 ("By hand: Open the feature toward the pull ...") takes four rows | No "yes" or "no": verdict 3 below decides this point | - | the run: still there, two rows of the step are left |
| 4 | Both panels after a restart | In Design press **Rate** and **Moldability** (at 1280 x 720 Moldability can be in the menu Plugins only), restart SolidCraft, open the workspace Moldability | The workspace shows only Moldability's own panel, not Machinability's | yes (run) | yes (run) |
| 5a | The view after Make mold, injection mold (Moldability) | Open `clean.step`; the injection settings; **Check part**, then **Make mold** | The button is on, and after the run the whole mold is in the picture, not the grey corner of the block's inside. Held by `crates/moldability-plugin/tests/must_fix.rs` | yes (run) | yes (run) |
| 5b | The same, casting mold | Open `clean.step` again, without the mold; the casting settings; **Check part**, then **Make mold** | The same as in 5a. The head says "0 to fix, 2 to consider"; that does not stop the button | | |
| 6 | Make mold with a "Must fix" open (Moldability) | Open `boss.step`; the casting settings; **Check part**; look at the head and at the tab Mold | The head says "Can't be made yet" and "1 to fix, 3 to consider"; the one to fix is "Cast wall too thin". The tab Mold says "The part has 1 to fix.", and **Make mold** is grey. Held by `crates/moldability-plugin/tests/must_fix.rs` | yes (run) | yes (run) |
| 7 | The lines before the first check (Moldability) | With any part open, save the casting settings with the direction -Z (**Settings**, then **Run**). Open a new design and look at the tab Fix before any check. Restart, and look once more in a new design | Both times the lines after "It checks:" name the aluminium, the gravity casting and "The mold opens: -Z (down)", not "Plastic: PP" and "injection molding". Held by `crates/moldability-plugin/tests/first.rs` | yes (run) | yes (run) |

The run names its sizes once for all points, and says it where it looked at one size only (point 2).
It did not always use the parts named here. The plugins changed after it (PRs #1550 and #1553), also
in the view after **Make mold**: both molds now go through the same new lines, so 5b tries them too.
The Wireframe line of row 2 now stands in the step itself, under the place, without **Why?**, so row 2
tries the new lines too.

## The owner's verdicts on points 2 and 3

Tick one box for each. No tick, or two, is no verdict.

- Verdict 2, the view of the step before Wireframe is on. The run saw that the view is still inside the
  block with only a thin outline, while the panel says "Blue on the part: the place of this step"; the
  Wireframe line stood then in **Why?**, about five scroll steps down, and now stands in the step itself,
  under the place, so row 2 asks for a new run.
  - [ ] Accept the answer: the view frames the slot's faces, other faces can still hide them, and the
        line under the place says how to see them, without **Why?**. The line is not in the status,
        because there it pushed the step out of sight at 1280 x 720 (1515-window-test-three.md,
        "Dropped").
  - [ ] Not accepted: ask for a mend. Say which.
- Verdict 3, the row squeeze at 1280 x 720.
  - [ ] Accept the answer: SolidCraft gives the rows (each table above the last gets at least four, the
        last is squeezed; `crates/plugin-panel/src/rows.rs`), and the plugin controls the text only.
  - [ ] Not accepted: ask for a mend (for example a shorter reason, which 1515-window-test-three.md
        dropped because #1498 needs the reason in sight). Say which.

Point 4 needs no verdict any more. Its answer was about SolidCraft 0.75.0; in 0.76.0 the run no longer
finds the point, so it is a point to pass like the others.

## After the run

- Commit this file when it is filled in, whatever the results are. For a "no", open an issue; that issue
  does not by itself close the point here.
- **#1515 can be closed only when both of these are true:**
  1. each of the rows 1, 2, 4, 5a, 5b, 6 and 7 has a "yes" or a "yes (run)" at both sizes;
  2. the verdicts 2 and 3 are both "Accept the answer".
- **In all other cases #1515 stays open.** A "no" stays until its mend is on `main` and the row has a
  "yes" in a new run at both sizes. A "Not accepted" asks for work: it stays until that work is on `main`
  and the owner then ticks "Accept the answer".
- The one exception: the owner waives a row or a verdict, or moves it to a named issue, in a comment on
  GitHub. Write the link to that comment here; without the link it does not count: ____
