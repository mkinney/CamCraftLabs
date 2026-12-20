---
issue: 663
summary: "Post checker: in a G68 rotation, scaling that starts (G51 on FANUC and Haas) or a mirror image that starts (G51.1 on FANUC) is an error; on FANUC so is a G68 with scaling and cutter compensation both on, and an incremental first move in the plane after the G69; what is not certain is listed"
---

## CamCraftLabs#663 - Post checker: the order of a G68 rotation with other modes

### Scaling and mirror image start before the rotation

**Decided.** G51 while a G68 rotation in the plane is active is an error on FANUC (B-64694EN-2, p. 204) and on Haas (96-8210, p. 260). G51.1 is one on FANUC (FANUC America training D74F-0210, p. 161). They use the check `code-in-rotation` of [the decision before this one](663-codes-in-rotation.md), with the same limits: a rotation that is not certain is listed.

**Why.** The facts give one order: mirror image, scaling, rotation. They do not say what the control does in another order, so nothing supports a program that depends on it.

**Dropped.** The order of the cancel codes. Facts of both controls put G69 before G50, but a G50 or G50.1 is also written as a safety line when nothing is active, and that is no fault. The Haas note that cutter compensation starts after G68 and ends before G69: the fact calls it a note on nesting, and FANUC takes G68 under compensation.

**Cost to change.** One rule in the binding.

### G68 with scaling and cutter compensation both on (FANUC)

**Decided.** It is an error (`rotation-in-scaled-comp`; B-64694EN-2, p. 204). Both modes must be on before the G68 and after its block. When one of them can have changed in a call or a branch, or changes in the block of the G68, or the G68 has I, J or K (a conversion in space), the block is listed.

**Cost to change.** One rule in the binding.

### The first move after the G69 is absolute (FANUC)

**Decided.** After a G69 that ended a rotation in the plane, an incremental move of an axis of the plane, with no absolute move before it, is an error (`absolute-after-rotation`; B-64694EN-2, p. 201). It is found once, at the first such move. An arc with a centre word of the plane is such a move also with no end point (a full circle): incremental it is the error, absolute it settles the rule.

**Why an error.** The control runs the program, but the fact says that the motion can be wrong. That is a worse result than a program that is refused.

**What is listed, not refused:** an incremental move in the block of the G69 itself, since the facts allow other commands there and do not give the order; G28, G30 or G53 in G91 that names an axis of the plane; a move along the tool axis only; a program that has set no G90 or G91; and a move after a call, a branch or a line that is not evaluated.

**What passes:** `G91 G28 Z0` after the G69, the usual end of a tool path, because it names no axis of the plane. It does not count as the absolute move either. An absolute move along the tool axis only leaves it open: an incremental move in the plane after it is listed.

**What it can miss.** A G69 with no rotation that the program itself started: it is read as a safety line.

**Cost to change.** One rule in the binding, and one field in the transform state.
