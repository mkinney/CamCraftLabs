# findings (the shared report form)

[All tools](../../README.md#utilities)

nc-lint, cl-check, machinability, mold and the formula checks emit it; the review-tui and the web pages read its JSON form. Every generated nc-lint rule has a `why` in its spec; whether `impact` and suggestions are complete for all 140 rules is still open, and no issue tracks that yet ([decision](../decisions/44-readme-findings-pointer.md)).

Every tool reports a finding in one form (crate `findings`): what and where, why it matters (with the source and, when measured, the value against the limit), severity (`unsafe`, `will fail`, `costly`, `note`), suggestions with their trade-offs (or the reason that no safe fix exists), and a stable rule id. `nc-lint lint --format text|markdown|json` prints it. Example, for `G01 X5.` with no feed rate set (Fanuc 0i-F rule set):

```
a.nc:1: will fail [FANUC-0IF-MC-03] G01 without a F word in this or an earlier block
    block: G01 X5.
    why: A G01 cutting move needs a feed rate. F is modal, but the first G01 must have an F in it or earlier; otherwise the control stops with an alarm.
    source: D74F-0210-PB11-02.1-2018 p.99
    suggestion 1: Add an F word to this block or an earlier one.
        trade-off: The feed must suit the tool and the material; take it from your cutting data.
```

`cl-check run ... --format text|markdown|json` prints its findings in this form too (6 rules, `CLCHECK-*`). Example, for a rapid move that goes through the part (a test keeps this text equal to the real output):

```
part.nc:42, operation Rough, deepest at X12.500 Y3.000 Z-1.200, 3 point(s): unsafe [CLCHECK-RAPID-GOUGE] A rapid move goes through the part surface
    why: A rapid runs at full machine speed with no chance to stop; a tool that meets the part there crashes, which can break the tool, the part and the spindle.
    measured: 0.800 mm below the surface; limit: 0.010 mm
    source: docs/clcheck-report.md
    suggestion 1: Raise the retract plane, or the clearance height of this operation, above the part
        trade-off: A little more air-cutting time on every retract
    suggestion 2: Change the move to a feed move down to the start of the cut (not sure: check it for your job)
        trade-off: Slower approach, but the tool then meets the part at feed, which is safer than at rapid
```

The formula checks report in this form too (`formulas::check`, 8 rules, `FORMULA-*`). The harness `harness/camcraft-oracle` turns each CamCraft function that differs from its published formula into a finding, and writes the JSON when `FORMULA_FINDINGS_JSON=<file>` is set. Example, from the first real result (the scallop stepover; a test keeps this text equal to the real output):

```
CamCraft function motion::finishing3d::scallop_stepover, worst input r=4.491, tol/r=0.4999: costly [FORMULA-SCALLOP-STEPOVER] The stepover for a cusp tolerance is larger than the exact formula gives
    why: A ball-end cutter leaves ridges (cusps) between passes. The exact stepover for a cusp of height h is 2 sqrt(2 R h - h^2). A shorter form, sqrt(8 R h), is close for small h but always gives a larger stepover, so the finished floor is rougher than the user asked for.
    measured: relative difference 1.547e-1 (worst of 2604 inputs); limit: 1e-9
    source: Qu and Stucker 2001, STL-based Finish Machining of Rapid Manufacturing Parts and Tools (refs qu2001stlbased) (pdf page) p.4
    suggestion 1: Use the exact inverse, 2 sqrt(2 R h - h^2), for the stepover.
        trade-off: Slightly smaller stepover, so a few more passes; the cusp then equals the tolerance.
    suggestion 2: Keep the short form and state in the setup that the cusp can be above the tolerance (up to about 0.5% for h/R below 0.01). (not sure: check it for your job)
        trade-off: No change to existing programs, but the tolerance is not a guarantee.
```

Print a saved JSON report with `cargo run -p findings -- text report.json` (or `markdown`).
