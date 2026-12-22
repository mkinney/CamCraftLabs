---
issue: 663
summary: "Refuse blank rs274 evidence before publishing a comparison"
---

## CamCraftLabs#663 - Blank output is insufficient comparison evidence

**Decided.** Refuse empty or whitespace-only UTF-8 interpreter output with
status 2 before printing summaries or writing `compare.json`. Preserve any
existing comparison and all inputs. Nonblank output retains the existing
parser and non-blocking difference policy. No output schema changes.

**Why.** Synthetic CLI regressions show that an empty interpreter file previously
produced a completed comparison with zero rs274 errors, regardless of checker
findings. Capturing no evidence cannot establish the interpreter's acceptance.
The refusal also applies after an earlier valid program in the selection.

**Dropped.** Treating silence as success confuses missing evidence with a
completed run. Requiring a particular banner or canonical instruction would
add an output-format assumption beyond this presence check. Adding process
exit records would change the shared lane's evidence contract and needs its
own design. Nonblank output alone still does not prove completion or validity.

**Cost to change.** Accepting silent runs later needs independent completion
evidence and regressions showing it cannot mask a failed interpreter. Callers
using empty synthetic success fixtures must supply nonblank synthetic evidence.
No new dependency, control fact or G-code acceptance rule is introduced.

**Fold-in.** Move the comparator, tests and usage guide into CamCraft test
tooling with CamCraftLabs#663. Proposed CamCraft issue: "Reject blank external
interpreter evidence without publishing a successful comparison." LinuxCNC
remains an external program in a container, never linked or vendored.
