---
issue: 1512
summary: "The second window test of #1499 left lines, counts and names in both plugins: each is mended or named as what SolidCraft does not allow"
---

## CamCraftLabs#1512 - lines, counts and names from the second window test of #1499

**Decided.** The points of the issue that need more than another word. The numbers are the issue's.

- 6, 25 (both plugins): SolidCraft tells a plugin nothing of a click elsewhere or of the other plugin's check, so the line about the blue faces cannot go away then. It names the tab that it is about, and says until when the faces stay blue.
- 12 (Machinability): the line after a fix counts places and steps in one sentence. When the count went up, it says so and why, in the words of CamCraftLabs#1546.
- 13 (both plugins): the lines of the tab All have the number of their step. "Or fix it now" stands only where the tab Fix has a button for the finding.
- 14 (Machinability): mended on main by CamCraftLabs#1546; nothing of it is left here.
- 18 (Moldability): on a design that is not the checked one, the tab Mold has one line that says why instead of the lines of the check, which a click could not open. On the finished mold the line says that it is the mold. An Undo gives the lines back.
- 24 (both plugins): the file name stands first and its folder after it in brackets, which are the same in every language.
- 27 (Moldability): the button counts the walls that its commands tilt, and names the places beside them: "tilts 8 walls (2 places)".

**The listener.** It may only write over rows, and its fuel is fixed: SolidCraft gives 1,000,000 and our CI allows half. So the rows of the tab Mold are kept as one text on a key of their own (`mold_rows`), and the listener does less for all the others: it reads its record at once and not as a JSON tree first, the texts of the step and of the buttons are broken into rows once, when the panel is drawn, and not at each run, and a row goes into its cell without a copy. The cap stays as it was. The runner of our CI needs about 3 % more than the machine of the table below. The most fuel of any of the 18 languages, on one machine with solidcraft-cli 0.76.0:

| run | main | with this change |
|---|---|---|
| back on the checked shape | 448,325 | 422,487 |
| after an edit | 456,944 | 383,494 |
| on the finished mold | 529,644 | 453,806 |

The CI step runs the first two in every language of the dialog, not in English and Hungarian only: Russian costs the most.

**Why.** Each point is a line that told a novice something wrong or too little. A line stands only while it is true, and names what it is about.

**Dropped.** A higher cap: the fuel of a real SolidCraft would not rise with it. The rows of the tab in the listener's own record: each run would read them. Only the texts of the rows, without their ids and indents: after a design without a check the rows under them are those of another page, and a click would open the wrong line. A third count in the line on top of Machinability: it does not fit in 28 columns.

**Cost to change.** `mold_rows` is a text of our own in the user storage; a panel of an older version has none, and its tab stays as it is until the next check. A record of an older version has sentences and not rows (`step`, `say`): they are broken when it is read. A new field of the record must be in `stale::Record` too, else the record is read the slower way. When SolidCraft tells of a click, the line about the blue faces can go away in time.
