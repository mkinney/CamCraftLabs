//! The rounded edges of a round rubber part (CamCraftLabs#619, RUBBER-PARTING-EDGE): the torus
//! faces about an axis along the pull. The reader gives a torus no axis and no radius, so both come
//! from its mesh: the axis from the circle of its points on the parting plane, then the radius and
//! the span of the round from the circle that its points make in radius and height.
//! Provenance: our own geometry on the B-rep of machinability's reader; the circle is the
//! textbook least-squares fit.

use crate::topo::middle;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};

/// The points may lie this far off the fitted circle on average, as a share of its radius: a mesh
/// may have points on its chords.
const FIT: f64 = 0.1;
/// Two faces are parts of one round when their circles agree within this (mm).
const SAME: f64 = 0.05;

/// One convex round about the pull that has points on the parting plane.
pub struct Ring {
    pub faces: Vec<usize>,
    pub radius: f64,
    /// How far the round turns, in degrees: 90 on a square edge, 360 for a whole O-ring.
    pub span: f64,
    /// The middle of one face's points on the parting plane.
    pub at: V,
}

/// The circle of `points`: its centre and radius, or None when they are on a line or not on a
/// circle. Points on the chords of the mesh lie off it: up to half of the points, the farthest
/// first, are left out until the others agree within 1e-3 mm.
fn circle(points: &[[f64; 2]]) -> Option<([f64; 2], f64)> {
    let (mut c, mut r) = fit(points)?;
    let mut kept = points.to_vec();
    let batch = (points.len() / 32).max(1);
    loop {
        let off = |p: &[f64; 2]| ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs();
        kept.sort_by(|a, b| off(a).total_cmp(&off(b)));
        if kept.last().is_none_or(|p| off(p) < 1e-3) {
            return Some((c, r));
        }
        kept.truncate(kept.len() - batch);
        if 2 * kept.len() < points.len() {
            return fit(points);
        }
        (c, r) = fit(&kept)?;
    }
}

/// The least-squares circle of `points`.
fn fit(points: &[[f64; 2]]) -> Option<([f64; 2], f64)> {
    let n = points.len() as f64;
    let mean = |k: usize| points.iter().map(|p| p[k]).sum::<f64>() / n;
    let m = [mean(0), mean(1)];
    let (mut xx, mut xy, mut yy, mut xs, mut ys) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in points {
        let (x, y) = (p[0] - m[0], p[1] - m[1]);
        let s = x * x + y * y;
        xx += x * x;
        xy += x * y;
        yy += y * y;
        xs += x * s;
        ys += y * s;
    }
    let all = xx + yy;
    let det = xx * yy - xy * xy;
    if points.len() < 3 || det <= 1e-9 * all * all {
        return None;
    }
    let (a, b) = (
        (xs * yy - ys * xy) / (2.0 * det),
        (ys * xx - xs * xy) / (2.0 * det),
    );
    let (c, r) = ([m[0] + a, m[1] + b], (a * a + b * b + all / n).sqrt());
    let off = points
        .iter()
        .map(|p| ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs())
        .sum::<f64>()
        / n;
    (r.is_finite() && off <= FIT * r).then_some((c, r))
}

/// One torus face as a round about the pull.
struct Part {
    face: usize,
    /// Where the axis of the part crosses a plane across the pull.
    axis: [f64; 2],
    /// The centre of the round, in radius and height.
    centre: [f64; 2],
    radius: f64,
    /// The directions of its points from that centre, in degrees.
    angles: Vec<f64>,
    at: V,
}

/// `f` as a convex round about the pull, with the points `on` of it on the parting plane.
fn part(f: &Face, pull: V, on: &[V]) -> Option<Part> {
    let other = if pull[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(pull, other));
    let w = cross(pull, u);
    let flat: Vec<[f64; 2]> = on.iter().map(|p| [dot(*p, u), dot(*p, w)]).collect();
    let (axis, _) = circle(&flat)?;
    let o = add(scale(u, axis[0]), scale(w, axis[1]));
    // The distance of a point from the axis, as a vector and its length, and its height.
    let section = |p: V| {
        let d = sub(p, o);
        let h = dot(d, pull);
        let out = sub(d, scale(pull, h));
        (out, len(out), h)
    };
    let points: Vec<[f64; 2]> = f
        .vertices
        .iter()
        .map(|v| {
            let (_, r, h) = section(*v);
            [r, h]
        })
        .collect();
    let (centre, radius) = circle(&points)?;
    // Convex: the mesh looks away from the centre of the round.
    let mut away = 0.0;
    for t in &f.triangles {
        let (a, b, c) = (
            *f.vertices.get(t[0])?,
            *f.vertices.get(t[1])?,
            *f.vertices.get(t[2])?,
        );
        let (out, r, h) = section(middle(&[a, b, c]));
        let from = add(scale(unit(out), r - centre[0]), scale(pull, h - centre[1]));
        away += dot(cross(sub(b, a), sub(c, a)), from);
    }
    let angles = points
        .iter()
        .map(|p| (p[1] - centre[1]).atan2(p[0] - centre[0]).to_degrees())
        .collect();
    (away > 0.0).then_some(Part {
        face: f.id,
        axis,
        centre,
        radius,
        angles,
        at: middle(on),
    })
}

/// The turn in degrees that holds all `angles`: a whole turn less the widest gap between them.
fn span(mut angles: Vec<f64>) -> f64 {
    angles.sort_by(f64::total_cmp);
    let (Some(first), Some(last)) = (angles.first(), angles.last()) else {
        return 0.0;
    };
    let around = first + 360.0 - last;
    let gap = angles
        .windows(2)
        .map(|w| w[1] - w[0])
        .fold(around, f64::max);
    360.0 - gap
}

/// The convex torus rounds about `pull` with points on the parting plane (`on_plane` gives them).
/// The faces of one round (its halves about the axis, the quarters of an O-ring) are one.
pub fn rings(brep: &Brep, pull: V, on_plane: impl Fn(&Face) -> Vec<V>) -> Vec<Ring> {
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < SAME;
    let mut groups: Vec<Vec<Part>> = Vec::new();
    for f in brep.faces.iter().filter(|f| f.kind == "torus") {
        let Some(p) = part(f, pull, &on_plane(f)) else {
            continue;
        };
        let same = |q: &Part| {
            near(p.axis, q.axis) && near(p.centre, q.centre) && (p.radius - q.radius).abs() < SAME
        };
        match groups.iter().position(|g| g.iter().any(same)) {
            Some(k) => groups[k].push(p),
            None => groups.push(vec![p]),
        }
    }
    groups
        .iter()
        .filter_map(|g| {
            let first = g.first()?;
            Some(Ring {
                faces: g.iter().map(|p| p.face).collect(),
                radius: first.radius,
                span: span(g.iter().flat_map(|p| p.angles.clone()).collect()),
                at: first.at,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: V = [0.0, 0.0, 1.0];

    /// The part of a torus about Z (the circle of radius 10 at z = 0, tube radius 2) from angle
    /// `v0` to `v1` in degrees: 0 looks away from the axis, 90 looks up.
    fn tube(id: usize, v0: f64, v1: f64) -> Face {
        let (n, m) = (24, 6);
        let mut vertices = Vec::new();
        for j in 0..=m {
            let v = (v0 + (v1 - v0) * j as f64 / m as f64).to_radians();
            for i in 0..n {
                let t = (360.0 * i as f64 / n as f64).to_radians();
                let r = 10.0 + 2.0 * v.cos();
                vertices.push([r * t.cos(), r * t.sin(), 2.0 * v.sin()]);
            }
        }
        let mut triangles = Vec::new();
        for j in 0..m {
            for i in 0..n {
                let (a, b) = (j * n + i, j * n + (i + 1) % n);
                triangles.push([a, b, b + n]);
                triangles.push([a, b + n, a + n]);
            }
        }
        Face {
            tolerance: 0.0,
            id,
            kind: "torus".into(),
            area: 1.0,
            normal: UP,
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices,
            triangles,
        }
    }

    fn rings_at(faces: Vec<Face>, height: f64) -> Vec<Ring> {
        let brep = Brep {
            volume: 1.0,
            faces,
            edges: Vec::new(),
        };
        rings(&brep, UP, |f| {
            let on = |v: &&V| (v[2] - height).abs() < 1e-4;
            f.vertices.iter().filter(on).copied().collect()
        })
    }

    #[test]
    fn the_mesh_gives_the_radius_and_the_span_of_a_round() {
        let got = rings_at(vec![tube(0, -90.0, 0.0)], -2.0);
        assert_eq!(got.len(), 1);
        assert!((got[0].radius - 2.0).abs() < 1e-6, "{}", got[0].radius);
        assert!((got[0].span - 90.0).abs() < 1e-6, "{}", got[0].span);
        // Off the parting plane, and turned inside out (a fillet): no round.
        assert!(rings_at(vec![tube(0, -90.0, 0.0)], -3.0).is_empty());
        let mut fillet = tube(0, -90.0, 0.0);
        for t in &mut fillet.triangles {
            t.swap(1, 2);
        }
        assert!(rings_at(vec![fillet], -2.0).is_empty());
    }

    #[test]
    fn the_quarters_of_an_o_ring_are_one_round_and_not_an_edge() {
        // Parted at its middle, as an O-ring is: each quarter has points on the parting plane.
        let quarters = (0..4)
            .map(|k| tube(k, 90.0 * k as f64, 90.0 * (k + 1) as f64))
            .collect();
        let got = rings_at(quarters, 0.0);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].faces, [0, 1, 2, 3]);
        assert!(got[0].span > 300.0, "{}", got[0].span);
    }
}
