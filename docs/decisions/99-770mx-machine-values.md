---
issue: 99
summary: "770MX machine file takes the operator-manual values: travel 14 / 7.5 / 13.25 in and 10,000 rpm from both manuals, the stricter of the MF and ML values where they differ (250 rpm minimum, feed X/Y 300 and Z 250 in/min), optional per-axis feed limits and a `[sources]` table in the machine file format"
---

## CamCraftLabs#99 - 770MX machine file takes the operator-manual values

**Decided.** `machines/tormach-770mx.toml` takes the values of the two 770MX operator
manuals (MF serials: UM10587 Version 0626A; ML serials: UM10864 Version 1225B), read in
`docs/nc-sim-770mx-manual-values.md` (PR #214):

- Travel X 14, Y 7.5, Z 13.25 in, and spindle maximum 10,000 rpm: the same in both manuals.
  The old travel (28 / 15 / 26.5, twice the real travel) is gone, so `NS-TRAVEL` now
  catches a program wider than the machine.
- Where the manuals differ, the **stricter** value of the two: spindle minimum 250 rpm (ML;
  MF gives 175), feed X and Y 300 and Z 250 in/min (MF; ML gives 450 and 420). The path
  limit stays 300 in/min.
- Pockets stay 10, peck clearance stays 0.010 in; their sources say what they rest on (the
  ATC owner's guide TD10627 p. 2, not the operator manual; G73 from UM10587 p. 223, G83 from
  LinuxCNC `rs274`).

The machine file format gets two optional parts, which old files do not need:

- `[feed]` `x`, `y`, `z`: a limit per axis. `NS-FEED-MAX` also fires when one axis of a
  feed move goes faster than its own limit. A straight move gives each axis `F · |d_i| / L`
  (exact). On an arc, the two axes of the plane count as the whole `F` (an upper bound: the
  tangent can lie along either axis). The normal axis of a helix counts as
  `F · |d_n| / sqrt(d_n² + (r·θ)²)` with one turn at most, so a helix entry is judged by its
  real Z rate.
- `[sources]`: one source string per machine value (`travel.x`, `feed.z`, ...). The reader
  refuses an unknown key, an empty source, or a source for an axis limit the file does not
  give. An entry can now also give its basis and page
  ([121-nc-sim-value-sources.md](121-nc-sim-value-sources.md)).

**Why.** CamCraftLabs#99 item 4 asks for the confirmed travel, rpm, feed and pocket values
with their source, and for the "not confirmed" and probably-2x notes to go. Travel and
the spindle maximum do not depend on the serial prefix, so they can be confirmed now.
For the values that do depend on it, the stricter value holds on either machine. A finding
can only be stricter than the shop's 770MX needs, never miss a real limit. Both manuals give
Z a lower feed than X and Y, and one number for all axes either misses a fast Z plunge
(300) or flags safe X and Y moves (250). So the format takes one limit per axis.

This edits the machine file before the owner's runs. Decision
[173-manual-values.md](173-manual-values.md) dropped that because it "would pick a manual
without knowing the serial prefix". The stricter-of-two rule picks no manual. The serial
prefix can only relax the file (ML: feed 450 / 420; MF: minimum 175 rpm).

**Dropped.** Taking the MF column alone (the old file's 175 rpm and 300 in/min match it):
it is right only if the shop's machine is MF. One feed number of 250 for all axes: it flags
every X and Y feed above 250 that both manuals allow. An exact per-axis maximum on an
arc: it needs the arc's direction extremes. The plane bound is exact for every arc of a
quarter turn or more through an axis direction, and X and Y have the path limit anyway.

**Open for the owner.** The serial prefix (MF or ML) of the shop's 770MX. Whether TD10627
is accepted as the source of the pocket count. The real runs (CamCraftLabs#173). The cycle
time (`timing.rs`) still caps the path feed only, not each axis.

**Cost to change.** One line per value in the machine file and its `[sources]` entry. The
per-axis limits are optional, so other machine files do not change.
