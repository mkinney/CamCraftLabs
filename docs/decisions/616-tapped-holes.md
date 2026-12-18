## CamCraftLabs#616 - machinability: tapped holes from the geometry, confirmed in the design

**Decided.**

1. **A proposal is a list, not a finding.** `machinability::tapped::find` groups every hole whose diameter is a tap drill (`tapdrills::thread_for`) by its thread, into `Analysis::tapped`. A group that is not confirmed gives no finding, so it costs no points and does not change a requirement verdict ("no note").
2. **The confirmation is kept in the design, as the requirement and the intent are.** The plugin's `storage@0.1` document gets the key `tapped`: a list of thread names (`["M5 x 0.8", "1/4-20"]`). `data_format` stays 1: the key is optional and older versions keep it. **Confirm threads** (`tap-confirm`, a top button of the panel) confirms every proposal of the rating shown in one click, writes only when the list changes (one undo step), and rates again. The rating's proposals are kept in the plugin's user storage with the design id, so a click on one design never confirms another's. Scripts give `thread` or `remove`.
3. **A thread the hole feature names is used without a question.** SolidCraft's plugin interface (STEP export, `model.faces`) carries no hole or thread data; the only text per face is its `name`. A hole face whose name reads as a thread with a standard tap (`M6x1`, `Tapped hole 1/4-20 UNC`) gives `Settings::hole_threads`, and the hole is checked as that thread.
4. **The check is MACH-THREAD's.** Each confirmed hole is a thread of 2 x its diameter (MIL-HDBK-727 p. 4-97); a blind one also gets the room check, now `taproom.rs`. The 1/4-20 clearances are the handbook's (10.2 mm plug, 5.8 mm bottoming, as the issue gives them). Every other thread keeps the earlier rule, 5 pitches (plug) and 1.5 pitches (bottoming): the handbook's tables are inch only and no other row was given. The finding gives the deepest full thread the hole allows with each tap.

**Why.** The issue asks for a proposal the user confirms with one click, kept with the design's machining intent; the requirement and the intent already live in that document with the same write-only-on-change rule.

**Dropped.** A finding per proposal with a "confirm" fix button: it would have cost points or needed a zero-point rule, and changed requirement verdicts. Per-group buttons: SolidCraft 0.60.2 panel rows above the list are text only. More inch table rows: not invented without the table.

**Cost to change.** More handbook rows: `taproom::TABLE`. Another storage form: raise `data_format`.
