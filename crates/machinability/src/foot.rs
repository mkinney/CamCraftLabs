//! The flat face that the part stands on (CamCraftLabs#1084): its width, and whether the part stays
//! over it. The round edges of the face are measured as arcs, not as the chords of the mesh: a
//! chord lies up to 0.05 mm inside the arc, and points of the part above it then seem to stand out.
//! Provenance: our own geometry; a chord and the next point of the same edge give the circle (the
//! circle through three points).

use crate::brep::{Brep, Face};
use crate::geom::{V, add, cross, dot, len, scale, sub};
use crate::sizes::{hull, turn};
use std::collections::HashMap;

/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// A chord over more than this half angle (30 degrees, as its cosine) is a side, not an arc.
const COARSE: f64 = 0.866;

type P = [f64; 2];

/// The arc over one edge of the outline.
struct Arc {
    centre: P,
    radius: f64,
    /// The direction out of the face, square to the chord.
    out: P,
    /// The cosine of half the angle of the arc.
    half: f64,
}

/// The convex outline of a flat face, seen along `u` and `v`.
pub struct Foot {
    hull: Vec<P>,
    /// The arc over each edge of `hull`; None for a straight edge.
    arcs: Vec<Option<Arc>>,
}

impl Foot {
    pub fn of(brep: &Brep, face: &Face, u: V, v: V) -> Foot {
        let hull = hull(face.vertices.iter(), u, v);
        let round = round_edges(brep, face, u, v);
        let arcs = hull
            .windows(2)
            .map(|e| arc(e[0], e[1], round.get(&key(e[0]))?, round.get(&key(e[1]))?))
            .collect();
        Foot { hull, arcs }
    }

    /// How far the outline reaches along the unit vector `a`.
    fn reach(&self, a: P) -> f64 {
        let corners = self.hull.iter().map(|q| along(*q, a));
        let arcs = self.arcs.iter().flatten();
        let arcs = arcs
            .filter(|c| along(c.out, a) >= c.half - 1e-12)
            .map(|c| along(c.centre, a) + c.radius);
        corners.chain(arcs).fold(f64::MIN, f64::max)
    }

    /// The smallest width of the outline: it lies square to one of its edges.
    pub fn width(&self) -> f64 {
        let widths = sides(&self.hull).map(|[_, a]| self.reach(a) + self.reach(back(a)));
        let least = widths.fold(f64::MAX, f64::min);
        if least == f64::MAX { 0.0 } else { least }
    }

    /// The whole part, seen square to `u` and `v`, lies in a box drawn round the face. The box lies
    /// along a straight edge of the face. A round face has no direction of its own: then it lies
    /// along a flat side of the part, or at any angle when the part has none.
    pub fn boxes(&self, brep: &Brep, u: V, v: V) -> bool {
        let part = hull(points(brep), u, v);
        let far = |a: P| part.iter().map(|q| along(*q, a)).fold(f64::MIN, f64::max);
        let fits = |a: P| {
            let b = [-a[1], a[0]];
            [a, back(a), b, back(b)]
                .iter()
                .all(|a| far(*a) <= self.reach(*a) + TOL)
        };
        let edges = self.hull.windows(2).zip(&self.arcs);
        let mut straight = edges
            .filter(|(_, arc)| arc.is_none())
            .flat_map(|(e, _)| sides(e))
            .peekable();
        if straight.peek().is_some() {
            return straight.any(|[a, _]| fits(a));
        }
        let mut flat = flat_sides(brep, u, v).peekable();
        if flat.peek().is_some() {
            return flat.any(fits);
        }
        sides(&part).chain(sides(&self.hull)).any(|[a, _]| fits(a))
    }

    /// The whole part lies over the face: each of its points is inside the outline.
    pub fn covers(&self, brep: &Brep, u: V, v: V) -> bool {
        let part = hull(points(brep), u, v);
        self.hull.len() > 3
            && self.hull.windows(2).zip(&self.arcs).all(|(e, arc)| {
                let long = (e[1][0] - e[0][0]).hypot(e[1][1] - e[0][1]);
                let over = arc.as_ref().map_or(0.0, |c| c.radius * (1.0 - c.half));
                long <= TOL
                    || part
                        .iter()
                        .all(|q| turn(e[0], e[1], *q) / long >= -TOL - over)
            })
    }
}

fn points(brep: &Brep) -> impl Iterator<Item = &V> {
    brep.faces.iter().flat_map(|f| f.vertices.iter())
}

/// The directions, in the plane of `u` and `v`, that the flat sides of the part face. A side leans
/// up to 30 degrees, as in `outline`.
fn flat_sides(brep: &Brep, u: V, v: V) -> impl Iterator<Item = P> + '_ {
    let planes = brep.faces.iter().filter(|f| f.kind == "plane");
    planes.filter_map(move |f| {
        let (x, y) = (dot(f.normal, u), dot(f.normal, v));
        let long = x.hypot(y);
        (long > 0.866).then_some([x / long, y / long])
    })
}

fn along(q: P, a: P) -> f64 {
    q[0] * a[0] + q[1] * a[1]
}

fn back(a: P) -> P {
    [-a[0], -a[1]]
}

/// The direction of each edge of a closed counterclockwise outline, and the one out of it.
fn sides(hull: &[P]) -> impl Iterator<Item = [P; 2]> + '_ {
    hull.windows(2).filter_map(|e| {
        let (x, y) = (e[1][0] - e[0][0], e[1][1] - e[0][1]);
        let long = x.hypot(y);
        (long > TOL).then_some([[x / long, y / long], [y / long, -x / long]])
    })
}

/// Points within about 0.00001 mm are one point.
fn key(q: P) -> [i64; 2] {
    q.map(|x| (x * 1e5).round() as i64)
}

/// The mesh edges on the round edges of the face: each point with the points next to it.
fn round_edges(brep: &Brep, face: &Face, u: V, v: V) -> HashMap<[i64; 2], Vec<P>> {
    let flat = |q: V| [dot(q, u), dot(q, v)];
    // An edge of the mesh that only one triangle has lies on the border of the face.
    let mut seen: HashMap<[[i64; 2]; 2], (usize, V, V)> = HashMap::new();
    for t in &face.triangles {
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let (Some(&a), Some(&b)) = (face.vertices.get(t[i]), face.vertices.get(t[j])) else {
                continue;
            };
            let (k, l) = (key(flat(a)), key(flat(b)));
            let entry = seen.entry([k.min(l), k.max(l)]).or_insert((0, a, b));
            entry.0 += 1;
        }
    }
    let lines: Vec<(V, V)> = brep
        .edges
        .iter()
        .filter(|e| e.line && e.faces.contains(&face.id))
        .map(|e| (e.a, e.b))
        .collect();
    let on = |q: V, (a, b): (V, V)| {
        let (d, w) = (sub(b, a), sub(q, a));
        let long = len(d);
        let t = dot(w, d) / long.max(TOL);
        len(cross(w, d)) <= TOL * long && t >= -TOL && t <= long + TOL
    };
    let mut out: HashMap<[i64; 2], Vec<P>> = HashMap::new();
    for (_, a, b) in seen.into_values().filter(|(n, _, _)| *n == 1) {
        let middle = scale(add(a, b), 0.5);
        if lines.iter().any(|l| on(middle, *l) && on(a, *l)) {
            continue;
        }
        let (p, q) = (flat(a), flat(b));
        out.entry(key(p)).or_default().push(q);
        out.entry(key(q)).or_default().push(p);
    }
    out
}

/// The arc over the edge from `a` to `b` of the outline, when it is a chord of a round edge of the
/// face; `at_a` and `at_b` are the points next to each on the round edges.
fn arc(a: P, b: P, at_a: &[P], at_b: &[P]) -> Option<Arc> {
    if !at_a.iter().any(|q| key(*q) == key(b)) {
        return None;
    }
    let next = at_a.iter().filter(|q| key(**q) != key(b));
    let next = next.chain(at_b.iter().filter(|q| key(**q) != key(a)));
    // Of the circles through the point before and the one after, the flatter.
    next.filter_map(|c| circle(a, b, *c))
        .max_by(|x, y| x.radius.total_cmp(&y.radius))
}

/// The circle through three points, as the arc over `a` to `b`: None when it bends inwards or is
/// too coarse to be read as round.
fn circle(a: P, b: P, c: P) -> Option<Arc> {
    let long = (b[0] - a[0]).hypot(b[1] - a[1]);
    let twice = turn(a, b, c);
    if long <= TOL || twice <= 0.0 {
        return None;
    }
    let sides = (c[0] - b[0]).hypot(c[1] - b[1]) * (a[0] - c[0]).hypot(a[1] - c[1]);
    let radius = long * sides / (2.0 * twice);
    let deep = (radius * radius - long * long / 4.0).max(0.0).sqrt();
    let half = deep / radius;
    let out = [(b[1] - a[1]) / long, (a[0] - b[0]) / long];
    let centre = [
        (a[0] + b[0]) / 2.0 - out[0] * deep,
        (a[1] + b[1]) / 2.0 - out[1] * deep,
    ];
    (half >= COARSE).then_some(Arc {
        centre,
        radius,
        out,
        half,
    })
}
