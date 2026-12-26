---
issue: 1365
summary: "a foot ring goes round closed on itself, under a floor and a wall that closes in at one height or more: MOLD-WALL-VAR leaves out the measures of such a ring only, so the thick base of a channel, open at its ends at every height, keeps its finding; a tray with an open front, or a cup with a wide slit down its whole wall, can get its false finding again"
---

## CamCraftLabs#1365 - a foot ring goes round, the base of a channel does not

**Decided.** A wall measure is the width of a low foot ring (`foot_ring::is_ring_measure`, CamCraftLabs#1284) only when the ring goes round, closed on itself, with the floor over it. The check stands in the air beside the ring and looks round, square to the way up, over 12 ways 30 degrees apart: each ray must meet a face of the part from outside (`foot_ring::goes_round`). It looks in the recess under the floor, and in the room over the floor. Under a cup or a tray both are closed in. A channel is open at its ends, and the air beside its flanges is open, so its base is no foot ring. One of the 12 ways runs along the side of the ring, so it finds the open end of a narrow slot. This is asked last, of the measures that pass every condition of CamCraftLabs#1284; those conditions stay.

**The room is closed when it is closed at one height.** It is looked at in 8 heights, from just over the floor to just under the rim (`foot_ring::room_goes_round`). A cup with an opening, a basket or a vented box is closed under or over its openings. A channel is open at every height.

**The way up is read from more than one place.** It is the way along the side of the ring, that square to the floor over the recess, or that square to the tip: closed square to one of them is enough. One triangle of a rounded tip can lean, and so can a sloped floor, and then a ray runs out under the ring. The base of a channel can lean across its length only, so its ends stay open at each of them.

**The even channel on two rails keeps its finding too.** It has the same shape as a thick base with a slot along it (point 1 of the issue), and no measure tells the two apart. It is not closed on itself, so it is no foot ring.

**Closed on one side is enough.** The ring counts as closed when the air on one of its two sides is, in the recess and in the room. The raised face of a tube flange has open air beside it, but it goes round the bore of the tube on its other side. With a flange as thick as the tube, its section is that of an even cup on its ring turned inside out, so it gives no finding, as CamCraftLabs#1284 left it. A flange thicker than its tube keeps its finding. A channel is open on both sides of its feet.

**What can come back.** A wall that is open from the floor to the rim is open at every height, as a channel is, and the false finding of 0.3.9 can come back:
- a tray with an open front (a parts bin, a drawer) on a closed foot ring: 116 of 128 runs, 24 before this change and 116 in 0.3.9;
- a cup with a wide slit, 30 to 90 degrees, down its whole wall: 111 of 192 runs, 26 before this change and 150 in 0.3.9.

From the room alone such a part cannot be told from a channel. That is the side we choose: a right finding is worth more than a false one less on a rarer shape. An opening that stops under the rim, vents, and drain notches in the ring do not do this, but for a few runs.

**What stays lost.** A channel whose slot ends before its ends, and whose ends are both closed for a part of their height, is closed in the recess and at some height of the room. It is a box with an opening in two sides: 4 of 144 runs have a finding, as before this change, and 103 in 0.3.9. With one end open, or with the slot open at its ends, the finding is there.

**Why.** The rule of CamCraftLabs#1284 asked about the section only: a low land, a thin plate beside it, a wall over it. A channel can have the same section as a cup. What differs is the way round. On 7,008 runs of channels read from STEP the new rule gives the same text as 0.3.9 in every run, where the rule before it differs in 792; on 1,440 runs of trays it gives the same text as the rule before it. The tests are `channels1365.rs` and `foot_ring1365.rs` of the plugin, `foot_ring1365.rs` of the mold crate, and `cups1284.rs` of both.

**Dropped.**
- *A list of channel shapes* (a second wall, a slot, a flush flange): each review of CamCraftLabs#1284 found one more.
- *The outline of the tip face, which has a hole when the ring goes round*: a CAD system can cut the tip into pieces that no longer have one, and a screw hole through the base of a channel gives its underside one.
- *The recess alone*: a slot that ends before the ends of the channel is closed in, but the walls over it do not go round.
- *The room at one height just over the floor*: a cup with a low opening 60 degrees wide got its false finding again in 114 of 320 runs, and a basket with 12 slots in 230 of 512; now it is 31 and 110, against 31 and 106 before this change.
- *The way up from the tip alone or from the floor alone*: the first gave a cup with a rounded tip its false finding again, the second a cup with a sloped floor.
- *Most of the ways instead of all*: from inside a narrow slot only the ways along it leave the part.

**Cost to change.** `goes_round`, `room_goes_round`, `closes_in` and their two callers in `crates/mold/src/wall_var/foot_ring.rs`, and the tests above.
