---
issue: 579
summary: "`mold make --cavities 1|2|4` (default 1, unchanged): two cavities in line and four as an H, each the part moved (never turned) and gated on its side that faces the sprue in the middle, so every gate has the same runner length; last runner wall + 1.0 mm, at least 2.0 mm (Campo, not Jones's 1.5 mm), d x 2^(1/3) before a split (Jones), rounded up to a fractional-inch ball end mill (our list); a cold-slug well at each junction; at least the MOLD-BLOCK side wall between cavities (our pick); shot and clamp count all cavities and the runner, and a shot above the barrel share or a clamp or size that will fail refuses the layout; the script places the part with `solid.move` (not asked for by the plugin)"
---

## CamCraftLabs#579 - mold make: two or four cavities with a balanced runner

**Decided.** `mold make --cavities 1|2|4` (default 1; the one-cavity mold and the stored scripts
of the mold make lane do not change). Several cavities are for an injection mold only (also cast in
epoxy); a gravity or silicone mold with more than one, and a count other than 1, 2 or 4, are
refused. A gate other than the edge gate (CamCraftLabs#577) with 2 or 4 cavities is refused too.
The panel's **Make mold** has a gate field (CamCraftLabs#577) but no cavities field, so it keeps
one cavity and asks for no new command.

- **Layouts.** Two cavities in line along X, fed from the middle; four as an H: a primary runner
  along X through the sprue, two column runners along Y, and a runner from each column end to a
  gate. Every cavity is the same part moved (never turned), and each is gated by the edge gate of
  CamCraftLabs#234 on its side that faces the sprue: the left cavities on their +X side, the right
  ones on their -X side; the vent is on the far side. So the runner is symmetric about the sprue
  and the flow length from the sprue to each gate is the same ("natural balance": Campo, Tables
  10-7 and 10-8 pp. 648-649; Gastrow p. 6). The plan stores the length to each gate
  (`layout.flow_mm`) and the tests assert that they are equal.
- **Sprue.** At the middle of the layout. For a part that is symmetric about its two gate points
  (the sample parts) this is the centre of the cavity forces, as Menges asks (4.5 pp. 138-140);
  the plan stores both (`layout.sprue`, `layout.force_centre`) and a note gives the distance
  when they differ.
- **Runner sizes.** The last runner (to one gate) is the wall + 1.0 mm (0.040 in), at least
  2.0 mm (0.078 in) (Campo Table 10-8 p. 649). The runner before a split into two branches is
  D = d x 2^(1/3) (Jones pp. 349-352), from the branch as it is cut. Each size is rounded up to a
  ball end mill (Jones: size runners to standard cutters). The one-cavity mold keeps Bryce's
  table by run length (CamCraftLabs#234).
- **Cold-slug wells.** One at each junction, one runner diameter long (MOLD-COLD-SLUG, Jones
  p. 349), with an ejector under it as large as the well allows: over the sprue (where the runner
  splits) in the moving half, and at both column junctions of the H as the primary runner run on
  past the junction, with a runner vent beyond each (as the one-cavity runner end).
- **Spacing and block.** Between two cavities at least the side wall of MOLD-BLOCK (1.5 x the
  part depth, at least the machine's own metal round the cavity: 1 in on the Morgan press,
  mHUB); 10 mm of steel (MOLD-BLOCK, Jones p. 80) between the sprue or a runner and a cavity. The
  block holds the layout plus the side wall round each cavity and the steel round the feed
  system.
- **Fit.** `fit` counts every cavity and the whole feed system (sprue, runners, wells, gates) in
  MOLD-SHOT and their area in MOLD-CLAMP. A layout is refused, with the finding's text, when its
  shot is above the process's share of the barrel, or a MOLD-CLAMP or MOLD-SIZE finding will
  fail. A shot below the share is a finding, not a refusal (as for one cavity).
- **Script.** The part is moved to each cavity in turn (`solid.move` with `translate`, section 6.1
  of the research file) and cut from the block with `keep_tools` until the last.
  `make_script::CAVITY_COMMANDS` holds `solid.move`, apart from `COMMANDS`, so the Moldability
  plugin does not ask for it.

**Our own picks (no book number).**
- The least steel between two cavities is the side wall of MOLD-BLOCK (room for cooling and
  ejectors, Menges; no book gives a number for a hand mold).
- The 10 mm of Jones between the sprue and a cavity also holds between a runner and a cavity.
- The ball end mill sizes are the fractional-inch catalogue sizes from 1/32 to 3/4 in
  (`make_runner::BALL_IN`); Jones gives no list. A runner above 3/4 in is refused.
- The left cavities are gated on their +X side so that no cavity is turned: the script moves
  the part and never rotates it.
- The wells and the gate land reach into the plane as the one-cavity mold's do; column corners
  are filled by running the column runner on by its radius.

**Disagreements.**
- Minimum runner: 1.5 mm (Jones) against 2.0 mm (Campo). We take 2.0 mm: a hand-injected mold
  loses more heat and pressure in a thin runner.
- Balance by the gate (Menges allows a gate correction after short shots) against never by the
  gate (Jones). We balance by the layout alone, with equal gates, and a note asks for short shots,
  because even a natural balance can fill unevenly (Gastrow Fig. 1.11).

**Why.** Translated copies with the gate facing the sprue give the textbook in-line and H layouts
with no rotation in the script and no part-specific runner sizing. With that table, two clean
parts in PP need up to 23.5 t of clamp on the Morgan press (20 t) and are refused; in LDPE (1.5 to
2 t/in2) two fit and four are refused. The research note's default of two cavities on the Morgan
is not taken: the issue keeps 1 as the default.

**Dropped.** A layout with all gates on the -X side (the part only moved, gated as for one cavity):
the sprue at the centre of the forces is then off the middle of the runner, so a trunk runner has
to come in from the side, and the inner cavities' vents meet the runner. Turning the left cavities
(`solid.move` with an axis and an angle): the script would have to rotate the part, and SolidCraft
could not be run here to check those parameters. A star layout (its hub cools slowly, Dangel) and
calculated runner sizes for an unbalanced layout (Gastrow; Dangel). Eight or more cavities.

**Not run here.** SolidCraft is not installed on this host: the two- and four-cavity scripts were
not built by `solidcraft-cli run` and are not stored in the mold make lane (data/mold/make). The
`solid.move` parameters (`bodies`, `translate`) and `keep_tools` follow section 6.1 of the research
file.

**Cost to change.** Local: `crates/mold/src/make_runner.rs` (layout and sizes),
`crates/mold/src/make_cavities.rs` (cuts, block, fit), `make_script::cavity_steps`. Storing a
multi-cavity case in the lane needs a SolidCraft run and a void check that compares the halves with
N parts.

Sources: Menges, Michaeli and Mohren, How to Make Injection Molds, 3rd ed., Hanser 2001, 4.5
pp. 138-140, pp. 152-156; Jones, The Mould Design Guide, Smithers Rapra 2008, pp. 349-352 (and
p. 80 for the steel round the sprue); Campo, The Complete Part Design Handbook, Hanser 2006, Tables
10-7 and 10-8 pp. 648-649; Gastrow, Injection Molds, 4th ed., Hanser 2006, p. 6 and Fig. 1.11;
Dangel, Injection Molds for Beginners, 2nd ed., Hanser 2020, pp. 62-68; Morgan G-125T/G-100T/G-55T
Operating Instructions p. 18 and the mHUB G-100T guide V1.0 (2017). All in our own words, from the
owner's notes on CamCraftLabs#579.
