---
issue: 580
summary: "`mold make --runner` trapezoid or half-round with `--runner-half` fixed or moving: a one-half runner sized so that its hydraulic diameter 4A/P equals the full-round MOLD-RUNNER diameter (our own method; trapezoid depth = width, 7 deg sides, W = 1.0743 D; half-round R = 0.8183 D); no default half; the gate is cut in the runner's half; one cavity only (`--cavities 2|4` refuses it); full round unchanged"
---

## CamCraftLabs#580 - mold make: trapezoid and half-round runners cut in one half

**Decided.** `mold make` takes `--runner full-round|trapezoid|half-round` and `--runner-half fixed|moving`. Full round stays the default, cut in both halves, and its plan and script are byte for byte as before (the plan gets a `runner` object only for a one-half section). A trapezoid or half-round runner is cut in the named half only. There is no default half: a one-half shape without `--runner-half`, `--runner-half` with full round, an unknown value, or either flag on a silicone or gravity mold is refused. Each one-half section is sized so that its hydraulic diameter Dh = 4A/P (closed channel: the other half's face is part of the wetted perimeter) equals the full-round diameter D of MOLD-RUNNER:
- trapezoid: depth = width W on the parting plane (Jones, The Mould Design Guide, pp. 347-352), sides 7 deg (Menges and Campo give 5-10 deg, Jones 5-15 deg), so W = D (1 - tan 7 + 1/cos 7) / (2 (1 - tan 7)) = 1.0743 D, floor W (1 - 2 tan 7);
- half-round: radius R = D (pi + 2) / (2 pi) = 0.8183 D.
In the script the trapezoid is a 0.1 mm box (its foot) in the chosen half whose face is extruded back to the parting plane with a 7 deg taper. The ends slope too, so the runner has its full length on the plane. The half-round runner is a cylinder tool body with the other half boxed off it. Both tools are then cut from the block. Only the existing section 6.1 commands are used.

**Why.** The issue asks for one-half runners of the same flow, with the equivalent-diameter rule. The hydraulic diameter 4A/P of a non-round duct is general fluid mechanics; no book of the library is cited for it. Using it to match a runner is our own method, as the research notes on the issue say. A required half keeps the choice visible: Menges (Fig. 5.14) cuts a one-half runner in the moving half, and the shop note prefers the lower half on hand-aligned molds. When the fixed half is chosen, a note says that the well ejector does not reach the runner. A half-round runner always gets a note (Campo Fig. 10-77: the worst pressure loss for its volume; Jones: avoid).

**Gate and cavities.** The gate is cut in the half of the one-half runner (a fixed-half runner has its gate below the parting plane), so that the two overlap. A full-round runner keeps its gate on the moving side. The multi-cavity layout (#579) cuts a full-round runner in both halves only. `--runner trapezoid|half-round` with `--cavities 2|4` is refused with a message; supporting a one-half runner there is a later decision of the owner, and a refusal does not take it away.

**Dropped.** `solid.sweep` of a sketched profile: the research file lists it, but it needs sketch commands outside the script's whitelist. A parabolic section: not asked for in this issue. Rounding sizes up to standard cutters (Jones): there is no cutter table yet. A default half: guessing the half would hide a choice that changes ejection.

**Cost to change.** The sizing is in `crates/mold/src/make_runner_shape.rs` (`section`). The trapezoid's script steps depend on SolidCraft tapering all four sides of an extruded box face, which has not been run through SolidCraft (`MOLD_SOLIDCRAFT_TESTS`). If SolidCraft tapers differently, only `make_script::one_half_steps` and `Shape::TaperedBox` change.
