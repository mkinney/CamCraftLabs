---
issue: 1546
summary: "The fourth window test's left points: the jaws' line drops when the jaws are gone, the step's place follows the cleared selection, and the two Undo-versus-click lines are answered as SolidCraft does not allow"
---

## CamCraftLabs#1546 - The jaws' line drops with the jaws, and the Undo-versus-click lines answered

The coordinator's audit of #1546 lists what the reviews of PR #1553 left for the next PR. This PR
mends what the plugin can mend, and answers the rest with the reason why SolidCraft does not
allow it, as the issue's "Done means" asks.

**Decided.**

- **After Show jaws and Undo, the panel said that the jaws are drawn** (the audit's first point): the
  line of the jaws is kept with the jaws that it tells of (`jaws_line.rs` `JawsLine`: the text, and each
  jaw as the `inspect.measure` reply had it), in the panel file and in the rating's record. Whoever
  shows it, a press (`component/step.rs` `draw_kept`) or the listener (`listen::fresh`), asks
  `jaws_line::now`: it stands only while each of those jaws is in the design, unchanged; else the
  rating's plain line `status.rated` stands. What is kept is never changed by what is shown, so a Redo
  has the line again. A first version kept a mark "this is the jaws' line" that each press had to carry
  on; two orders of presses lost it and the line came back (the review of PR #1565). Nothing is
  remembered now. The listener reads the jaws only when the kept status is their line, so the ordinary
  run has no more to do. Tested in `tests/said_last.rs` and `sequence-tests/show-jaws-undo.json`.
- **Other lines that were remembered in the same way**, found by looking through both plugins:
  - On a design without a rating, the line of **Show jaws** and the reason of a failed check
    (`unrated.rs`), and in Moldability the reason of a failed check (`kept.rs` `Failed::as_of`), stood
    for as long as the design was open, also after an Undo or when it got a body. They are now kept with
    the shape that they are about, and stand only while the design has it; an Undo brings them back.
    The listener cannot clear the panel, so the rows of both pages are counted when the reason is kept,
    and the longer one's are emptied. A shape that cannot be measured says nothing against a reason, but
    jaws that cannot be measured are not said to be drawn.
  - **Back**, **Next**, **Why?** and **Other way** on a changed design kept "The design has changed" in
    the panel file, and after the Undo the design is the checked one again. That line is now only drawn.
- **After Show jaws, the tab Fix could still say "Where: blue on the part."** (the audit's fourth
  point): the run clears the selection before it fits the view, so nothing is blue. **Show jaws**
  now rewrites the kept panel's steps whose place is `step.place.blue` to `step.place.all` ("see the
  tab All"), in the panel's own language (`steps::places::unblue`, called from
  `component/show_jaws.rs` `say_line`). Both plugins' tabs read the kept step's place, so the tab
  All follows too. Tested in `tests/steps.rs`.
- **The three translations of `status.check_back`** (the audit's fifth point): Hungarian "a lépői"
  is not a form of "lépés" and now says "a lépései"; German "seine Schritte" and Dutch "zijn
  stappen" named the steps of the part while the sentence names the check's, so they say "ihre
  Schritte" and "de stappen". Only the words the reviews named were changed; the rest of the
  catalogs stay as they are.
- **The command table of `docs/machinability-plugin.md`** (the audit's sixth point): `select.set`
  and `view.fit` now say that Show jaws uses them, as the table of the fix entries already does.

**Answered: why SolidCraft does not allow the mending.**

- **After a fix, a click, Undo and Redo, Machinability said that faces are selected when none are**
  (the audit's second point): SolidCraft gives the plugin no read of the selection — the plugin
  calls `select.set` and never a read of it — and the listener runs read-only: its `user_storage`
  writes stay in the scratch session and are never published (`solidcraft` v0.76.0
  `crates/engine/src/plugin/events.rs`, `publish_listener` keeps only the panel data). The token
  cannot tell the two apart either: the token a plugin's own run commits is not known during the
  run (`rated.rs` `design_only`), so after a click the listener sees the same shape under a token
  newer than the record's, exactly as after an Undo and a Redo. Any rule that drops the click's
  true line would drop it after every click; any rule that keeps it keeps it after the Redo too.
  A mending needs the host to say which of the two happened (an Undo/Redo event, or a listener
  whose writes persist); that is the owner's and the maintainer's word, not this PR's.
- **Moldability: Make mold, Undo, click a finding, Redo, Undo said "Selected the faces of the
  finding" with nothing selected** (the audit's third point): the same two walls, and one more.
  At the last Undo the record holds what the click said, with the mold kept for the Redo, under a
  token newer than the record's — the very state `tests/stale.rs`
  `an_undo_of_the_mold_does_not_say_that_the_place_is_blue` holds: there the click's line must
  stand, because a click after the Undo selects faces. The two histories differ only in what the
  listener saw in between (the mold at the Redo), and the read-only listener cannot keep that. No
  function of the record, the token and the shape gives both answers. `main` had this before
  #1553 too. As above: the host would have to tell an Undo from a click.

**Dropped.** A new status line for the jaws gone ("The jaws are not drawn…") was considered and
dropped: it would need a translation in all eighteen catalogs that no native speaker has read,
which is the kind of finding this issue's own reviews produced, and `status.rated` ("Rated the
design as it is now.") is true after the Undo. Rewriting the step's place back to blue when **Next**
or **Back** selects the faces again was dropped for the same plainness: "see the tab All" is true
while the faces are selected, and the next **Rate** names the place again.

**Cost to change.** The jaws are one field of the panel file, of the rating's record and of the
listener's record, and the shape is one field of each kept reason; all are read with a default, so an
older record reads as before: its text stands until the next check, or a press that says something else. If SolidCraft ever lets the listener persist, or
tells an Undo from a click, the two answered points above become mends in `listen::fresh` and
`stale::changed`, and the tests that hold the click's line can be relaxed.
