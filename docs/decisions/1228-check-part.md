---
issue: 1228
summary: "Moldability answers another plugin without a STEP file (check-part)"
---

## CamCraftLabs#1228 - A check that another plugin can call

**Decided.** A new read-only entry `check-part` reads the part from `model.faces`, `model.edges` and
`model.mesh`. `check` keeps its STEP route. The reply stays schema 1 (984-moldability-reply.md) with
three more fields, `checked`, `draft_used` and `findings_left_out`; adding fields keeps the number.

**Why.** SolidCraft 0.68.0 runs `plugin.run` under an empty file scope and gives a nested plugin only
the folders both have, so the export of `check` is refused inside another plugin even when its folder
is approved. A failed command also ends the caller's run, so what Moldability refuses is a normal
reply with `checked: false`.

**The mesh.** `model.mesh` lists the triangles in the order of the faces and does not say whose each
is. The list is cut by surface and area, and a cut that does not fit is refused: no check is better
than a check of the wrong faces. The mesh of a part in a moved component is in the component's own
coordinates. It can fit all the same, so the placement of the component decides, and such a part is
refused (CamCraftLabs#1321, 1321-moved-component.md). The number of triangles is estimated first,
since a mesh over 16,384 is a failed command.

**Accepted.** Where a rule samples the surface, the two routes measure at other points, so numbers
differ a little. On `tray971_low`, `check` finds the knife edge where a hole breaks into the
rounding (0.17 mm) and `check-part` does not. `check` stays the full check.

**Dropped.** Asking the user to grant the folder to the caller too: the scope of `plugin.run` is
empty whatever is granted. Reading the parameters of `check` in a "no export" mode: it saves
settings and draws the panel, and takes a negative parting as "not given".

**Cost to change.** Callers name the entry and its parameters; removing one needs a new entry name.
