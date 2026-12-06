# CamCraft against the formula oracles

CamCraft `main` at `be2be51` (2026-12-06). Made by `cargo test --manifest-path harness/camcraft-oracle/Cargo.toml -- --nocapture` (what `harness/run.sh` runs). "Agrees" means a relative difference of at most 1e-9 over the whole sweep.

| Formula | CamCraft function | Cases | Max rel. diff | Worst input | Verdict | Note |
|---|---|---:|---:|---|---|---|
| scallop-ball-flat (inverse) | `motion::finishing3d::scallop_stepover` | 2604 | 1.547e-1 | r=4.491, tol/r=0.4999 | DIFFERS | CamCraft uses sqrt(8 r tol), the small-cusp form; exact is 2 sqrt(2 r tol - tol^2) |
| scallop-ball-flat (cusp left) | `motion::finishing3d::scallop_stepover` | 2604 | 9.721e-1 | r=11.200, tol/r=0.4999: cusp 1.9721*tol | DIFFERS | cusp the CamCraft stepover leaves, relative to the requested tol (always above it) |
| engagement-angle | `motion::load::degrees_of_load` | 402 | 1.983e-16 | ae/D=0.282113 | agrees |  |
| engagement-angle (inverse) | `motion::load::load_of_degrees` | 402 | 0.000e0 | deg=0.0100 | agrees |  |
| mean-chip-thickness | `tools::cutting::mean_chip` | 4444 | 1.104e-13 | fz=0.2381, ae/D=0.00010 | agrees | CamCraft writes 1 - cos(phi) as 2 ae/D |
| chord-sagitta | `geometry::profile_mesh::profile_chord_error` | 2624 | 2.277e-12 | r=272.30, theta=2.86 deg, n=4 | agrees | compared after removing CamCraft's fixed 1e-6 mm margin; radius recovered from the bulge |
| spindle-speed-feed (n) | `tools::cutting::rpm_for` | 1764 | 0.000e0 | Vc=5.0, D=0.20 | agrees |  |
| spindle-speed-feed (n) | `tools::turning_data::rpm_at` | 1764 | 0.000e0 | Vc=5.0, D=0.20 | agrees |  |
| spindle-speed-feed (vf) | `tools::cutting::feed_for` | 5808 | 0.000e0 | fz=0.001, z=1, n=100 | agrees |  |

Formulas agreeing: **4/5**.

## Finding: scallop stepover leaves a cusp above the tolerance

`scallop_stepover(r, tol)` returns `sqrt(8 r tol)`, the small-cusp form of the ball-end cusp law. The exact inverse is `2 sqrt(2 r tol - tol^2)`, which is always smaller, so the stepover CamCraft returns leaves a cusp that is always taller than `tol` on a flat floor. Samples at r = 1:

| tol/r | CamCraft s | exact s | cusp left | over tol |
|---:|---:|---:|---:|---:|
| 0.001 | 0.08944 | 0.08942 | 0.00100 | +0.05% |
| 0.01 | 0.28284 | 0.28213 | 0.01005 | +0.51% |
| 0.1 | 0.89443 | 0.87178 | 0.10557 | +5.57% |
| 0.25 | 1.41421 | 1.32288 | 0.29289 | +17.16% |

At the reach ceiling that CamCraft itself enforces (tol < r/2), the cusp approaches 2 tol (= r). For usual finishing values (tol/r below 0.01) the excess is below 0.5%. The function's doc comment writes the cusp with `≈`, and the doc comment of `scallop_ceiling` calls `sqrt(8 r tol)` the small-cusp form, so this is a documented approximation; its effect (a cusp above tol) is not documented, and it is listed as a finding because the result is not conservative. Not filed on CamCraft (CamCraftLabs#20 part 1 reports only).
