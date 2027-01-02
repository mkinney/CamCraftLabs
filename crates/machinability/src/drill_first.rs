//! Drill before the slope or the side is cut (CamCraftLabs#1291): a hole that starts on a slope, or
//! that has a thin wall beside it, starts straight and in full material while the block is still
//! whole. `advice` asks here whether that order of work helps a finding; the fix is in the file of
//! the rule.
//! Provenance: our own geometry; the order of work is general shop practice. The one limit is the
//! deep hole limit of the settings (MACH-HOLE-DEEP).

use crate::brep::Brep;
use crate::cyl::CylGroup;
use crate::frame::seen;
use crate::geom::{Mesh, V, add, dot, scale, unit};
use crate::hole_cross::MAX_DRILL;
use crate::plan::all_vertices;
use crate::roundstock;
use crate::rules::Hit;
use crate::settings::Settings;
use crate::sizes::square_to;
use findings::Severity;

/// The rule of a hole that starts on a slope, and the one of a hole with a thin wall beside it.
pub const SLANTED: &str = "MACH-HOLE-SLANTED";
pub const EDGE: &str = "MACH-HOLE-EDGE";
/// The rule of a bent sheet part, which is not cut from a block.
const SHEET: &str = "MACH-SHEET-PART";
/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;
/// The rays of [`clear`] run at this share of the radius from the axis, and this many of them.
const RIM: f64 = 0.9;
const RAYS: usize = 8;

/// The block that the part is cut from.
pub struct Block {
    frame: Option<V>,
    /// Which faces of the part are faces of the block.
    faces: Vec<bool>,
}

impl Block {
    /// None for a part that is not cut from a block: round stock, or a bent sheet.
    pub fn of(brep: &Brep, s: &Settings, hits: &[Hit]) -> Option<Block> {
        let sheet = hits.iter().any(|h| h.finding.rule_id == SHEET);
        if sheet || roundstock::find(brep, s.min_grip).is_some() {
            return None;
        }
        let (frame, faces) = (brep.frame(), brep.stock_faces());
        Some(Block { frame, faces })
    }

    /// A side of the block is square to `axis`.
    fn is_square_to(&self, axis: V) -> bool {
        seen(self.frame, axis).iter().any(|x| x.abs() > ALIGN)
    }
}

/// The finding `h` about the holes `holes` goes away when they are drilled in the whole block: the
/// slope or the side is cut (it is no face of the block), and each hole is square to the block and
/// not too deep from its flat side.
pub fn helps(
    (brep, mesh): (&Brep, &Mesh),
    s: &Settings,
    block: &Block,
    h: &Hit,
    holes: &[&CylGroup],
) -> bool {
    // The edge distance of a joint is about strength: no order of work helps it. The end of a slot
    // is milled, not drilled.
    let drilled = || holes.iter().all(|g| g.is_hole());
    if h.finding.rule_id == EDGE && (h.finding.severity == Severity::Note || !drilled()) {
        return false;
    }
    let mut others = h.faces.iter().filter_map(|f| brep.faces.get(*f));
    // Two holes too near each other have no such face.
    let Some(other) = others.find(|f| f.kind == "plane") else {
        return false;
    };
    let cut = s.machine_stock_faces || block.faces.get(other.id) == Some(&false);
    // The drill starts where the slope is: from the far side it needs no other order of work, and
    // it may need one more setup.
    let slope = (h.finding.rule_id == SLANTED).then_some(other.normal);
    let good = |g: &&CylGroup| from_block((brep, mesh), s, block, g, slope);
    cut && !holes.is_empty() && holes.iter().all(good)
}

/// A drill reaches the far end of the hole from a flat side of the block, along a tool direction
/// of the settings, and the hole is within the deep hole limit from there. With `slope`, the normal
/// of a slanted face, only from the side that this face looks to.
fn from_block(
    (brep, mesh): (&Brep, &Mesh),
    s: &Settings,
    block: &Block,
    g: &CylGroup,
    slope: Option<V>,
) -> bool {
    let (axis, wide) = (unit(g.axis), 2.0 * g.radius);
    let depth = |d: V| {
        let top = all_vertices(brep).map(|v| dot(*v, d));
        top.fold(f64::MIN, f64::max) - (dot(g.centre, d) - g.depth / 2.0)
    };
    wide <= MAX_DRILL
        && block.is_square_to(axis)
        && s.directions
            .iter()
            .filter(|d| dot(**d, axis).abs() > ALIGN)
            .filter(|d| slope.is_none_or(|n| dot(n, **d) > 0.0))
            .any(|d| clear(mesh, g, *d) && depth(*d) / wide <= s.max_hole_ratio + 1e-9)
}

/// Nothing of the part stands over the hole on the side `d`: the hole is open there.
pub(crate) fn clear(mesh: &Mesh, g: &CylGroup, d: V) -> bool {
    let (u, v) = square_to(d);
    let rim = (0..RAYS).map(|k| {
        let (sin, cos) = (std::f64::consts::TAU * k as f64 / RAYS as f64).sin_cos();
        let r = RIM * g.radius;
        add(g.centre, add(scale(u, r * cos), scale(v, r * sin)))
    });
    let mut starts = rim.chain([g.centre]);
    starts.all(|o| !mesh.blocked(o, d))
}
