---
issue: 1167
summary: "The nc-lint lane picks the rule set of a catalog case by the machine in its case.toml; a machine that no family names is not mapped, not guessed"
---

## CamCraftLabs#1167 - The machine of a catalog case picks its rule set

**Decided.** A family in `lane/families.toml` may have `machines`. For a program with a `case.toml` beside it, the family must match the path and the machine. A program without a `case.toml` (all goldens) is matched by its path, as before. A case whose machine no family names is "not mapped": it is not linted, and the lane prints its name.

**Why.** NeoTech/Camcraft#8094 added `examples/catalog/2d/qa-q01-plate`, a program for the Tormach 770MX. The table gave every program under `2d/` the Fanuc rules, so `FANUC-0IF-MC-01` (decimal point needed) fired 204 times. PathPilot makes the decimal point optional (`data/ncfacts/tormach-pathpilot.jsonl`, `number-format`: Tormach Knowledge Base, Programming - 1100MX, p.2), so `X3` is 3 mm there and the program is right. The catalog sorts cases by kind of work, so a folder can hold any control. The same cause left `multiaxis/guided` and `multiaxis/wrap-right-inch` (both Tormach) without lint.

**Dropped.**
- A path row for `qa-q01-plate` only: the next Tormach case in `2d/` would fail again.
- A list of known upstream findings: there is no defect in the program, and a list would hide a real one later.
- The Fanuc rules for a case of an unknown machine: wrong rules give wrong errors, and can also pass a bad program.

**Cost to change.** Low. A new machine in the catalog needs its name in one `machines` list. The names are those of CamCraft's `case.toml`; a renamed machine shows as "not mapped" until its name is added here.
