//! More "Apply fix" kinds (CamCraftLabs#312), each offered only on rows of its own rule and made
//! of one ordinary SolidCraft command: a through hole (a cut through the floor), a shorter hole
//! (a join that fills its bottom), the nearest common drill size (the hole's wall offset) and a
//! small inside radius grown to the tool radius (the Fillet feature's radius; the plugin finds
//! the feature, see `Round`). The check after a fix is in `holefix_check.rs`. CamCraftLabs#573
//! adds a chamfer for a round outside edge (chamferfix.rs) and a wider deep narrow slot
//! (slotfix.rs), offered and checked the same way.
//! The issue's drill-point bottom is not offered: a `solid.cone` cut at the floor gives a cone
//! face with no seam edge, which the plugin's STEP reader cannot read back, so the fix could
//! not be checked (CamCraftLabs#355 review).
//! Provenance: our own geometry. The drill sizes are those of MACH-HOLE-SIZE (holes.rs); the
//! fillet area is fix.rs.

use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, V, add, dot, len, scale, sub, unit};
use crate::settings::Settings;
use crate::text::{f2, t, tr};
use serde::Serialize;
use std::f64::consts::PI;

pub const FLAT_BOTTOM: &str = "MACH-HOLE-FLAT-BOTTOM";
pub const DEEP: &str = "MACH-HOLE-DEEP";
pub const SIZE: &str = "MACH-HOLE-SIZE";
pub const SMALL_RADIUS: &str = "MACH-SMALL-RADIUS";
/// An outside edge round (CamCraftLabs#573: an edge break that a chamfer can take).
pub const EDGE_ROUND: &str = crate::edges::RULE;
/// A deep and narrow pocket or slot (CamCraftLabs#573: widened to a common cutter).
pub const DEEP_NARROW: &str = "MACH-DEEP-NARROW";
/// "Make it a through hole" is offered when the floor is at most this far from the other side
/// (CamCraftLabs#312: "when the floor is within a few mm of the other side"), mm.
pub const THROUGH_NEAR: f64 = 3.0;
/// A through cut goes this far past the other side, so that no skin is left, mm.
pub const OVERSHOOT: f64 = 1.0;
/// How far a fill or cut starts inside the material or the void it joins, so that its faces do
/// not lie on the part's own faces, mm.
pub const FILL: f64 = 0.01;

/// One fix of a hole or an inside radius.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    Through,
    Shorten,
    Smaller,
    Larger,
    GrowRadius,
    /// A round outside edge made a 45 degree chamfer (CamCraftLabs#573, chamferfix.rs).
    Chamfer,
    /// A deep narrow slot widened to a common cutter size (CamCraftLabs#573, slotfix.rs).
    Widen,
    /// A sharp inside corner relieved by a round cut, on the diagonal or into one wall
    /// (CamCraftLabs#1285, relief.rs).
    RelieveDiagonal,
    RelieveSide,
}

impl Action {
    pub const ALL: [Action; 9] = [
        Action::Through,
        Action::Shorten,
        Action::Smaller,
        Action::Larger,
        Action::GrowRadius,
        Action::Chamfer,
        Action::Widen,
        Action::RelieveDiagonal,
        Action::RelieveSide,
    ];

    /// The name of the action in requests (`action`) and the plugin's entries (`fix-<id>`).
    pub fn id(self) -> &'static str {
        match self {
            Action::Through => "through",
            Action::Shorten => "shorten",
            Action::Smaller => "smaller-drill",
            Action::Larger => "larger-drill",
            Action::GrowRadius => "grow-radius",
            Action::Chamfer => "chamfer-edge",
            Action::Widen => "widen-slot",
            Action::RelieveDiagonal => "relieve-diagonal",
            Action::RelieveSide => "relieve-side",
        }
    }

    pub fn parse(id: &str) -> Option<Action> {
        Action::ALL.into_iter().find(|a| a.id() == id)
    }

    /// The button text.
    pub fn title(self) -> &'static str {
        t(match self {
            Action::Through => "fix.action.through",
            Action::Shorten => "fix.action.shorten",
            Action::Smaller => "fix.action.smaller",
            Action::Larger => "fix.action.larger",
            Action::GrowRadius => "fix.action.grow",
            Action::Chamfer => "fix.action.chamfer",
            Action::Widen => "fix.action.widen",
            Action::RelieveDiagonal => "fix.action.relieve_diagonal",
            Action::RelieveSide => "fix.action.relieve_side",
        })
    }

    /// The rules whose findings the action fixes; it refuses every other row.
    pub fn rules(self) -> &'static [&'static str] {
        match self {
            Action::Through => &[FLAT_BOTTOM, DEEP, crate::bore::RULE],
            Action::Shorten => &[DEEP],
            Action::Smaller | Action::Larger => &[SIZE],
            Action::GrowRadius => &[SMALL_RADIUS],
            Action::Chamfer => &[EDGE_ROUND],
            Action::Widen => &[DEEP_NARROW],
            Action::RelieveDiagonal | Action::RelieveSide => &[crate::fix::SHARP_CORNER],
        }
    }
}

impl Action {
    /// The shape of the relief that the action cuts; none for the other actions.
    pub fn relief(self) -> Option<crate::relief::Shape> {
        match self {
            Action::RelieveDiagonal => Some(crate::relief::Shape::Diagonal),
            Action::RelieveSide => Some(crate::relief::Shape::Side),
            _ => None,
        }
    }
}

/// The actions offered on findings of `rule`.
pub fn actions_for(rule: &str) -> Vec<Action> {
    Action::ALL
        .into_iter()
        .filter(|a| a.rules().contains(&rule))
        .collect()
}

/// How one end of a hole's wall ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum End {
    Open,
    Flat,
    Cone,
}

/// A hole as the fixes see it: `axis` runs from the opening (`top`) to the bottom of its wall
/// (`bottom`); a through hole has both ends open.
#[derive(Debug, Clone, Serialize)]
pub struct Hole {
    pub number: usize,
    pub d: f64,
    pub axis: V,
    pub top: V,
    pub bottom: V,
    pub depth: f64,
    pub end: End,
    /// Material beyond a flat floor along the axis, to the other side of the part, mm.
    pub below: Option<f64>,
    /// A point on each face of the wall.
    pub wall: Vec<V>,
}

/// The finding `number` (from 1) and its rule, when it is one of `rules`.
pub fn finding<'a>(a: &'a Analysis, number: usize, rules: &[&str]) -> Result<&'a str, String> {
    let list = &a.report.findings;
    let f = number
        .checked_sub(1)
        .and_then(|i| list.get(i))
        .ok_or_else(|| tr!("fix.no_finding", n = number, last = list.len()))?;
    if !rules.contains(&f.rule_id.as_str()) {
        let list = rules
            .iter()
            .map(|r| r.to_string())
            .reduce(|list, last| tr!("list.and", list = list, last = last))
            .unwrap_or_default();
        return Err(tr!(
            "fix.wrong_rule",
            n = number,
            found = f.rule_id,
            rules = list
        ));
    }
    Ok(&f.rule_id)
}

fn group_of(brep: &Brep, a: &Analysis, number: usize) -> Result<CylGroup, String> {
    let mark = a.marks.get(number - 1).ok_or_else(|| tr!("fix.no_mark"))?;
    let first = *mark.faces.first().ok_or_else(|| tr!("fix.no_faces"))?;
    cyl::groups(brep)
        .into_iter()
        .find(|g| g.faces.contains(&first))
        .ok_or_else(|| tr!("fix.no_round", n = number))
}

/// The point on each face's wall at its largest triangle, on the cylinder of radius `r`.
fn wall_points(brep: &Brep, g: &CylGroup, r: f64) -> Vec<V> {
    let mut out = Vec::new();
    for &id in &g.faces {
        let Some(f) = brep.faces.get(id) else {
            continue;
        };
        let best = f
            .triangles
            .iter()
            .filter_map(|t| {
                Some([
                    *f.vertices.get(t[0])?,
                    *f.vertices.get(t[1])?,
                    *f.vertices.get(t[2])?,
                ])
            })
            .map(|[p, q, s]| {
                let area = len(crate::geom::cross(sub(q, p), sub(s, p)));
                (area, scale(add(add(p, q), s), 1.0 / 3.0))
            })
            .max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((_, c)) = best {
            let on_axis = add(g.centre, scale(g.axis, dot(sub(c, g.centre), g.axis)));
            let radial = unit(sub(c, on_axis));
            if radial.iter().all(|x| x.is_finite()) {
                out.push(add(on_axis, scale(radial, r)));
            }
        }
    }
    out
}

/// The hole of finding `number`: its axis, ends and the material below a flat floor.
pub fn hole(brep: &Brep, a: &Analysis, mesh: &Mesh, number: usize) -> Result<Hole, String> {
    let g = group_of(brep, a, number)?;
    if !g.is_hole() {
        return Err(tr!("fix.hole.not_round", n = number));
    }
    let r = g.radius;
    let disc = PI * r * r;
    let (lo, hi) = (
        add(g.centre, scale(g.axis, -g.depth / 2.0)),
        add(g.centre, scale(g.axis, g.depth / 2.0)),
    );
    // The faces next to the wall, and which end each lies at.
    let mut ends = [End::Open, End::Open];
    for e in &brep.edges {
        let [x, y] = match e.faces.as_slice() {
            [x, y] => [*x, *y],
            _ => continue,
        };
        let other = match (g.faces.contains(&x), g.faces.contains(&y)) {
            (true, false) => y,
            (false, true) => x,
            _ => continue,
        };
        let Some(f) = brep.faces.get(other) else {
            continue;
        };
        let kind = match f.kind.as_str() {
            "plane"
                if dot(f.normal, g.axis).abs() > 0.9999 && (f.area - disc).abs() < 0.08 * disc =>
            {
                End::Flat
            }
            "cone" if f.axis.is_some_and(|x| dot(x, g.axis).abs() > 0.9999) => End::Cone,
            _ => continue,
        };
        let k = usize::from(len(sub(e.mid, hi)) < len(sub(e.mid, lo)));
        ends[k] = kind;
    }
    let (top, bottom, end) = match ends {
        [End::Open, End::Open] => (hi, lo, End::Open),
        [closed, End::Open] => (hi, lo, closed),
        [End::Open, closed] => (lo, hi, closed),
        _ => return Err(tr!("fix.hole.closed", n = number)),
    };
    let axis = unit(sub(bottom, top));
    let below = (end == End::Flat)
        .then(|| {
            mesh.hit(add(bottom, scale(axis, 1e-3)), axis)
                .map(|(t, _)| t + 1e-3)
        })
        .flatten();
    Ok(Hole {
        number,
        d: 2.0 * r,
        axis,
        top,
        bottom,
        depth: g.depth,
        end,
        below,
        wall: wall_points(brep, &g, r),
    })
}

/// A small inside radius to grow (MACH-SMALL-RADIUS): its round faces, a point on each, the
/// radius now and the tool radius it grows to, and the material that adds.
#[derive(Debug, Clone, Serialize)]
pub struct Round {
    pub number: usize,
    pub radius: f64,
    pub new_radius: f64,
    pub faces: Vec<usize>,
    pub points: Vec<V>,
    pub at: V,
    /// Material the finding's own arcs gain, mm^3.
    pub added: f64,
    /// Material every arc of this radius in the part would gain (one Fillet feature may round
    /// more edges than this finding's), mm^3.
    pub added_most: f64,
}

fn arc_gain(g: &CylGroup, r: f64, new_r: f64) -> f64 {
    let corner = (PI - g.angle).clamp(0.01, PI - 0.01);
    g.depth * (crate::fix::fillet_area(new_r, corner) - crate::fix::fillet_area(r, corner))
}

pub fn round(brep: &Brep, a: &Analysis, number: usize, s: &Settings) -> Result<Round, String> {
    finding(a, number, &[SMALL_RADIUS])?;
    let mark = a.marks.get(number - 1).ok_or_else(|| tr!("fix.no_mark"))?;
    let all = cyl::groups(brep);
    let mine: Vec<&CylGroup> = all
        .iter()
        .filter(|g| !g.is_hole() && g.faces.iter().any(|f| mark.faces.contains(f)))
        .collect();
    let first = mine
        .first()
        .ok_or_else(|| tr!("fix.no_round", n = number))?;
    let (r, new_r) = (first.radius, s.tool_min_radius);
    if new_r <= r {
        return Err(tr!(
            "fix.radius.not_small",
            n = number,
            r = f2(r),
            tool = new_r
        ));
    }
    let same: Vec<&CylGroup> = all
        .iter()
        .filter(|g| !g.is_hole() && (g.radius - r).abs() < 1e-3)
        .collect();
    Ok(Round {
        number,
        radius: r,
        new_radius: new_r,
        faces: mine.iter().flat_map(|g| g.faces.clone()).collect(),
        points: mine.iter().flat_map(|g| wall_points(brep, g, r)).collect(),
        at: mark.at,
        added: mine.iter().map(|g| arc_gain(g, r, new_r)).sum(),
        added_most: same.iter().map(|g| arc_gain(g, r, new_r)).sum(),
    })
}

#[path = "holefix_plan.rs"]
mod planning;
pub use planning::{Edit, plan, round_edit};

#[path = "holefix_check.rs"]
mod check;
pub use check::{Offer, accept, offers};

#[cfg(test)]
#[path = "holefix_tests.rs"]
mod tests;
