//! A bore that is open at a side of the part is a notch and no hole (MACH-HOLE-EDGE, CamCraftLabs#612).
//! Provenance: our own geometry (the wall of the bore against the plane of the side).

use crate::brep::Brep;
use crate::cyl::CylGroup;
use crate::geom::{V, cross, dot, len, sub};
use crate::hole_side::PARALLEL;

/// A face that borders the cut of the cylinder within this many radii counts as touching it. It is
/// wide on purpose: the opening of a shallow cut moves a lot with a small error of the radius or
/// the centre. It only picks the faces to look at; `wall_is_open` decides.
const BORDER: f64 = 0.05;
/// Two faces of one hole wall that meet within this angle (radians) make a seam, not an opening.
const SEAM: f64 = 1e-4;

/// True when the hole is open at a side: a side face parallel to the axis, along the depth of the
/// hole, has its plane through the cylinder (the axis is less than one radius from it), and the
/// hole has no wall there. Such a group is a notch, not a hole: it has no web to measure, to a
/// face or to a neighbour. A closed hole just past the end of such a face keeps its findings.
pub(crate) fn breaks_out(brep: &Brep, g: &CylGroup) -> bool {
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
