---
issue: 663
summary: "Post checker: while a G68 rotation in the plane is active, G27 to G30 and a change of the coordinate system (G52 to G59, G54.1, G92) are errors on FANUC, and a change of plane is an error on FANUC and Haas; a G68 with I, J or K, or a rotation that is not certain, is listed; \"rotation (G68)\" is a new coverage category"
---

## CamCraftLabs#663 - Post checker: codes that are refused in a G68 rotation

### A reference return or a new coordinate system in a rotation (FANUC)

**Decided.** On FANUC (B-64694EN-2, p. 201) these codes are an error while a G68 rotation is active (`code-in-rotation`): G27, G28, G29, G30, and G52 to G59 with G54.1, and G92. The state is the one after the codes of the block, so `G69 G28 Z0` passes: the facts (p. 200) allow other commands in the block of a G69. A G92 with S and no axis word is the limit of the spindle speed and passes.

**Why.** The facts were in `data/ncfacts` and no rule used them. A program that returned to the reference point with the G69 forgotten passed, with its moves listed only as "coordinate transform active". The fact calls this "not allowed" and names no alarm number. It is an error, like the plane change under cutter compensation, which rests on a fact of the same kind.

**Dropped.** G92.1 and G50.3: the fact does not name them. The same rule for Haas: its facts do not refuse these codes in a rotation.

**What it can miss.** A rotation that the control already has before the program starts, or that a subprogram in another file leaves on.

**Cost to change.** One rule in the binding.

### A change of plane in a rotation (FANUC, Haas)

**Decided.** G17, G18 or G19 that changes the plane while a G68 rotation is active is an error (`plane-in-rotation`; FANUC B-64694EN-2, p. 200; Haas 96-8210, p. 400). The plane code in the block that starts the rotation, or before it, belongs to the rotation and passes. A code for the plane that is already active, or after a plane that is not known, is listed as not checked, as for cutter compensation.

**Cost to change.** One rule in the binding of each control.

### Only where the rotation is certain

**Decided.** The two checks hold for G68 alone. A G68 with an I, J or K word is a conversion in space on FANUC, and these facts are about the rotation in the plane: it is listed. So is a refused code after a call or a branch that can have ended the rotation, and one in the block that starts it, because the facts do not give the order of the two. G68.2 to G68.4 (tilted plane) are other functions: these rules say nothing about them.

**Why.** An error must rest on the fact that it cites. A listed line is visible in the report.

### Coverage

"rotation (G68)" is a new category. PathPilot and LinuxCNC have no facts for G68 and show it as not covered.
