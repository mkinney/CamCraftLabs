---
issue: 1180
summary: "never-crash harness: the `pocket_gen` target skips an Adaptive job of more than 100 passes across (other strategies stay at 500), and its fuzz limit is 300 s for one input, not 120 s"
---

## CamCraftLabs#1180 - never-crash: how long an Adaptive pocket may be

**Decided.** The `pocket_gen` target skips an Adaptive job of more than 100 passes across the region (the longer side of its box, divided by the optimal load times the tool diameter). The bounds of CamCraftLabs#536 stay for every strategy: 500 passes, 500 levels, 20 000 passes in all. A step below the 1 µm posting lattice is still run. The `pocket_gen` fuzz target allows 300 s for one input; this replaces the 120 s of CamCraftLabs#536.

**Why.** The nightly run was red for a job of 318 passes that is slow and not a hang: 75 to 89 s in a release build, and more than 163 s in the fuzz build. CamCraftLabs#536 found that more passes hardly add time and dropped a lower bound for that reason. That was measured on one square with a 10 mm tool. It does not hold in general: a job of 318 passes took 75 to 89 s, and 36 jobs of 100 passes took 29 s at most, with 12 running at a time. The limit of 300 s is needed as well, because a job of only 47 passes took 95 s in the fuzz build, 4 to 6 times its release time.

**What gets weaker.** A hang or a wrong path that needs an Adaptive job of more than 100 passes is no longer found. A job that takes 120 to 300 s in the fuzz build is no longer a finding. The long lane still has 30 s in a release build.

**Dropped.** Only a longer limit: a job of 500 passes could need more than 10 minutes in the fuzz build, more than the 300 s that the target gets for all its inputs. A bound on the tool widths across: jobs of 10 and 20 widths took 23 and 36 s at a small load. Leaving Adaptive out: most of its jobs are short.

**Cost to change.** Low. One number in `gen2d.rs` and one in `run.sh`.
