---
issue: 1294
summary: "Show jaws draws the soft jaws way to hold: two blocks at the outline's width, suggested last of the jaw kinds; the shop mills them to the part, and no cut can be drawn with the plugin's commands"
---

## CamCraftLabs#1294 - the soft jaws way to hold in Show jaws

**Decided.** A fourth jaw kind, `Soft`: `JawType::of_way` maps the `soft_jaws` way to it, the
entry's `jaws` field takes `soft`, and the placement closes on the two opposite sides of the
part's outline at its outermost points (the outline module now also gives the closing direction
and the faces the jaws press on). A new refusal, `NoOutline`, says when no two opposite sides
stay, or when the two share less length along the jaws than the grip; the wide and low refusals
are the ones the other kinds use. The grip is what both jaws touch: the faces of each side that
reach its jaw, over the stretch that the two sides share. The button suggests the soft
jaws last of all — only when no plain, step or V way fits the part — and a script can ask for
them on any setup. The drawn jaws are two blanks at the outline's width, drawn as a plain pair:
the shop still has to mill them to the part's own shape, and the status line and the docs say so.
The Make it page keeps naming the soft jaws in words and does not draw them.

**Why.** The issue asks for the soft jaws way to hold to be drawn; #1250 and #1273, which it
waited for, are closed, and the way to hold is already offered (#1084), so nothing new is needed.
The decision of #1085 priced another jaw kind at "a `JawType`, a text id and its cuts in
`jaws_script.rs`"; the cuts turned out to be neither needed nor drawable: the blocks sit behind
the tangent planes of the outline, so the part never enters them and cutting the part's shape out
of a blank removes nothing (a test holds that the jaws clear the part). Suggesting the soft jaws
last keeps the button's answer on every part that has another kind of jaw exactly as it was (the
sheet part of #1273 keeps its vise on the right setup); before, such a part refused with "no way
to hold this part is a pair of jaws", which is the gap this issue names.

**Dropped.** Cutting the part's shape into the blocks with `solid.combine` and the part bodies as
tools: vacuous for the convex part between the tangent planes, and the host's answer for a tool
that never touches its target is unknown, so the run could fail on a design that is right. A
saddle or a milled face for round and leaning sides: no command of the plugin's twenty-two draws
one. Suggesting the soft jaws before the other kinds: it would change the button's answer on
parts that already have one, which the issue does not ask for. A setting for the outline's
opening: the `vise width` setting already bounds it, as it bounds every other kind.

**Cost to change.** A milled face or a saddle later needs a SolidCraft command that cuts one body
with another's shape, or a mesh import; the placement, the refusal and the texts stay as they
are. The Make it page can draw them with the same `jaws::place` call once its grip check passes
for them (its route skips the kind on purpose until then).
