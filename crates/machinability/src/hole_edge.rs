//! Thin webs beside holes (MACH-HOLE-EDGE, CamCraftLabs#612): the material between a hole and a
//! flat side face of the part, and between two holes with parallel axes, over their common depth.
//! Provenance: our own geometry (axis-to-plane and axis-to-axis distances, rays to confirm the
//! side face); the limits are `min_wall` and the 1.5 x D edge distance of rules.json.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use findings::Severity;

/// A side face is parallel to the hole axis within this (sine of the angle).
const PARALLEL: f64 = 0.02;
/// Hole centre closer to a side face than this many diameters: a note.
const EDGE_RATIO: f64 = 1.5;
/// Depth levels at which a ray confirms that the side face is the first one beside the hole.
const LEVELS: [f64; 5] = [0.1, 0.3, 0.5, 0.7, 0.9];
/// A face that borders the cut of the cylinder within this many radii counts as touching it. It is
/// wide on purpose: the opening of a shallow cut moves a lot with a small error of the radius or
/// the centre. It only picks the faces to look at; `wall_is_open` decides.
const BORDER: f64 = 0.05;
/// Two faces of one hole wall that meet within this angle (radians) make a seam, not an opening.
const SEAM: f64 = 1e-4;
/// The ray starts this far into the material from the hole wall.
const START: f64 = 1e-3;

/// The thinnest web of one hole to a side face: the web, the axis-to-face distance, the face.
#[derive(Debug, Clone, Copy)]
struct Side {
    web: f64,
    centre: f64,
    face: usize,
}

/// The findings: one for each hole with a side face too near, one for each pair of holes with a
/// web under `min_wall`. Holes whose faces are in `skip` (the tubes of MACH-THIN-CYL-WALL) are
/// left out.
pub fn check(rules: &Rules, brep: &Brep, mesh: &Mesh, s: &Settings, skip: &[usize]) -> Vec<Hit> {
    let holes: Vec<CylGroup> = cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole() && g.radius > 0.0 && g.depth > 0.0)
        .filter(|g| !g.faces.iter().any(|f| skip.contains(f)))
        .filter(|g| !breaks_out(brep, g))
        .collect();
    let mut out = Vec::new();
    for g in &holes {
        if let Some(side) = nearest_side(brep, mesh, g, s) {
            out.push(side_hit(rules, g, side, s));
        }
    }
    for (i, a) in holes.iter().enumerate() {
        for b in holes.iter().skip(i + 1) {
            if let Some(web) = web_between(a, b)
                && web < s.min_wall - 1e-6
            {
                out.push(pair_hit(rules, a, b, web, s));
            }
        }
    }
    out
}

/// True when the hole is open at a side: a side face parallel to the axis, along the depth of the
/// hole, has its plane through the cylinder (the axis is less than one radius from it), and the
/// hole has no wall there. Such a group is a notch, not a hole: it has no web to measure, to a
/// face or to a neighbour. A closed hole just past the end of such a face keeps its findings.
fn breaks_out(brep: &Brep, g: &CylGroup) -> bool {
    let ta = dot(g.centre, g.axis);
    let (lo, hi) = (ta - g.depth / 2.0, ta + g.depth / 2.0);
    brep.faces.iter().filter(|f| f.kind == "plane").any(|f| {
        let n = f.normal;
        if (len(n) - 1.0).abs() > 1e-3 || dot(n, g.axis).abs() > PARALLEL {
            return false;
        }
        let Some(p) = f.vertices.first().copied().or(f.origin) else {
            return false;
        };
        let centre = dot(sub(p, g.centre), n);
        if centre > g.radius + 1e-6 || centre <= -g.radius {
            return false;
        }
        // The cylinder cuts the face plane in a rectangle (sideways along n x axis, and along
        // the depth). The bounded face must touch that rectangle: separate bounding intervals
        // are not enough, a slanted face can lie in the plane and still miss it.
        let tangent = cross(n, g.axis);
        let tc = dot(g.centre, tangent);
        let half = (g.radius * g.radius - centre * centre).max(0.0).sqrt();
        // A real side face has an opening that is exactly this rectangle, so its triangles only
        // border it. Widen it sideways (see BORDER); the depth ends stay exact.
        let side = BORDER * g.radius + 1e-3;
        let rect = [tc - half - side, tc + half + side, lo + 1e-6, hi - 1e-6];
        let pts: Vec<[f64; 2]> = f
            .vertices
            .iter()
            .map(|v| [dot(*v, tangent), dot(*v, g.axis)])
            .collect();
        let touches = if f.triangles.is_empty() {
            rect_overlaps_box(&pts, rect)
        } else {
            f.triangles
                .iter()
                .any(|t| match (pts.get(t[0]), pts.get(t[1]), pts.get(t[2])) {
                    (Some(a), Some(b), Some(c)) => triangle_hits_rect([*a, *b, *c], rect),
                    _ => false,
                })
        };
        let (f0, f1) = pts
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        touches && wall_is_open(brep, g, n, lo.max(f0), hi.min(f1))
    })
}

/// True when the hole has no wall in the direction `n` from its axis, over more than half of the
/// depth `lo` to `hi`. The wall is read from the triangles of the hole's own cylinder faces, in
/// (angle, depth) coordinates. Without triangles nothing shows an opening: the hole is closed.
fn wall_is_open(brep: &Brep, g: &CylGroup, n: V, lo: f64, hi: f64) -> bool {
    let side = cross(g.axis, n);
    let mut known = false;
    // The depth ranges where a triangle of the wall crosses the direction `n` (angle 0).
    let mut wall: Vec<(f64, f64)> = Vec::new();
    for f in brep.faces.iter().filter(|f| g.faces.contains(&f.id)) {
        let pts: Vec<[f64; 2]> = f
            .vertices
            .iter()
            .map(|v| {
                let d = sub(*v, g.centre);
                [dot(d, side).atan2(dot(d, n)), dot(*v, g.axis)]
            })
            .collect();
        for t in &f.triangles {
            if let (Some(a), Some(b), Some(c)) = (pts.get(t[0]), pts.get(t[1]), pts.get(t[2])) {
                known = true;
                wall.extend(depth_at_zero([*a, *b, *c]));
            }
        }
    }
    if !known || hi <= lo {
        return false;
    }
    wall.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut covered, mut at) = (0.0, lo);
    for (a, b) in wall {
        let (a, b) = (a.max(at), b.min(hi));
        if b > a {
            covered += b - a;
            at = b;
        }
    }
    covered < 0.5 * (hi - lo)
}

/// The depth range of a wall triangle, given as (angle, depth) points, on the line angle = 0.
fn depth_at_zero(t: [[f64; 2]; 3]) -> Option<(f64, f64)> {
    use std::f64::consts::{PI, TAU};
    // A triangle spans less than half a turn: bring its angles next to the first one.
    let near = |a: f64| a - TAU * ((a - t[0][0] + PI) / TAU).floor();
    let p = t.map(|q| [near(q[0]), q[1]]);
    let mut on_line: Vec<f64> = Vec::new();
    for i in 0..3 {
        let (a, b) = (p[i], p[(i + 1) % 3]);
        if a[0].abs() <= SEAM {
            on_line.push(a[1]);
        }
        if a[0] * b[0] < 0.0 {
            on_line.push(a[1] + (b[1] - a[1]) * a[0] / (a[0] - b[0]));
        }
    }
    let lo = on_line.iter().copied().fold(f64::MAX, f64::min);
    let hi = on_line.iter().copied().fold(f64::MIN, f64::max);
    (hi > lo).then_some((lo, hi))
}

/// No triangles known: the bounding box of the points against the rectangle.
fn rect_overlaps_box(pts: &[[f64; 2]], r: [f64; 4]) -> bool {
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    x0 < r[1] && x1 > r[0] && y0 < r[3] && y1 > r[2]
}

/// Separating-axis test of a triangle against the rectangle `[x0, x1, y0, y1]` (2D).
fn triangle_hits_rect(t: [[f64; 2]; 3], r: [f64; 4]) -> bool {
    let range = |f: &dyn Fn(&[f64; 2]) -> f64| {
        t.iter()
            .map(f)
            .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    let (tx0, tx1) = range(&|p| p[0]);
    let (ty0, ty1) = range(&|p| p[1]);
    if tx1 <= r[0] || tx0 >= r[1] || ty1 <= r[2] || ty0 >= r[3] {
        return false;
    }
    let corners = [[r[0], r[2]], [r[1], r[2]], [r[1], r[3]], [r[0], r[3]]];
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        let axis = [-(b[1] - a[1]), b[0] - a[0]];
        let proj = |p: &[f64; 2]| p[0] * axis[0] + p[1] * axis[1];
        let (t0, t1) = range(&proj);
        let (c0, c1) = corners
            .iter()
            .map(proj)
            .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
        if t1 <= c0 || t0 >= c1 {
            return false;
        }
    }
    true
}

/// The side face with the thinnest web that is worth a finding (web under `min_wall`, or the
/// centre under 1.5 x D from it), confirmed by a ray from the hole wall at some depth level.
fn nearest_side(brep: &Brep, mesh: &Mesh, g: &CylGroup, s: &Settings) -> Option<Side> {
    let d = 2.0 * g.radius;
    let mut best: Option<Side> = None;
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let n = f.normal;
        if (len(n) - 1.0).abs() > 1e-3 || dot(n, g.axis).abs() > PARALLEL {
            continue;
        }
        let Some(p) = f.vertices.first().copied().or(f.origin) else {
            continue;
        };
        let centre = dot(sub(p, g.centre), n);
        let web = centre - g.radius;
        // A face behind the axis, or one that the hole breaks through (open at the side).
        if web <= 1e-6 {
            continue;
        }
        if web >= s.min_wall - 1e-6 && centre >= EDGE_RATIO * d - 1e-6 {
            continue;
        }
        if best.is_some_and(|b| b.web <= web) || !first_beside(mesh, g, n, web, f.id) {
            continue;
        }
        best = Some(Side {
            web,
            centre,
            face: f.id,
        });
    }
    best
}

/// True when a ray from the hole wall along `n` meets face `face` first, at the web distance,
/// at one depth level at least: the face is beside the hole and no other face is between.
fn first_beside(mesh: &Mesh, g: &CylGroup, n: V, web: f64, face: usize) -> bool {
    LEVELS.iter().any(|k| {
        let along = (k - 0.5) * g.depth;
        let o = add(
            add(g.centre, scale(g.axis, along)),
            scale(n, g.radius + START),
        );
        mesh.hit(o, n).is_some_and(|(t, tri)| {
            mesh.tris.get(tri).is_some_and(|x| x.face == face) && (t + START - web).abs() < 1e-3
        })
    })
}

/// The web between two holes with parallel axes that share some depth; `None` for holes that
/// are not parallel, do not overlap along the axis, or meet (a counterbore, crossing holes).
fn web_between(a: &CylGroup, b: &CylGroup) -> Option<f64> {
    if dot(a.axis, b.axis).abs() < 1.0 - 1e-6 {
        return None;
    }
    let ta = dot(a.centre, a.axis);
    let tb = dot(b.centre, a.axis);
    let lo = (ta - a.depth / 2.0).max(tb - b.depth / 2.0);
    let hi = (ta + a.depth / 2.0).min(tb + b.depth / 2.0);
    if hi - lo <= 1e-6 {
        return None;
    }
    let v = sub(b.centre, a.centre);
    let apart = len(sub(v, scale(a.axis, dot(v, a.axis))));
    let web = apart - a.radius - b.radius;
    (web > 1e-6).then_some(web)
}

fn side_hit(rules: &Rules, g: &CylGroup, side: Side, s: &Settings) -> Hit {
    let d = 2.0 * g.radius;
    let thin = side.web < s.min_wall - 1e-6;
    let (severity, measure, limit) = if thin {
        (
            Severity::Costly,
            format!("web {:.2} mm", side.web),
            format!("{} mm or more", s.min_wall),
        )
    } else {
        (
            Severity::Note,
            format!(
                "centre {:.2} mm from the side ({:.2} x D)",
                side.centre,
                side.centre / d
            ),
            format!("{EDGE_RATIO} x D = {:.1} mm or more", EDGE_RATIO * d),
        )
    };
    let extra = if thin {
        String::new()
    } else {
        "If a screw or pin carries load here, the edge can tear: the 1.5 x D edge distance is a strength rule for joints, not a cutting rule. A bearing or clearance bore may be fine.".to_string()
    };
    let faces: Vec<usize> = g.faces.iter().copied().chain([side.face]).collect();
    hit(
        rules,
        HitSpec {
            rule: "MACH-HOLE-EDGE",
            severity: Some(severity),
            what: format!(
                "hole D{d:.1} at {} leaves a web of {:.2} mm to side face {}",
                p3(g.centre),
                side.web,
                side.face
            ),
            detail: format!("faces {faces:?} near {}", p3(g.centre)),
            measure: Some((measure, limit)),
            extra,
            faces,
            at: g.centre,
        },
    )
}

fn pair_hit(rules: &Rules, a: &CylGroup, b: &CylGroup, web: f64, s: &Settings) -> Hit {
    let faces: Vec<usize> = a.faces.iter().chain(b.faces.iter()).copied().collect();
    let at = scale(add(a.centre, b.centre), 0.5);
    hit(
        rules,
        HitSpec {
            rule: "MACH-HOLE-EDGE",
            severity: Some(Severity::Costly),
            what: format!(
                "holes D{:.1} at {} and D{:.1} at {} leave a web of {web:.2} mm between them",
                2.0 * a.radius,
                p3(a.centre),
                2.0 * b.radius,
                p3(b.centre)
            ),
            detail: format!("faces {faces:?} near {}", p3(at)),
            measure: Some((
                format!("web {web:.2} mm"),
                format!("{} mm or more", s.min_wall),
            )),
            extra: String::new(),
            faces,
            at,
        },
    )
}

#[cfg(test)]
#[path = "hole_edge_tests.rs"]
mod tests;
