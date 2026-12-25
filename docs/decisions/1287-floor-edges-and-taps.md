---
issue: 1287
summary: "a round along a floor is a rounded floor edge, as deep as the wall over it, with a bull-nose as thick as the room (a ball of its own radius under the smallest tool); the tap by the kind of the hole from two new sources (USCTI pp. 1-2, LittleMachineShop): spiral point through, spiral flute blind, straight flutes blind in brass and cast iron (CamCraftLabs#1288)"
---

## CamCraftLabs#1287 and CamCraftLabs#1288 - floor edges, and the tap by the kind of the hole

**Decided.**

1. **A round is an upright corner or a floor edge.** Its axis within 45 degrees of the tool direction: an upright corner, as deep as it is long. Else a floor edge, as deep as the wall over it. A ledge narrower than the shank (the diameter of the smallest tool, or twice the radius when that is more) counts as wall. Material between two stretches of a round makes them two places, each measured on its own; the worst counts.
2. **The tool of a floor edge.** The corner of a bull-nose end mill makes it, so the tool may be as thick as the pocket has room for. A round under the smallest tool of the settings is measured as cut by a ball end mill of its own radius, so a small round deep in a pocket stays a finding; its text says when a thicker bull-nose has room.
3. **The tap.** Through hole: spiral point. Blind hole: spiral flute, but straight flutes in free-cutting brass and gray cast iron. By hand: a plain hand tap.
4. **Two new sources for MACH-THREAD**, both public web pages that were opened on 2026-12-24: United States Cutting Tool Institute, *Tap Style Selections By Chip Management*, pp. 1-2, and LittleMachineShop, *Choosing the correct Tap*. The rule cites them in our own words.

**Why.** The length of a floor edge says nothing about how far a tool reaches down: a shallow tray gave a "deep corner". A spiral-point tap pushes the chips ahead, and in a blind hole they pack at the bottom.

**Dropped.** A ball end mill of the round's own radius for every floor edge: it makes a wide pocket with a common R3 a finding, though a thick bull-nose cuts it. A spiral-flute tap for every blind hole: the second source says not to use one in free-machining brass and cast iron.

**Cost to change.** The 45 degrees and the choice of the tool are in `rounds.rs`; the tap is one function in `tapstyle.rs`; `short_chips` is one field in `materials.json`.
