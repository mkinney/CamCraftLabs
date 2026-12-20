---
issue: 663
summary: "Post checker: on LinuxCNC and PathPilot a G92 block with no axis word is an error (LinuxCNC Documentation 2.9.7, p. 974; Tormach Knowledge Base, Programming 1100MX, p. 14)"
---

## CamCraftLabs#663 - Post checker: G92 needs an axis word

**Decided.** A new rule kind, `axis-word-required`, with the codes it holds for. A block with one of these codes and no axis word (X, Y, Z, A, B, C, U, V, W) is a finding. LinuxCNC and PathPilot get it for G92, as an error: both cite an `alarm_if` fact (LinuxCNC Documentation 2.9.7, p. 974; Tormach Knowledge Base, Programming 1100MX, p. 14).

**Why.** The facts were in `data/ncfacts` and no rule used them, so the checker passed a G92 that the control stops at.

**Which axis letters.** Any of the nine letters of RS-274/NGC is enough. Whether the machine has that axis (PathPilot mill: X, Y, Z, A) is a different fact, and not checked here. A word whose value is an expression still counts as an axis word.

**Category.** "state before motion": G92 sets the coordinate system, like the work-offset check of that row. No new category, so the coverage table keeps its length.

**Dropped.** Haas NGC and FANUC 0i-F: their G92 facts describe the shift (and on FANUC a spindle speed clamp with S), not a refusal without axis words, so G92 stays unchecked there. G92.1, G92.2 and G92.3 take no axis words and are not in the rule. The PathPilot 24R router and plasma facts are not bound: the binding is that of the mill.

**Cost to change.** Two lines in two bindings; one module of 31 lines.
