---
issue: 1290
summary: "Hints for the work in a setup are a list of their own in the JSON (setup_hints), not findings, and cost no points"
---

## CamCraftLabs#1290 - hints for the work in a setup

**Decided.** The analysis JSON has a new field `setup_hints`, parallel to `setup_plan`: for each
setup a list of `{id, text}`, the most useful first. A hint is no finding: it has no severity, no
rule and no points. The JSON has all hints; a report shows three and puts the rest behind one line.
Advice that belongs to a finding is a fix of its rule file, and `src/advice.rs` adds the fixes that
wait for a condition after the checks ran, so that it cannot change a finding or a score.

**Why.** CamCraftLabs#1290 asks for hints that cost no points and stand with the setup or the
finding they belong to. A finding with no points would still count as a problem in the summary, and
a clean part would no longer be clean.

**Limits.** The hints are general shop practice, with no source and so with no limit in numbers. The
area for the tape is measured on the part. "At most half of the jaws" for the hint about the middle
is our own number. A part that is hollow in the file is called hollow only when an earlier setup of
the plan cut the hollow: in the setup that cuts it, its material still stands between the jaws.
