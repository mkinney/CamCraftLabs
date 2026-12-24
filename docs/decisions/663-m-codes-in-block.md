---
issue: 663
summary: "Post checker: more than one M code in a block is an error on Haas, and on FANUC, where a parameter can allow three; more than four is an error on LinuxCNC and PathPilot, as are two M codes of one modal group; M7 with M8 is an error on LinuxCNC and not reported on PathPilot"
---

## CamCraftLabs#663 - Post checker: M codes that share a block

**Decided.** A new rule kind, `m-words`, with the most M codes that a block holds, in a new category "number of M codes in a block". The M groups of LinuxCNC, and the coolant group of PathPilot, use the rule kind `modal-group` that the G groups have. All are errors. Guide: [postcheck-m-codes.md](../tools/postcheck-m-codes.md).

| Control | Most in a block | Groups added |
|---|---|---|
| Haas NGC | 1 (96-8210, p. 467) | none |
| FANUC 0i-F | 1, or 3 with parameter 3404#7 (B-64697EN/01, p. 257) | none |
| LinuxCNC | 4 (LinuxCNC Documentation 2.9.7, p. 920) | stop, I/O, tool change, spindle, coolant, overrides (pp. 920, 924) |
| PathPilot | 4 (Tormach Knowledge Base, Programming - 1100MX, p. 1) | coolant (pp. 1, 4) |

**Why.** The facts were in `data/ncfacts` and no rule used them. The checker passed `M3 M5` on LinuxCNC and `M3 M8` on Haas.

**Error on Haas.** The fact states a limit and no alarm. It has the same form as the Haas fact on two G codes of one group, which is an error here already, and nc-lint calls it "will fail" (`HAAS-NGC-MILL-02`).

**Error on FANUC.** The program does not show the parameter. A program that depends on a setting of the machine is an error in this checker, as for the plane and distance mode (parameter 3402). The message names both numbers.

**M7 with M8.** Both are in the coolant group of LinuxCNC and PathPilot, and the same pages say that they can be on together. The first decision ([663-post-checker.md](663-post-checker.md)) left PathPilot's group out for this reason. On LinuxCNC the whole group is bound: p. 920 allows one M word of a group in a block, and `rs274` refuses `M7 M8` ("on together" means from two blocks). On PathPilot the group is bound as two pairs, M7 with M9 and M8 with M9: a result of LinuxCNC is not used for PathPilot, and no run on a PathPilot has settled the pair.

**A new category.** Counted under "modal groups", the FANUC report would say that modal groups are covered, and they are not.

**Dropped.** A group for M19, M61 and M100 to M199: no fact in the form that the check of the bindings reads. Counting the M words of a G65 or G66 block: they are arguments.

**What it can miss.** `M7 M8` on PathPilot, if that control refuses it as LinuxCNC does. A block with an expression or in an O-word branch: it is listed, not checked.

**Cost to change.** One rule file for each control and one module. The report has one more category: at fold-in, an addition.
