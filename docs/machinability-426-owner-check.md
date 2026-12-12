# Drafted walls (CamCraftLabs#426): owner checks

The code of CamCraftLabs#426 is on `main` (PR #456): drafted walls are one finding, a stock taper
angle is MACH-DRAFT, any other draft is one MACH-ODD-ANGLE finding, and a rule's sketch shows once
per page. Two things are left for the owner. Fill this file in and commit it when done.

## 1. Pages

| Part | Expected | Seen (yes / no, and what) |
|---|---|---|
| `drafted_rib` | one MACH-DRAFT note, "Drafted walls: 3.0 deg, 4 sides, 12 faces", one close-up with all twelve faces, the tapered mill sketch once, score 98 | |
| `odd_draft_rib` (2.3 deg) | after `make.sh odd_draft_rib` under SolidCraft (the part is on `AWAITING_OUTPUT` in `crates/machinability/tests/solidcraft.rs` until then): one MACH-ODD-ANGLE finding with all twelve faces, score 98 | |
| any part with two findings of one rule | the rule's sketch on the first card only | |

## 2. Source of the stock taper angles

`draft_angles` (default 0.5, 1, 1.5, 2, 3, 5 deg per side) is the issue's list, not yet read from
a catalogue (see [decisions/426-drafted-walls.md](decisions/426-drafted-walls.md), "Sources").
Read a published tapered end mill catalogue or handbook table that lists the angles per side, and
write it here. No Autodesk, HSMWorks or Fusion material. A later data PR then puts it into
MACH-DRAFT's `source` and `pages` in `data/machinability/rules.json`, sets the default list to
these angles, and adds the rule's row to the checklist of `docs/machinability.md`, and closes #426.

- Catalogue or handbook (title, edition or web address):
- Page or section, and the date read:
- Angles per side it lists (deg):
- Differs from the default list (yes / no):
