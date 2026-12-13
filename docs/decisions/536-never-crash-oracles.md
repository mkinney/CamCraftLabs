## CamCraftLabs#536 - never-crash: what the area check and the too-big filter allow

**Decided.** The area checks of `region_ops` (union, intersection, offset) allow, on top of the old share of the area, one unit of CamCraft's lattice (`1 / geo2d::SCALE` mm, today 1e-6 mm) times the boundary length of the input regions. The pocket filter for jobs that are too big to time reads the pass step that CamCraft uses: the optimal load times the tool diameter for Adaptive and Offset rings, the stepover for the other strategies. A step below the 1 µm posting lattice does not count, so such a job is run and timed.

**Why.** CamCraft snaps a boolean to an integer lattice of `SCALE` units per mm (1e6, so 1e-6 mm; its source comment says 1 µm, which does not match the number). For the nightly input (a triangle 1 000 000 000 mm long) the union was 104.625 mm² against a part of 149.625 mm². The same shapes with the far point at 100 000 mm give 183.35 mm², as expected. Adaptive and Offset rings ignore the stepover (`PocketStrategy::steps_by_load`), so the filter let a job of about 700 passes through and the 30 s limit reported it as a hang (12 s on a desktop machine, then a normal result). CamCraft refuses a step below the lattice at once; the older input `corpus/pocket_gen/slow-6s` is such a job and has to stay checked.

**What gets weaker.** For shapes near the normal grid (coordinates within ±32 mm) the extra allowance is far below 0.01 mm². For very long or very large shapes the area check can no longer see an error smaller than the lattice allowance, which can be large. Adaptive and Offset rings jobs of more than 500 passes are no longer run.

**Dropped.** A limit on the coordinates of the generated loops: it would take the huge numbers away from the no-panic check. A longer time limit: a smaller load would pass it again. Recording the sliver as a CamCraft finding in `known/`: the drift follows from the lattice and is far outside any machine.

**Cost to change.** Low. A few lines in `plane.rs` and `gen2d.rs`.
