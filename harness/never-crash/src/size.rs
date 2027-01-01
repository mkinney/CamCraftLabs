//! Which jobs the generator targets skip because of their size: a long job is
//! not a hang, and the time-limit property is not for it.
//! Provenance: our own harness; the bounds are measured (`docs/never-crash.md`).

use camcraft_geometry::geo2d::Region;

/// True when the job is legitimately huge (a part metres wide cut with a tool
/// a tenth of a millimetre wide takes minutes, not a hang). The time-limit
/// property is for jobs of at most about 500 passes across, 500 levels, and
/// 20 000 passes in all (the passes across, one time for each level).
pub fn too_big(region: &Region, widths: &[f64], stepdown: f64, depth: f64) -> bool {
    let Some((lo, hi)) = region.bounds() else {
        return false;
    };
    let span = (hi.x - lo.x).max(hi.y - lo.y);
    let width = widths
        .iter()
        .copied()
        .filter(|s| s.is_finite() && *s > 0.0)
        .fold(f64::INFINITY, f64::min);
    let levels = if stepdown.is_finite() && stepdown > 0.0 {
        depth / stepdown
    } else {
        0.0
    };
    let across = span / width;
    across > 500.0 || levels > 500.0 || across * levels.max(1.0) > 20_000.0
}

/// The most Adaptive passes across a region that the search runs. The time of
/// CamCraft's Adaptive planner grows with them: up to 29 s in a release build
/// at 100, 75 to 89 s at 318 (`docs/never-crash.md`, triage of 2026-12-24).
const MAX_ADAPTIVE_PASSES: f64 = 100.0;

/// True when an Adaptive job with this pass step takes minutes to plan.
pub fn adaptive_too_long(region: &Region, step: f64) -> bool {
    region
        .bounds()
        .is_some_and(|(lo, hi)| (hi.x - lo.x).max(hi.y - lo.y) / step > MAX_ADAPTIVE_PASSES)
}

/// A stock to leave of more than 100 m is a finding class (see
/// `findings/contour_gen/`): CamCraft accepts it and runs out of memory, so
/// the search skips it and goes on.
pub fn absurd_leave(leave: f64) -> bool {
    leave.abs() > 1e5
}

/// The widest cutter (mm) of a contour that the search runs: 100 m.
const MAX_CUTTER: f64 = 1e5;

/// True when a contour with this cutter diameter takes long and is not
/// refused. The ring that the cutter centre runs on has arcs of half the
/// diameter, in chords that stay within 0.005 mm, so a 1e9 mm cutter makes a
/// ring of about a million points (triage of 2027-01-01). From 2e12 mm
/// the radius is past CamCraft's coordinate limit: it refuses the job at once,
/// so that is run, and so is a cutter that is not a number.
pub fn cutter_too_wide(diameter: f64) -> bool {
    diameter > MAX_CUTTER && diameter < 2e12
}
