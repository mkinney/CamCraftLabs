---
issue: 797
summary: "Make Parametric security fixes before 0.1.0: finite name search, an input cap and a record-size check before any write, a direct Apply refuses a stale record, the record names its design (new capability design@0.1), unit and value in the signature, the names e, E and e<digit> refused, and runtime limits within the host ceilings; scan, tick and rename stay `edit`"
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
open question on reserved names). The manifest sets `runtime.limits` (20,000,000,000 fuel, 128 MiB,
30 s, 256 host calls), the values of CamCraftLabs#780, so the #797 design's scan finishes with the
shipped package; ci/large_scan_check.py requires that in CI. A record without a design id, or read
in a design without one, is no record (#799). `scan`, `tick` and `rename` stay `"effect": "edit"`.

**Merged with CamCraftLabs#780** (its smaller record: one signature of all groups and only the
groups whose tick or name the user changed). `state::fits` measures that record with the design
id; the signature of a group, and of the whole scan, takes in its value, display and unit. A fresh
scan's record now fits at any size up to the input cap, so the record grows only with the user's
changes: every entry's `keep` checks `fits` and refuses with the plugin's reason before it writes
the record (an Apply that ends there is rolled back whole). This PR's bounded name search replaces
#780's, which looped without a bound. The design token is read once per run and handed down, so a
direct Apply makes at most 252 host calls (105 detail calls, 120 adds, 12 changes, 15 others), under
the 256 of the manifest (tests/large.rs).

**Why.** Each finding has a test that failed before its fix (tests/security.rs). SolidCraft 0.67.0,
run headless in CI (a temporary probe job of CamCraftLabs#800; its logs are linked there): an entry
without `runtime.limits` gets 10,000,000 fuel and 5000 ms, and stopped the endless scan of main's
build after 0.11 s with "used all 10,000,000 fuel", and after 12.59 s at the user ceiling of
100,000,000,000; so #797 was a failed call, not a hang. The fixed build returned at that ceiling
in 0.17 s with 49,664,324 fuel, five times the default, so the search fix alone did not make the
scan work in SolidCraft. The limits are within the host's default ceilings (`HostLimits`), so the
install screen has nothing to approve. A failed Apply (one `parameters.add` worked, the next was refused) left
every parameter, the revision and the undo history as they were. With a parameter `e` of 5,
`2e+1` evaluated to 20 and `2e-3` to 0.002, where `2true+1` gave 11; `true`, `false`, `Pi`, `inf`,
`nan` and `tau` have no meaning of their own, and `pi` and `PI` are refused by SolidCraft itself.
A `read` entry is refused `user-storage.set` ("read entry may not use the host import
user-storage.set"), and each of the three entries keeps the panel's record, so none can be `read`.
The design token's `document_id` is SolidCraft's id of the open document (its `crates/doc/src/ids.rs`,
v0.67.0): a new one after a reopen, so a reopened design asks for a new scan.

**Dropped.** A cap on groups by count (the record's size is what SolidCraft limits, and names vary in
length). Checking SolidCraft's parameter namespaces before Apply: SolidCraft refuses such a name and
rolls the whole call back, which the probe showed. Leaving the default limits until CamCraftLabs#780
merges: #797's own design would still fail in the first release if #780 came later. Keeping this
PR's record of every group at the merge: it refused designs of about 825 groups that #780 keeps.

**Cost to change.** The cap and the record check are `scan_checked` in lib.rs, `state::fits` and
component.rs `keep`;
the name rule is `names::is_valid`; the document tie is `state::save_in` and `load_in`.
