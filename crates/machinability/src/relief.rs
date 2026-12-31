//! Corner relief for MACH-SHARP-CORNER (CamCraftLabs#1285; a "dogbone", "Mickey Mouse ears"): a
//! round cut at a sharp inside corner that goes past it, so that a square part fits where a round
//! corner would hold it off. The round goes through the corner point, as deep as the pocket:
//! - diagonal: its centre lies on the line that halves the corner, so it takes the least out of
//!   both walls;
//! - to one side: its centre lies in one wall and it only touches the other one, which stays whole.
//!
//! Each round is one `solid.cylinder` cut. Where it cannot go is in relief_room.rs, the check
//! after it in relief_check.rs.
//! Provenance: our own plane geometry, from "the round has to go through the corner point"; the
//! radius factor is that of the round (fix.rs), the wall limits are those of MACH-THIN-WALL.

use crate::analysis::Analysis;
use crate::bodies::{self, Bodies};
use crate::brep::{Brep, Edge, edge_len};
use crate::cornerwall;
use crate::fix::{self, Pick, RADIUS_FACTOR, SHARP_CORNER, Target};
use crate::geom::{Mesh, V, add, dot, scale, sub, unit};
use crate::settings::Settings;
use crate::text::{f1, f2, t, tr};
use serde::Serialize;
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, PI};

#[path = "relief_fits.rs"]
mod fits;
#[path = "relief_options.rs"]
mod options;
#[path = "relief_room.rs"]
mod room;
pub use fits::has_room;
pub use options::{Options, ROUND, Shape, Wall};

/// One relief: the corner, and the cylinder that cuts it.
#[derive(Debug, Clone, Serialize)]
pub struct Relief {
    /// The finding's number, from 1.
    pub number: usize,
    /// The middle of the corner edge.
    pub at: V,
    pub shape: Shape,
    /// The two walls. To one side: the round lies in the first, and the second stays whole.
    pub walls: [usize; 2],
    pub radius: f64,
    /// The depth of the corner, mm.
    pub depth: f64,
    /// The cylinder: the centre of its lower end, its direction (towards the tool) and height.
    pub base: V,
    pub axis: V,
    pub height: f64,
    /// Material it takes away, mm^3.
    pub removed: f64,
    /// The body of the corner (bodies.rs).
    #[serde(skip)]
    pub body: usize,
}

/// A chosen corner that is left as it is, and why.
#[derive(Debug, Clone, Serialize)]
pub struct Left {
    pub number: usize,
    pub at: V,
    pub why: String,
}

/// The reliefs of the chosen corners, and the corners that cannot have one.
#[derive(Debug, Clone)]
pub struct Plan {
    pub reliefs: Vec<Relief>,
    pub left: Vec<Left>,
}

/// The radius of a relief `depth` mm deep, as the round's factor times the radius of the smallest
/// cutter that reaches the depth: the smallest tool of the settings or, where that one is too
/// short, the smallest common cutter that is long enough (slotfix.rs).
pub fn radius_for(depth: f64, s: &Settings) -> Option<f64> {
    let d = 2.0 * s.tool_min_radius;
    let d = if depth <= s.max_depth_ratio * d + 1e-6 {
        d
    } else {
        crate::slotfix::cutter_for(d, depth, s.max_depth_ratio)?.d
    };
    Some(RADIUS_FACTOR * d / 2.0)
}

/// The part of the wall beside a corner of `angle` that a relief of radius `r` takes, mm: the
/// chord of a circle through the corner point.
fn chord(shape: Shape, r: f64, angle: f64) -> f64 {
    match shape {
        Shape::Diagonal => 2.0 * r * (angle / 2.0).cos(),
        Shape::Side => 2.0 * r * angle.sin(),
    }
}

/// The area a relief of radius `r` cuts out of the walls of a corner of `angle`: the circle less
/// its part inside the corner. In polar coordinates round the corner point, which lies on the
/// circle, that part is the integral of 2 r^2 cos^2; at 90 degrees the cut is r^2 (pi/2 - 1) on
/// the diagonal and pi r^2 / 2 to one side.
pub fn cut_area(shape: Shape, r: f64, angle: f64) -> f64 {
    let inside = match shape {
        Shape::Diagonal => angle + angle.sin(),
        Shape::Side => angle - (2.0 * angle).sin() / 2.0,
    };
    r * r * (PI - inside)
}

/// The two walls of a relief to one side: the one it lies in first.
fn side_walls(brep: &Brep, e: &Edge, target: &Target, wall: Wall) -> Result<[usize; 2], String> {
    let [a, b] = [target.faces[0], target.faces[1]];
    let width = |f: usize| cornerwall::across(brep, e, f).map_or(f64::MAX, |x| x.width);
    // Of two equal walls the short one is the one that looks less along X, so that all the corners
    // of a square pocket are cut into the same two walls.
    let along_x = |f: usize| brep.faces.get(f).map_or(0.0, |x| x.normal[0].abs());
    let (dw, dx) = (width(a) - width(b), along_x(a) - along_x(b));
    let b_is_short = dw > 1e-6 || (dw.abs() <= 1e-6 && dx > 1e-6);
    let first = match wall {
        Wall::Face(f) if f == a || f == b => f,
        Wall::Face(f) => {
            return Err(tr!("fix.relief.wall", n = target.number, face = f));
        }
        Wall::Short if b_is_short => b,
        Wall::Long if !b_is_short => b,
        Wall::Short | Wall::Long => a,
    };
    Ok([first, if first == a { b } else { a }])
}

/// The relief of one corner of the body `mesh`, or why it cannot have one.
fn one(
    brep: &Brep,
    mesh: &Mesh,
    e: &Edge,
    target: &Target,
    o: &Options,
    s: &Settings,
) -> Result<Relief, String> {
    let n = target.number;
    if target.round.is_some() {
        return Err(tr!("relief.round_wall", n = n));
    }
    if (target.angle - FRAC_PI_2).abs() > crate::chamferfix::SQUARE_TOL {
        return Err(tr!(
            "fix.relief.angle",
            n = n,
            deg = f1(target.angle.to_degrees())
        ));
    }
    if let Some(face) = sealing(brep, e, s) {
        return Err(tr!("fix.relief.seal", n = n, face = face));
    }
    let depth = edge_len(e);
    let r = match o.radius {
        Some(r) => r,
        None => radius_for(depth, s).ok_or_else(|| {
            tr!(
                "fix.widen.no_cutter",
                n = n,
                depth = f2(depth),
                ratio = s.max_depth_ratio
            )
        })?,
    };
    let walls = match o.shape {
        Shape::Diagonal => [target.faces[0], target.faces[1]],
        Shape::Side => side_walls(brep, e, target, o.wall)?,
    };
    let normal = |f: usize| brep.faces.get(f).map_or([0.0; 3], |x| x.normal);
    let normals = [normal(walls[0]), normal(walls[1])];
    // The centre, seen from the corner point.
    let off = match o.shape {
        Shape::Diagonal => scale(unit(add(normals[0], normals[1])), r),
        Shape::Side => scale(normals[1], r),
    };
    let cut = walls.iter().take(match o.shape {
        Shape::Diagonal => 2,
        Shape::Side => 1,
    });
    let need = chord(o.shape, r, target.angle);
    for &f in cut {
        let Some(wall) = cornerwall::across(brep, e, f) else {
            continue;
        };
        if need > wall.width - room::land(s) + 1e-6 {
            return Err(room::narrow(n, f, wall.width, r, need, room::land(s)));
        }
    }
    let span = room::Corner {
        number: n,
        edge: e,
        normals,
        off,
        radius: r,
        depth,
    }
    .room(mesh, s)?;
    Ok(Relief {
        number: n,
        at: target.at,
        shape: o.shape,
        walls,
        radius: r,
        depth,
        base: add(span.base, off),
        axis: span.axis,
        height: span.height,
        removed: depth * cut_area(o.shape, r, target.angle),
        body: 0,
    })
}

/// A sealing face of the settings that the corner edge lies on or ends at.
fn sealing(brep: &Brep, e: &Edge, s: &Settings) -> Option<usize> {
    if s.seal_faces.is_empty() {
        return None;
    }
    let ends = |g: &Edge| {
        [g.a, g.b].iter().any(|p| {
            [e.a, e.b]
                .iter()
                .any(|q| crate::geom::len(sub(*p, *q)) < 1e-3)
        })
    };
    brep.edges
        .iter()
        .filter(|g| ends(g))
        .flat_map(|g| g.faces.iter().copied())
        .find(|f| s.seal_faces.contains(f))
}

/// Plans the reliefs of the corners that `pick` takes. The corners that cannot have one are left,
/// each with its reason; an error means that the pick itself does not read.
pub fn plan(
    brep: &Brep,
    a: &Analysis,
    pick: &Pick,
    o: &Options,
    s: &Settings,
) -> Result<Plan, String> {
    let targets = fix::targets(brep, a, SHARP_CORNER, pick)?;
    plan_targets(brep, &targets, o, s)
}

/// [`plan`] for corners that are already found.
pub fn plan_targets(
    brep: &Brep,
    targets: &[Target],
    o: &Options,
    s: &Settings,
) -> Result<Plan, String> {
    fits::known_seals(brep, s)?;
    let mut plan = plan_alone(brep, targets, o, s)?;
    let blocked = room::together(brep, &plan.reliefs, &limits(s)?);
    plan.reliefs
        .retain(|r| !blocked.iter().any(|b| b.number == r.number));
    plan.left.extend(blocked);
    plan.left.sort_by_key(|l| l.number);
    Ok(plan)
}

/// The limits of the check itself (analysis.rs): the material's own thinnest wall.
fn limits(s: &Settings) -> Result<Settings, String> {
    let (_, material) = crate::material::lookup(&s.material)?;
    Ok(crate::material::apply(s, &material))
}

/// The relief of each corner as if it were the only one.
pub fn plan_alone(
    brep: &Brep,
    targets: &[Target],
    o: &Options,
    s: &Settings,
) -> Result<Plan, String> {
    let s = &limits(s)?;
    let all = bodies::bodies(brep);
    let mut meshes: Vec<Option<Mesh>> = (0..all.count).map(|_| None).collect();
    let (mut reliefs, mut left) = (Vec::new(), Vec::new());
    for target in targets {
        let edge = cornerwall::edge_at(brep, &target.faces, target.at);
        let body = target.faces.first().and_then(|f| all.of.get(*f));
        let (Some(e), Some(&body)) = (edge.and_then(|i| brep.edges.get(i)), body) else {
            return Err(tr!("fix.no_edge", n = target.number));
        };
        let mesh = meshes[body].get_or_insert_with(|| mesh_of(brep, &all, body));
        match one(brep, mesh, e, target, o, s) {
            Ok(r) => reliefs.push(Relief { body, ..r }),
            Err(why) => left.push(Left {
                number: target.number,
                at: target.at,
                why,
            }),
        }
    }
    Ok(Plan { reliefs, left })
}

fn mesh_of(brep: &Brep, all: &Bodies, k: usize) -> Mesh {
    if all.count == 1 {
        Mesh::from_brep(brep)
    } else {
        Mesh::from_brep(&bodies::part(brep, all, k).0)
    }
}

/// The unit that the lengths of a command carry.
const MM: &str = "mm";

/// The `solid.cylinder` command of a relief. SolidCraft reads a plain radius or height in the
/// design's own unit (inches in an inch design) and the points in mm, so the lengths carry their
/// unit. `target`: the body to cut, when the design has several.
pub fn command(r: &Relief, target: Option<&str>) -> Value {
    let mut params = json!({
        "radius": format!("{}{MM}", r.radius), "height": format!("{}{MM}", r.height),
        "base": r.base, "axis": r.axis, "operation": "cut"
    });
    if let Some(body) = target {
        params["targets"] = json!([body]);
    }
    json!({"command": "solid.cylinder", "params": params})
}

/// The commands that cut `reliefs`. `measured` is SolidCraft's measurement of a design with several
/// bodies (bodies.rs): each cut then names its body, so that a key in the pocket stays whole.
pub fn commands(
    brep: &Brep,
    reliefs: &[Relief],
    measured: Option<&Value>,
) -> Result<Vec<Value>, String> {
    let all = bodies::bodies(brep);
    let mut names: Vec<Option<String>> = vec![None; all.count];
    if let Some(m) = measured {
        for (k, name) in names.iter_mut().enumerate() {
            *name = bodies::name(m, &bodies::part(brep, &all, k).0);
        }
    }
    reliefs
        .iter()
        .map(|r| {
            let name = names.get(r.body).and_then(Option::as_deref);
            if measured.is_some() && name.is_none() {
                return Err(tr!("fix.relief.no_body", n = r.number));
            }
            Ok(command(r, name))
        })
        .collect()
}

/// The radius of the reliefs for a message, or the smallest and the largest one.
pub fn radii(reliefs: &[Relief]) -> String {
    let (lo, hi) = reliefs.iter().fold((f64::MAX, 0.0_f64), |(lo, hi), r| {
        (lo.min(r.radius), hi.max(r.radius))
    });
    if hi - lo < 5e-3 {
        f2(hi)
    } else {
        format!("{}-{}", f2(lo.min(hi)), f2(hi))
    }
}

/// What a relief does and what it costs, in words.
pub fn words(r: &Relief) -> String {
    let what = match r.shape {
        Shape::Diagonal => tr!("fix.relief.diagonal", r = f2(r.radius), depth = f1(r.depth)),
        Shape::Side => tr!(
            "fix.relief.side",
            r = f2(r.radius),
            depth = f1(r.depth),
            wall = r.walls[0],
            whole = r.walls[1]
        ),
    };
    format!("{what}{}", cost())
}

/// The end of [`words`]: what every relief is good for and what it costs.
pub fn cost() -> String {
    format!("; {}", t("fix.relief.cost"))
}

/// The material that `reliefs` take away, mm^3.
pub fn removed(reliefs: &[Relief]) -> f64 {
    reliefs.iter().map(|r| r.removed).sum()
}

/// The point of the corner that a relief's circle goes through, at the lower end.
pub fn corner_point(brep: &Brep, r: &Relief) -> Option<V> {
    let e = brep.edges.get(cornerwall::edge_at(brep, &r.walls, r.at)?)?;
    let low = |p: V| dot(p, r.axis);
    Some(if low(e.a) < low(e.b) { e.a } else { e.b })
}

#[path = "relief_check.rs"]
mod check;
pub use check::{accept, text};

#[cfg(test)]
#[path = "relief_tests.rs"]
mod tests;
