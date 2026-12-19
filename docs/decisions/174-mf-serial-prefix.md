---
issue: 174
summary: "the machine file takes the MF column (the owner's serial answer, 2026-12-11): spindle minimum 175 rpm, the feeds already the MF column; the machine file format gains an optional `serial_prefix` (`MF` or `ML`), the tests hold the file to that column and require the real run records to agree; TD10627 1220A p. 2 accepted as the pocket source"
---

## CamCraftLabs#174 - the machine file takes the MF column (the owner's serial answer)

**Decided.** The shop's 770MX serial starts with MF (owner, 2026-12-11,
CamCraftLabs#173), so `machines/tormach-770mx.toml` takes the MF column of
[nc-sim-770mx-manual-values.md](../nc-sim-770mx-manual-values.md): spindle minimum
175 rpm (UM10587 0626A p. 32, the low belt range; the feeds were already the MF column,
X/Y 300 and Z 250 in/min). The machine file format gains an optional `serial_prefix`
(`MF` or `ML`; the reader refuses any other value), and this file names it:
`serial_prefix = "MF"`. The tests now hold the file to the column its own `serial_prefix`
names, and a real run record that names a prefix must agree with the file
(`tests/common/mod.rs::file_prefix`); the blank records of `RUN-SHEET.md` are prefilled
with `MF`. The owner also accepts TD10627 Version 1220A p. 2 as the source of
`changer.pockets = 10`, so that `[sources]` entry says so. The "wall" of run sheet blank 10
stays the reading of
[173-run-sheet-measurement-slots.md](173-run-sheet-measurement-slots.md) (the thickness from
the pocket to the stock edge, nominal 0.300 in per side), which that file left open for the
owner. Records of the three answers:
[MF](https://github.com/mkinney/CamCraftLabs/issues/173#issuecomment-7643924663),
[pockets and wall](https://github.com/mkinney/CamCraftLabs/issues/173#issuecomment-7643994228).

**Why.** Done-means 2 of CamCraftLabs#174 asks for the confirmed values with their
sources. The serial prefix is a fact about the machine the owner can state without a
run, so the file does not wait for the run records; the owner said the file "can take
MF's 175 rpm low-range minimum". [99-run-record-prefix-and-gap.md](99-run-record-prefix-and-gap.md)
tied the column to the prefix the records name; that check stays (a record naming the
other manual now fails), and the file's own declaration is what holds until records
arrive. The stricter-of-two rule of [99-770mx-machine-values.md](99-770mx-machine-values.md)
was the safe stand-in until this answer; it is no longer needed on this machine.

**Dropped.** Waiting for the run records to name the prefix before the file moves: the
answer is already here, and the file would carry a value known not to be the machine's.
Keeping the column implicit (no `serial_prefix` field in the file): the tests would have
nothing to compare a record against until the first record lands, and the file would not
say which manual it is. Making MF the test's column for a file with no prefix
(CamCraftLabs PR 472): it hides the owner's answer in a test helper, and it contradicts the
check that a named prefix moves a value. A separate owner-answer file: dropped before, in
[99-run-record-prefix-and-gap.md](99-run-record-prefix-and-gap.md), and the machine file
is where the column lives anyway.

**Cost to change.** If a record ever names ML, the tests fail and the file's five values
and their `[sources]` entries change to the ML column (250 rpm minimum, X/Y 450 and
Z 420 in/min); the field and its check do not change.
