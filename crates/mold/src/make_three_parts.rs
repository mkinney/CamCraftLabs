//! The pieces of the three-plate mold (CamCraftLabs#608) that `make_three_plate` puts together:
//! the plan's third plate and opening strokes, the sizes along the pull, the moves of the
//! cavities, a vent on any plane, and the notes.
//! Provenance: our own layout; the sizes are the MOLD-* rules of data/mold/rules.json; our own
//! picks are in docs/decisions/608-three-plate.md.

use crate::catalog::{f1, f2, t, tr};
use crate::make_cavities::{Base, cut};
use crate::make_pin::{Drop, PinPlace};
use crate::make_plan::{Cut, r4, r4v};
use crate::make_runner::{self, P, ball_up};
use crate::shape::Shape;
use machinability::geom::V;
use serde::Serialize;

/// The third plate of the plan: the runner's plane, the gates and the opening strokes, mm.
#[derive(Debug, Clone, Serialize)]
pub struct ThreePlate {
    /// Z of the plane between the sprue plate and the floating plate.
    pub runner_plane: f64,
    pub sprue_plate_mm: f64,
    pub floating_plate_mm: f64,
    pub moving_plate_mm: f64,
    /// Where the gate is on the part, and why.
    pub gate_place: PinPlace,
    /// Each cavity's gate, in the mold.
    pub gates: Vec<V>,
    /// How far the parting plane opens first: the part's height and a clearance.
    pub parting_stroke_mm: f64,
    /// How far the runner plane opens next: the runner's height, from the sprue's entry to the
    /// tip of the drop, and a clearance.
    pub runner_stroke_mm: f64,
}

/// The sizes along the pull, which depend on each other: a wider runner makes the plates
/// thicker, so the drop longer and its foot wider, and the runner is as wide as that foot.
pub(crate) struct Stack {
    pub d: f64,
    pub r_foot: f64,
    pub well: f64,
    pub plane: f64,
    pub z_b: f64,
}

pub(crate) fn stack(b: &Base, drop: &Drop, gate_z: f64, low: f64) -> Result<Stack, String> {
    let rules = &b.t.rules;
    let steel = rules.limit("MOLD-BLOCK", "sprue_steel_mm")?;
    let ratio = rules.limit("MOLD-COLD-SLUG", "length_runner_diameters")?;
    let r = |key: &str| rules.limit("MOLD-RUNNER", key);
    let sizes = make_runner::diameters(b.wall, r("last_over_wall_mm")?, r("last_min_mm")?, 1)?;
    let mut d = sizes.first().copied().ok_or(t("make.runner.none"))?;
    let seat = b.sprue.seat.depth();
    let tan = b.sprue.taper_per_side_deg.to_radians().tan();
    for _ in 0..make_runner::BALL_IN.len() {
        let length = steel + d / 2.0;
        let r_foot = b.sprue.entry_mm / 2.0 + length * tan;
        let well = 2.0 * r_foot * ratio;
        // Steel under the cavity as MOLD-BLOCK, and over the sprue's well and the runner.
        let plane = r4(low - b.walls.0.max(steel + well.max(d / 2.0)));
        let foot = 2.0 * drop.radius(gate_z - plane);
        if foot <= d + 1e-9 {
            return Ok(Stack {
                d,
                r_foot,
                well,
                plane,
                z_b: r4(plane - length - seat),
            });
        }
        d = ball_up(foot)?;
    }
    Err(t("make.three_plate.no_runner").into())
}

/// The moves of the cavities and the sprue's axis. Two cavities lie side by side along the part's
/// shorter size, four in two rows; the sprue is in the middle of the gates. One cavity has its
/// sprue `least` mm from the drop, toward the middle of the part.
pub(crate) fn places(n: u32, g: P, lo: V, hi: V, gap: f64, least: f64) -> (Vec<V>, P) {
    let size = [hi[0] - lo[0], hi[1] - lo[1]];
    if n == 1 {
        let to = (lo[0] + hi[0]) / 2.0 - g[0];
        let side = if to > 1e-6 { 1.0 } else { -1.0 };
        return (vec![[0.0; 3]], [r4(g[0] + side * least), g[1]]);
    }
    let half = |k: usize, least: f64| r4((size[k] + gap).max(least) / 2.0);
    let offsets = if n == 2 {
        let k = usize::from(size[1] < size[0]);
        let h = half(k, 2.0 * least);
        let at = |s: f64| {
            if k == 0 {
                [s * h, 0.0, 0.0]
            } else {
                [0.0, s * h, 0.0]
            }
        };
        vec![at(-1.0), at(1.0)]
    } else {
        let h = [0, 1].map(|k| half(k, 2f64.sqrt() * least));
        [(-1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (1.0, -1.0)]
            .map(|(x, y)| [x * h[0], y * h[1], 0.0])
            .to_vec()
    };
    (offsets, g)
}

/// A vent on the plane `z`: across `at`, along axis `k` from `from` to `to`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn vent(
    piece: String,
    k: usize,
    from: f64,
    to: f64,
    at: f64,
    w: f64,
    z: f64,
    depth: f64,
) -> Cut {
    let (mut min, mut max) = ([at - w / 2.0; 3], [at + w / 2.0; 3]);
    (min[k], max[k]) = (from.min(to), from.max(to));
    (min[2], max[2]) = (z, z + depth);
    let shape = Shape::Box {
        min: r4v(min),
        max: r4v(max),
    };
    cut(piece, "MOLD-VENT", shape)
}

/// The notes of the three-plate mold.
pub(crate) fn words(
    b: &Base,
    three: &ThreePlate,
    drop: &Drop,
    st: &Stack,
    flow: f64,
) -> Vec<String> {
    let at = three.gate_place.at;
    let gate_z = three.gates.first().map_or(0.0, |g| g[2]);
    let mut out = vec![
        tr!(
            "make.three_plate.gate",
            d = f2(drop.orifice),
            land = f2(drop.land),
            face = three.gate_place.face,
            x = f2(at[0]),
            y = f2(at[1]),
            reason = three.gate_place.reason,
            deg = drop.taper_deg,
            foot = f2(2.0 * drop.radius(gate_z - st.plane))
        ),
        tr!(
            "make.three_plate.plates",
            sprue = f1(three.sprue_plate_mm),
            floating = f1(three.floating_plate_mm),
            moving = f1(three.moving_plate_mm),
            parting_stroke = f1(three.parting_stroke_mm),
            height = f2(three.runner_plane),
            runner_stroke = f1(three.runner_stroke_mm)
        ),
        tr!("make.three_plate.runner", d = f2(st.d), flow = f1(flow)),
        t("make.three_plate.vents").into(),
        t("make.three_plate.clamp").into(),
    ];
    let holes = crate::gate_weld::weld_lines(
        &crate::make_checks::tris(b.brep),
        at[2] + three.gate_place.thickness_mm.min(b.wall) / 2.0,
        at,
        b.wall,
    );
    for h in holes {
        out.push(tr!(
            "make.weld",
            d = f1(h.hole_mm),
            x = f1(h.hole[0]),
            y = f1(h.hole[1])
        ));
    }
    if 2.0 * st.r_foot < st.d {
        out.push(tr!(
            "make.sprue_foot.runner",
            foot = f2(2.0 * st.r_foot),
            d = f2(st.d)
        ));
    }
    out
}
