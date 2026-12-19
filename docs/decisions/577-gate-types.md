---
issue: 577
summary: "`mold make --gate` and the panel's `gate` field: edge (default, output unchanged), fan, tab and tunnel gates, each sized by its own rule in rules.json with book and page (MOLD-GATE-FAN, -TAB, -TUNNEL); a pin gate is refused because it needs a three-plate mold (MOLD-GATE-PIN); tab sizes are our own picks under the open question OPEN-TAB-GATE-SIZE; a new gate's cut that would reach into the part is refused"
---

## CamCraftLabs#577 - mold make: more gate types (fan, tab, tunnel, pin)

**Decided.** `mold make --gate edge|fan|tab|tunnel|pin` (`submarine` and `pinpoint` are the
same types) and the Moldability panel's new dialog field `gate` (section Mold, default `edge`)
pick the gate of a two-plate injection or epoxy-tooling mold. Each type is laid out at the part's
-X side on the parting plane, sized from its own rule in data/mold/rules.json, named in the plan
(`gate_type`, `gate_sizes`) and in the SolidCraft script (the cut names, and the note for any type
but the edge gate):

- **Edge** (MOLD-GATE, unchanged): the default. Its cuts, script and notes are those of
  CamCraftLabs#234; the stored scripts of data/mold/make/ still match.
- **Fan** (MOLD-GATE-FAN): the edge gate's depth, capped at 0.050 in (1.27 mm) at the land so it
  trims with a knife (Campo, The Complete Part Design Handbook, pp. 655-662); sized as an edge gate
  (Menges, How to Make Injection Molds, 3rd ed., pp. 205-214). It widens from the edge gate's width
  at the runner to the part's width where it meets the part (measured 0.2 mm in from the part's
  side), at 30 deg per side, then the 1 mm land of MOLD-GATE. The flare angle is our own choice; the
  fan is cut as four boxes inside its outline (the script has no wedge), so it is never wider than
  its outline.
- **Tab** (MOLD-GATE-TAB): an edge gate of MOLD-GATE's sizes into a tab beside the part. What a
  tab gate is and when to use it: ERIC ED422492 lesson MLD-J4 (PDF p. 1084) and Campo pp. 655-662
  (acrylic and PC, against jetting). No book of the research gives the tab's size, so the tab as
  deep as the wall, at least 6 mm and two gate widths wide, and square, are our own picks within
  the web overviews that the research read but did not confirm; the open question
  OPEN-TAB-GATE-SIZE says so and the plan's note names it.
- **Tunnel** (MOLD-GATE-TUNNEL): a cone in the moving half, 45 deg from the parting plane (30 deg
  for PS, the brittle resin of materials.json), 20 deg included, its orifice 0.5 x the wall within
  0.8-2.0 mm (Gastrow, Injection Molds, 4th ed., pp. 2-6), at least 2 mm (0.078 in) of steel to the
  parting face (Campo pp. 655-662); part and runner stay on the moving half, a brittle resin may
  break (Menges pp. 205-214). The cone runs down until its lowest point reaches the parting plane
  and ends in a vertical well, where the runner ends, so nothing of it lies in the fixed half (no
  undercut there). Our own use of the same 2 mm margin keeps the well that far from the cavity: the
  orifice is raised above the 2 mm minimum until it is. A part whose -X wall is not there at the
  orifice's height, or is too thin to hold the 1 mm start cylinder the script extrudes the cone from,
  is refused with the reason. The note says that the tilted cone needs a tilted plate or a tapered
  cutter on a 3-axis mill.
- **Pin** (replaced by CamCraftLabs#608, [608-three-plate.md](608-three-plate.md): `--gate pin` now
  makes a three-plate mold) (MOLD-GATE-PIN, Gastrow pp. 2-6, Jones, The Mould Design Guide, pp. 355-371): refused
  before anything is planned, with "a pin (pinpoint) gate needs a three-plate mold ... mold make
  builds only a two-plate mold". The rule holds the book sizes for a later three-plate builder.

For every type the runner keeps the edge gate's length; a gate that reaches farther from the part
(fan, tab, tunnel) moves the sprue back with it. A fan, tab or tunnel cut that would reach into the
part away from the gate is refused. The check samples each cut on a 7 x 7 x 7 grid of its bounding
box, so its step is the cut's size divided by 6: on a wide fan (the land is the part's full chord)
the step can be several mm, and a rib thinner than the step can fall between two samples. This is a
known limit; a finer or exact check is a follow-up. `--cavities 2|4` takes the edge gate only: a
fan, tab or tunnel gate with several cavities is refused (the balanced layout of
CamCraftLabs#579 lays out the edge gate), so no gate is replaced by an edge gate with no message.
The panel's gate field takes the same types. A gravity or silicone mold takes no
`--gate` (refused); an unknown name is refused with the list of types. Gastrow and ERIC ED422492
join the source registry of rules.json.

**Why.** The issue asks for these four types with the default unchanged and the pin type never
faked. A pin gate's runner lives in a floating plate; drawing it in a two-plate block would give a
mold that cannot be opened to take the runner out, so the visible refusal is the only safe answer
until a three-plate layout exists. Each size comes from the owner's two research comments on the
issue (Menges, Gastrow, Campo, Jones, ERIC, Bryce), in our own words; the few layout numbers no book
gives are named as our own here and in the rule texts.

**Dropped.** A fan as one wide box (no flare: a wide land with no feed to its corners), or as a
tapered extrude (it tapers on all four sides, not only across). Tab sizes from the web overviews
as if checked (the research asked for a book first). A tunnel that ends in the runner itself: our
runners from Bryce's table are smaller than the tunnel's end, so the cone would stick out of the
runner into the fixed half as an undercut. Gastrow's 45 deg tunnel with the orifice at exactly
2 mm: on the draft sample part the well would then come within about 0.9 mm of the cavity. A pin gate drawn on
the two-plate mold, or replaced silently by an edge gate. Running the new cut-into-the-part check
on the edge gate too: left out so that the default stays exactly CamCraftLabs#234's; a follow-up
can add it.
Ring, disk, film, banana and hot-runner gates (the research lists them; not asked here).

**Cost to change.** Local: crates/mold/src/make_gate.rs (types, fan, tab), make_gate_tunnel.rs,
the MOLD-GATE-* rows of data/mold/rules.json, and the plugin's `gate` field
(crates/moldability-plugin/src/options.rs). A book page for the tab closes OPEN-TAB-GATE-SIZE and
changes only MOLD-GATE-TAB's limits. A three-plate builder would turn the pin refusal into a
layout from MOLD-GATE-PIN.
