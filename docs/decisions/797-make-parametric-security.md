---
issue: 797
summary: "Make Parametric security fixes before 0.1.0: finite name search, an input cap and a record-size check before any write, a direct Apply refuses a stale record, the record names its design (new capability design@0.1), unit and value in the signature, and the names e, E and e<digit> refused; scan, tick and rename stay `edit`"
---

## CamCraftLabs#797 - Make Parametric: the security review's findings (#797, #798, #799)

**Decided.** The name search cuts a stem so its number always fits in 64 bytes and stops after one
try more than there are used names (#797). Names come from a per-stem counter over a set, and an
input is compared only with the groups of its own kind near its value (#798). Every entry scans
through one check that refuses more than 10,000 plain inputs, or groups whose panel record would
not fit in SolidCraft's 64 KiB of user storage, before anything is written (#798). A direct Apply
uses a fresh scan only when nothing was kept, and refuses a kept record that no longer matches
(#799). The record names the open design's `document_id` from SolidCraft's design token, so the
manifest asks for `design@0.1` too; the signature takes in each group's value, display and unit
(#799). The names `e`, `E` and those that start with either and a digit are refused (the review's
open question on reserved names). `scan`, `tick` and `rename` stay `"effect": "edit"`.

**Why.** Each finding has a test that failed before its fix (tests/security.rs). SolidCraft 0.67.0,
run headless in CI (a temporary probe job of CamCraftLabs#800; its logs are linked there): an entry
without `runtime.limits` gets 10,000,000 fuel and 5000 ms, and stopped the endless scan of main's
build after 0.11 s with "used all 10,000,000 fuel", and after 12.59 s at the user ceiling of
100,000,000,000; so #797 was a failed call, not a hang. The fixed build returns at that ceiling
in 0.17 s. A failed Apply (one `parameters.add` worked, the next was refused) left
every parameter, the revision and the undo history as they were. With a parameter `e` of 5,
`2e+1` evaluated to 20 and `2e-3` to 0.002, where `2true+1` gave 11; `true`, `false`, `Pi`, `inf`,
`nan` and `tau` have no meaning of their own, and `pi` and `PI` are refused by SolidCraft itself.
A `read` entry is refused `user-storage.set` ("read entry may not use the host import
user-storage.set"), and each of the three entries keeps the panel's record, so none can be `read`.
The design token's `document_id` is SolidCraft's id of the open document (its `crates/doc/src/ids.rs`,
v0.67.0): a new one after a reopen, so a reopened design asks for a new scan.

**Dropped.** A cap on groups by count (the record's size is what SolidCraft limits, and names vary in
length). Checking SolidCraft's parameter namespaces before Apply: SolidCraft refuses such a name and
rolls the whole call back, which the probe showed. Raising `runtime.limits`: an install-time
request that the owner decides (a tick on the test plate used 3,446,809 of the 10,000,000 fuel;
the endless-scan design of 1000 parameters needs 49,664,324 after the fix; CamCraftLabs#780 works
on larger designs).

**Cost to change.** The cap and the record check are `scan_checked` in lib.rs and `state::fits`;
the name rule is `names::is_valid`; the document tie is `state::save_in` and `load_in`.
