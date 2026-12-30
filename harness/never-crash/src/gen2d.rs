//! Targets: the 2D pocket and contour generators of `camcraft-motion`, and the
//! validation of their parameters at command creation.
//! Provenance: our own harness. The stock-limit oracle is ours: a cut stays
//! inside the region's box widened by the tool, the leads and the stock to
//! leave, and between the clearance plane and the lowest cut level.

use crate::bytes::Bytes;
use crate::plane::{far_loops, loops};
use camcraft_cl::cl::Toolpath;
use camcraft_geometry::geo2d::{Loop, Point2, Region};
use camcraft_motion::entry::Entry3D;
use camcraft_motion::links::Links;
use camcraft_motion::machining2d::{
    ContourParams, Lead, PocketParams, PocketStrategy, Side, contour, pocket,
};
use camcraft_motion::path_picks::PathPicks;

pub(crate) fn pocket_params(b: &mut Bytes) -> PocketParams {
    let strategy = match b.u8() % 5 {
        0 => PocketStrategy::Zigzag,
        1 => PocketStrategy::Waterline,
        2 => PocketStrategy::Adaptive,
        3 => PocketStrategy::OffsetRings,
        _ => PocketStrategy::Auto,
    };
    let entry = match b.u8() % 3 {
        0 => Entry3D::Plunge,
        1 => Entry3D::Ramp,
        _ => Entry3D::Helix,
    };
    PocketParams {
        tool_diameter: b.dim(),
        stepover: b.dim(),
        stock_to_leave: if b.flag() { 0.0 } else { b.coord() },
        clearance_z: b.coord().max(10.0 * f64::from(b.flag())),
        top_z: b.coord(),
        bottom_z: b.coord(),
        stepdown: b.dim(),
        feed: b.dim() * 100.0,
        plunge_feed: b.dim() * 50.0,
        climb: b.flag(),
        strategy,
        retract_z: if b.flag() { None } else { Some(b.coord()) },
        entry,
        helix_radius: b.dim(),
        optimal_load: b.dim() / 25.0,
        blend_turns: b.flag(),
        blend_radius: if b.flag() { None } else { Some(b.dim()) },
        links: Links::PLANAR,
    }
}

pub(crate) fn contour_params(b: &mut Bytes) -> ContourParams {
    let lead = match b.u8() % 3 {
        0 => Lead::None,
        1 => Lead::Linear { length: b.dim() },
        _ => Lead::Linear { length: b.coord() },
    };
    let side = match b.u8() % 3 {
        0 => Side::Auto,
        1 => Side::Inside,
        _ => Side::Outside,
    };
    ContourParams {
        tool_diameter: b.dim(),
        stock_to_leave: if b.flag() { 0.0 } else { b.coord() },
        clearance_z: b.coord().max(10.0 * f64::from(b.flag())),
        retract_z: b.coord(),
        top_z: b.coord(),
        bottom_z: b.coord(),
        stepdown: b.dim(),
        feed: b.dim() * 100.0,
        plunge_feed: b.dim() * 50.0,
        climb: b.flag(),
        side,
        lead,
        tolerance: if b.flag() { 0.01 } else { b.dim() / 100.0 },
        tab_count: u32::from(b.u8() % 4),
        tab_width: b.dim(),
        tab_height: b.dim(),
        entry: Entry3D::Plunge,
        helix_radius: b.dim(),
        blend_turns: b.flag(),
        blend_radius: None,
        links: Links::PLANAR,
        picks: PathPicks::default(),
        stock_footprint: None,
        stock_solid: None,
    }
}

/// Every move is finite, and stays inside the stock limits (see the module
/// comment). `reach` is the margin that this operation may use outside the
/// region's box.
pub fn check_path(
    what: &str,
    tp: &Toolpath,
    region: &Region,
    reach: f64,
    z: (f64, f64),
) -> Result<(), String> {
    let bounds = region.bounds();
    let (zlo, zhi) = (z.0.min(z.1), z.0.max(z.1));
    for (i, m) in tp.moves.iter().enumerate() {
        // The first move starts at the machine's own start point, not in the region.
        let ends: &[_] = if i == 0 { &[m.to] } else { &[m.from, m.to] };
        for p in ends.iter().copied() {
            if !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()) {
                return Err(format!("{what}: move {i} has a non-finite point"));
            }
            if p.z < zlo - 1e-6 - reach || p.z > zhi + 1e-6 + reach {
                return Err(format!(
                    "{what}: move {i} at z={} is outside {zlo}..{zhi}",
                    p.z
                ));
            }
            if let Some((lo, hi)) = bounds
                && (p.x < lo.x - reach
                    || p.x > hi.x + reach
                    || p.y < lo.y - reach
                    || p.y > hi.y + reach)
            {
                return Err(format!(
                    "{what}: move {i} at ({}, {}) is outside the region box widened by {reach}",
                    p.x, p.y
                ));
            }
        }
    }
    Ok(())
}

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
fn absurd_leave(leave: f64) -> bool {
    leave.abs() > 1e5
}

/// A region from bytes: up to `n` loops, unioned. None also for loops on
/// which the polygon library leaves the integer range (a finding class, see
/// [`crate::far`]).
pub(crate) fn region_of(b: &mut Bytes, n: usize) -> Result<Option<Region>, String> {
    let l = loops(b, n)?;
    if far_loops(&l) {
        return Ok(None);
    }
    Ok(Region::union_all(l).ok())
}

/// Pocket generation: a path, or a clean error that names the cause.
pub fn pocket_gen(data: &[u8]) -> Result<(), String> {
    let mut b = Bytes::new(data);
    let Some(region) = region_of(&mut b, 3)? else {
        return Ok(());
    };
    let p = pocket_params(&mut b);
    // What spaces the passes: Adaptive and Offset rings read the optimal
    // load (a share of the tool diameter) and never the stepover. A step below
    // CamCraft's 1 um posting lattice makes no long job: CamCraft has to
    // refuse it, so it is timed.
    let step = if p.strategy.steps_by_load() {
        p.optimal_load * p.tool_diameter
    } else {
        p.stepover
    };
    let step = if step < 1e-3 { f64::INFINITY } else { step };
    if too_big(
        &region,
        &[p.tool_diameter, step],
        p.stepdown,
        (p.top_z - p.bottom_z).abs(),
    ) || (p.strategy == PocketStrategy::Adaptive && adaptive_too_long(&region, step))
        || absurd_leave(p.stock_to_leave)
    {
        return Ok(());
    }
    match pocket(&region, &p) {
        Ok(tp) => {
            let reach = p.tool_diameter + p.stock_to_leave.abs() + 1.0;
            check_path(
                "pocket",
                &tp,
                &region,
                reach,
                (p.bottom_z.min(p.top_z), p.clearance_z.max(p.top_z)),
            )
        }
        Err(e) if e.to_string().trim().is_empty() => Err("pocket: empty error text".into()),
        Err(_) => Ok(()),
    }
}

/// Contour generation. A tab higher than the cut depth lifts the path above
/// the clearance plane (a finding, see `docs/never-crash.md`); this target
/// allows it, so that the search goes on.
pub fn contour_gen(data: &[u8]) -> Result<(), String> {
    contour_core(data, false)
}

/// [`contour_gen`] with no allowance for tabs above the cut: the target of
/// the stored finding.
pub fn contour_gen_strict(data: &[u8]) -> Result<(), String> {
    contour_core(data, true)
}

/// Contour generation with valid parameters: a rectangle with up
/// to one more rectangle, top at or above bottom, clearance above top, retract
/// between them, positive feeds. Most inputs reach a path, so the path
/// oracle of [`check_path`] runs; [`contour_gen`] takes the raw bytes.
pub fn contour_valid(data: &[u8]) -> Result<(), String> {
    contour_valid_path(data).map(|_| ())
}

/// [`contour_valid`], reporting whether the input reached a checked path.
pub fn contour_valid_path(data: &[u8]) -> Result<bool, String> {
    let mut b = Bytes::new(data);
    let mut all = Vec::new();
    for i in 0..=b.count(1) {
        let (x, y) = (f64::from(b.u8() % 40) / 4.0, f64::from(b.u8() % 40) / 4.0);
        let (w, h) = (
            f64::from(b.u8() % 60) / 4.0 + 1.0,
            f64::from(b.u8() % 60) / 4.0 + 1.0,
        );
        let pts = vec![
            Point2::new(x, y),
            Point2::new(x + w, y),
            Point2::new(x + w, y + h),
            Point2::new(x, y + h),
        ];
        match Loop::new(pts) {
            Ok(l) => all.push(l),
            Err(_) if i > 0 => {}
            Err(e) => return named_err(&e.to_string()),
        }
    }
    let Ok(region) = Region::union_all(all) else {
        return Ok(false);
    };
    let top = f64::from(b.u8() % 8);
    let bottom = top - f64::from(b.u8() % 12);
    let clearance = top + 1.0 + f64::from(b.u8() % 10);
    let retract = top + f64::from(b.u8()) / 255.0 * (clearance - top);
    let d = (f64::from(b.u8() % 40) + 1.0) / 4.0;
    let p = ContourParams {
        tool_diameter: d,
        stock_to_leave: f64::from(b.u8() % 8) / 8.0,
        clearance_z: clearance,
        retract_z: retract,
        top_z: top,
        bottom_z: bottom,
        stepdown: f64::from(b.u8() % 4) + 1.0,
        feed: 600.0,
        plunge_feed: 200.0,
        climb: b.flag(),
        side: match b.u8() % 3 {
            0 => Side::Auto,
            1 => Side::Inside,
            _ => Side::Outside,
        },
        lead: if b.flag() {
            Lead::None
        } else {
            Lead::Linear {
                length: f64::from(b.u8() % 20) / 4.0 + 0.25,
            }
        },
        tolerance: 0.1,
        tab_count: u32::from(b.u8() % 4),
        tab_width: f64::from(b.u8() % 20) / 4.0 + 0.5,
        tab_height: f64::from(b.u8() % 12) / 4.0 + 0.25,
        entry: Entry3D::Plunge,
        helix_radius: d / 4.0,
        blend_turns: b.flag(),
        blend_radius: None,
        links: Links::PLANAR,
        picks: PathPicks::default(),
        stock_footprint: None,
        stock_solid: None,
    };
    run_contour(&region, &p, false)
}

fn contour_core(data: &[u8], strict: bool) -> Result<(), String> {
    let mut b = Bytes::new(data);
    let Some(region) = region_of(&mut b, 3)? else {
        return Ok(());
    };
    let p = contour_params(&mut b);
    run_contour(&region, &p, strict).map(|_| ())
}

/// Runs one contour job; `Ok(true)` when it made a path and the path passed.
fn run_contour(region: &Region, p: &ContourParams, strict: bool) -> Result<bool, String> {
    if too_big(
        region,
        &[p.tool_diameter, p.tolerance],
        p.stepdown,
        (p.top_z - p.bottom_z).abs(),
    ) || absurd_leave(p.stock_to_leave)
    {
        return Ok(false);
    }
    match contour(region, p) {
        Ok(tp) => {
            let lead = match p.lead {
                Lead::Linear { length } => length.abs(),
                _ => 0.0,
            };
            let reach = 2.0 * p.tool_diameter + p.stock_to_leave.abs() + 4.0 * lead + 1.0;
            let mut zhi = p.clearance_z.max(p.top_z);
            if !strict && p.tab_count > 0 && p.tab_height.is_finite() {
                zhi = zhi.max(p.bottom_z.min(p.top_z) + p.tab_height);
            }
            check_path(
                "contour",
                &tp,
                region,
                reach,
                (p.bottom_z.min(p.top_z), zhi),
            )
            .map(|()| true)
            .map_err(|m| format!("{m} [clearance {}, retract {}, top {}, bottom {}, tool {}, tabs {} x {} wide {} high]", p.clearance_z, p.retract_z, p.top_z, p.bottom_z, p.tool_diameter, p.tab_count, p.tab_width, p.tab_height))
        }
        Err(e) if e.to_string().trim().is_empty() => Err("contour: empty error text".into()),
        Err(_) => Ok(false),
    }
}

/// Validation at command creation: a parameter set with a non-finite number
/// is refused with a named error; no set panics.
pub fn params_validate(data: &[u8]) -> Result<(), String> {
    let mut b = Bytes::new(data);
    let p = pocket_params(&mut b);
    let all_finite = [
        p.tool_diameter,
        p.stepover,
        p.stock_to_leave,
        p.clearance_z,
        p.top_z,
        p.bottom_z,
        p.stepdown,
        p.feed,
        p.plunge_feed,
        p.helix_radius,
        p.optimal_load,
    ]
    .iter()
    .all(|v| v.is_finite());
    match p.validate() {
        Ok(()) if !all_finite => Err("PocketParams::validate accepted a non-finite number".into()),
        Ok(()) => Ok(()),
        Err(e) if e.to_string().trim().is_empty() => {
            Err("PocketParams::validate: empty error text".into())
        }
        Err(_) => Ok(()),
    }
}

fn named_err(text: &str) -> Result<bool, String> {
    if text.trim().is_empty() {
        Err("Loop::new: empty error text".into())
    } else {
        Ok(false)
    }
}
