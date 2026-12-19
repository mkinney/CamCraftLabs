---
issue: 173
summary: "770MX operator-manual values in `docs/nc-sim-770mx-manual-values.md`, MF and ML manuals side by side with printed pages, \"not in manual\" where no number is given; the machine file stays for CamCraftLabs#174 (the owner names the serial prefix)"
---

## CamCraftLabs#173 - 770MX operator-manual values

**Decided.** The manual values go into a new reference file, `docs/nc-sim-770mx-manual-values.md`,
with both 770MX operator manuals side by side (MF serials: UM10587 Version 0626A; ML serials:
UM10864 Version 1225B), each value with its printed page. The machine file
`machines/tormach-770mx.toml` is not changed here. A value that the pages read do not give
is written "not in manual"; a value nobody has looked for yet in that manual is written
"not checked", so the two are never confused.

**Why.** CamCraftLabs#173 asks only to copy the values with their sources; CamCraftLabs#174
changes the machine file after the first runs. The two manuals disagree on the feed limit
(300/250 against 450/420 in/min) and the spindle minimum (175 against 250 rpm), and the
right column depends on the serial prefix of the owner's machine, which only the owner
knows.

**Dropped.** Editing the machine file now: it would pick a manual without knowing the
serial prefix, and it would do CamCraftLabs#174's work before the runs. Taking the pocket
count from the ATC owner's guide (TD10627) as the operator-manual value: it is a different
document, so it is listed apart for the owner to accept or not.

**Cost to change.** None in code. CamCraftLabs#174 reads the right column of the reference
file into the machine file.
