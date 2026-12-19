---
issue: 570
summary: "The Moldability plugin's `check` takes any pull: `pull_xyz` or one picked flat face (outward normal) or straight edge (towards +Z); a pick is saved as numbers; an input that would be ignored is refused"
---

## CamCraftLabs#570 - Moldability takes any pull direction

**Decided.** The `check` input gets two fields. `pull` gains the values `pick` and `xyz` beside the
six axes. `pull_xyz` is text `x,y,z`. `pull_pick` is SolidCraft's selection list with one face or
edge. A flat face gives its outward normal (`model.faces`, `plane_normal`). A straight edge gives
its direction (`model.edges`), taken towards +Z, else +Y, else +X, because an edge has no sense of
its own. A curved face or edge is refused. The install now also asks for `model.edges`, a read.

A pick is turned into `pull: xyz` with its numbers before the check, and that is what is saved: a
pick names a face of one design and would not outlive an edit.

An input that would be ignored is refused: `pull_xyz` or `pull_pick` beside an axis in `pull`.
Without `pull`, either one is used.

**Why.** A field shown only for its `pull` value keeps an earlier viewport selection (a click on a
finding selects faces) from changing the pull without the user choosing to pick.

Source: SolidCraft's plugin documents and command schemas (Apache-2.0), v0.60.2.
