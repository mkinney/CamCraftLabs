---
issue: 972
summary: "Source Buster Beagle shot capacities and leave unsupported EMCO limits open"
---

## CamCraftLabs#972 - Small press capacities and independent machine files

**Decided.** Store each machine in `data/mold/machines/<id>.json`;
`machines.json` retains version/default metadata with an empty rows object.
The existing build collector embeds these files and `machines()` assembles
the table. Existing ids, values, defaults and runtime table schema are retained.
All consumers must use `machines()` rather than parse `MACHINES_JSON` for rows.

The designer's [FAQ](https://www.busterbeagle3d.com/faqs), section about shot
volume by version, read 2026-12-22, gives MK1 1.3 in3, MK2 2 in3 and MK3
3 in3. These are the only new numerical limits. Existing shot-share rules
apply to those volumes, including the feed system and all cavities.

EMCO means Educational Machinery Corp., Model 999, not the Austrian machine
tool maker. Its limits remain explicitly open. The issue's reported 1 oz
nameplate does not establish a volumetric shot capacity. No pressure or mold
dimensions are inferred from user notes, pictures or the design patent.
Buster Beagle clamp, envelope, pressure and sprue seat also remain open:
the FAQ's lbf figures describe force and cannot be entered as psi.

**Why.** The maker resolves the conflicting secondary MK2 figure. Unknown
limits must produce missing-data notes rather than an invented fit approval.
Independent machine files follow AGENTS.md's no-shared-lists rule.

The `press_fit` Cargo example exposes the existing fit API for these entries
without requiring nozzle dimensions for mold generation. It accepts explicit
cavity/feed inputs, uses +Z pull and prints findings and missing-data notes.
It supplies neither a flow path nor a mold block. A successful command means
the report was produced, not that a machine can safely run the part.

**Dropped.** Secondary overview values, converting shot mass without a resin,
equating actuator force with pressure, and assigning a nozzle specification
to every version without version-specific evidence. No manual or maker text
is committed. No dependency is added.

**Cost to change.** A maker manual or measurements can close the open limits
in each machine file. External raw-JSON readers must collect the machine
directory; Rust callers retain the assembled `Table` interface. At CamCraft
fold-in, port the table collector and data to its tooling crate, retaining
per-value citations and unknown-limit behavior; no new dependency is needed.
