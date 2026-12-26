---
issue: 1365
summary: "a foot ring goes round closed on itself, under a floor and a wall that close in too: MOLD-WALL-VAR leaves out the measures of such a ring only, so the thick base of a channel keeps its finding; a ring with a gap, or under a wall with one, can give its false finding again"
---

## CamCraftLabs#1365 - a foot ring goes round, the base of a channel does not

**Decided.** A wall measure is the width of a low foot ring (`foot_ring::is_ring_measure`, CamCraftLabs#1284) only when the ring goes round, closed on itself, with the floor over it. The check stands in the air beside the ring and looks round, square to the way up, over 12 ways 30 degrees apart: each ray must meet a face of the part from outside. It looks twice (`foot_ring::goes_round`): in the recess under the floor, and in the room over the floor. Under a cup or a tray both are closed in. A channel is open at its ends, and the air beside its flanges is open, so its base is no foot ring. One of the 12 ways runs along the side of the ring, so it finds the open end of a narrow slot. This is asked last, of the measures that pass every condition of CamCraftLabs#1284; those conditions stay.

**The even channel on two rails keeps its finding too.** It has the same shape as a thick base with a slot along it (point 1 of the issue), and no measure tells the two apart. It is not closed on itself, so it is no foot ring.

**What can come back.** A ring with a gap (a drain notch), or a cup with a slit or a low window in its wall, is not closed on the ways that go out through the gap. The measures that see the gap count as walls again, and the false finding of 0.3.9 can come back on such a cup. That is the side we choose: a finding that is right is worth more than a false one less on a rarer shape. We have no test part of this kind.

**Why.** The rule of CamCraftLabs#1284 asked about the section only: a low land, a thin plate beside it, a wall over it. A channel can have the same section as a cup. What differs is the way round. On 13,632 runs of channels read from STEP the new rule gives the same finding as 0.3.9 in every run, where the rule before it lost 377; on 1,632 runs of cups and trays it gives the same answer as the rule before it, so no false finding that CamCraftLabs#1284 took away comes back (`crates/moldability-plugin/tests/channels1365.rs`, `cups1284.rs` of both crates).

**Dropped.**
- *A list of channel shapes* (a second wall, a slot, a flush flange): each review of CamCraftLabs#1284 found one more.
- *The outline of the tip face, which has a hole when the ring goes round*: a CAD system can cut the tip into pieces that no longer have one, and a screw hole through the base of a channel gives its underside one.
- *The recess alone*: a slot that ends before the ends of the channel is closed in, but the walls over it do not go round.
- *Most of the ways instead of all*: from inside a narrow slot only the ways along it leave the part.

**Cost to change.** `goes_round` and its two callers in `crates/mold/src/wall_var/foot_ring.rs`, and the tests above.
