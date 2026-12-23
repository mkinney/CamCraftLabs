//! The reproduction solids of CamCraftLabs#1081: closed solids extruded along y, whose profile
//! in the xz plane carries the freeform (B-spline) edges of the reproductions. Every shape runs
//! along y, the crease is at x = 0 and u = |x| runs outward from it. Provenance: our own test
//! geometry; the entities are those of ISO 10303-42, as in the parent module.

use super::{P, Step, X, Y};

/// One edge of the profile, in the xz plane. The profile runs so the material of the solid is on
/// the left of every edge, and the wall of an edge then points out of the solid.
pub enum Edge {
    Line(P, P),
    /// The control points in profile order; a Bezier of degree `len() - 1`. The first two and the
    /// last two of them set the tangents at the two ends.
    Curve(Vec<P>),
}

impl Edge {
    fn start(&self) -> P {
        match self {
            Edge::Line(a, _) => *a,
            Edge::Curve(cps) => cps[0],
        }
    }
    fn end(&self) -> P {
        match self {
            Edge::Line(_, b) => *b,
            Edge::Curve(cps) => *cps.last().expect("a curve has points"),
        }
    }
}

/// y cross a direction in the xz plane: the outward normal of the wall over a profile edge.
fn out_of(d: P) -> P {
    [d[2], 0.0, -d[0]]
}

/// The closed solid of a profile extruded from y0 to y1: a plane cap at each end and one wall per
/// profile edge, a plane for a line and the Bezier surface of the curve for a curve.
pub fn extruded(y0: f64, y1: f64, profile: &[Edge]) -> String {
    let mut s = Step::new();
    let n = profile.len();
    let at = |p: &P, y: f64| [p[0], y, p[2]];
    // The vertices at the two ends of every profile edge, shared by the caps, the walls and the
    // vertical edges, so the shell is stitched at every vertex.
    let mut ends: Vec<((usize, P), (usize, P))> = Vec::with_capacity(n);
    for e in profile {
        let v = e.start();
        ends.push((s.vertex([v[0], y0, v[2]]), s.vertex([v[0], y1, v[2]])));
    }
    let mut front = Vec::with_capacity(n);
    let mut back = Vec::with_capacity(n);
    let mut surfaces: Vec<Option<usize>> = Vec::with_capacity(n);
    for (i, e) in profile.iter().enumerate() {
        let (vi, vj) = (ends[i], ends[(i + 1) % n]);
        match e {
            Edge::Line(_, _) => {
                front.push(s.line(vi.0, vj.0));
                back.push(s.line(vi.1, vj.1));
                surfaces.push(None);
            }
            Edge::Curve(cps) => {
                let degree = cps.len() - 1;
                let rows: Vec<Vec<P>> = vec![
                    cps.iter().map(|p| at(p, y0)).collect(),
                    cps.iter().map(|p| at(p, y1)).collect(),
                ];
                front.push(s.bspline_edge(vi.0, vj.0, degree, &rows[0]));
                back.push(s.bspline_edge(vi.1, vj.1, degree, &rows[1]));
                surfaces.push(Some(s.bspline((1, degree), &rows, None)));
            }
        }
    }
    // The vertical edges at the vertices of the profile, one per edge start.
    let verts: Vec<usize> = ends.iter().map(|&(va, vb)| s.line(va, vb)).collect();
    let mut faces = Vec::with_capacity(n + 2);
    // The caps: the profile edges forward at y0 (normal -y) and back at y1 (normal +y).
    let front_plane = s.plane([0.0, y0, 0.0], [0.0, -1.0, 0.0], X);
    let lf: Vec<(usize, bool)> = front.iter().map(|e| (*e, true)).collect();
    faces.push(s.face(front_plane, true, &lf));
    let back_plane = s.plane([0.0, y1, 0.0], [0.0, 1.0, 0.0], X);
    let lb: Vec<(usize, bool)> = back.iter().rev().map(|e| (*e, false)).collect();
    faces.push(s.face(back_plane, true, &lb));
    // One wall per profile edge: the vertical at its start, the back edge, the vertical at its
    // end back, the front edge back.
    for (i, e) in profile.iter().enumerate() {
        let j = (i + 1) % n;
        let d = [e.end()[0] - e.start()[0], 0.0, e.end()[2] - e.start()[2]];
        let wall = match surfaces[i] {
            Some(surf) => surf,
            // The wall's normal lies in the xz plane, so Y is never parallel to it: a safe
            // reference direction for the plane's placement (CamCraftLabs#1081).
            None => s.plane(at(&e.start(), y0), out_of(d), Y),
        };
        let lw: Vec<(usize, bool)> = vec![
            (verts[i], true),
            (back[i], true),
            (verts[j], false),
            (front[i], false),
        ];
        faces.push(s.face(wall, true, &lw));
    }
    s.text(&faces)
}

/// The Bezier control points of z = c[0] u + c[1] u^2 + ... from u = 0 to `l`, along x on
/// `side` (-1 or 1): the curve is that polynomial exactly. A control point of a polynomial in
/// s = u / l is b_i = sum over k <= i of C(i, k) / C(n, k) a_k.
fn polynomial(c: &[f64], l: f64, side: f64) -> Vec<P> {
    let n = c.len();
    let choose = |n: usize, k: usize| (0..k).fold(1.0, |x, j| x * (n - j) as f64 / (j + 1) as f64);
    (0..=n)
        .map(|i| {
            let z = (1..=i)
                .map(|k| choose(i, k) / choose(n, k) * c[k - 1] * l.powi(k as i32))
                .sum();
            [side * l * i as f64 / n as f64, 0.0, z]
        })
        .collect()
}

/// The solid under two tops that meet at the origin: `left` out along -x and `right` out along
/// x, both from the origin, down to z = -3 and 10 mm along y.
fn two_tops(left: Edge, right: Vec<P>) -> String {
    let end = *right.last().expect("a curve has points");
    let far = left.end();
    extruded(
        -5.0,
        5.0,
        &[
            left,
            Edge::Line(far, [far[0], 0.0, -3.0]),
            Edge::Line([far[0], 0.0, -3.0], [end[0], 0.0, -3.0]),
            Edge::Line([end[0], 0.0, -3.0], end),
            Edge::Curve(right.into_iter().rev().collect()),
        ],
    )
}

/// CamCraftLabs#1081 item 1: a crease of 2.29 degrees between two freeform faces. Left
/// z = -0.03u^2 - 0.03u^3 (flat at the edge), right z = -0.04u + 0.03u^2 + 0.03u^3.
pub fn crease_5x5() -> String {
    two_tops(
        Edge::Curve(polynomial(&[0.0, -0.03, -0.03], 4.0, -1.0)),
        polynomial(&[-0.04, 0.03, 0.03], 4.0, 1.0),
    )
}

/// CamCraftLabs#1081 item 2: two tangent faces of different length. Left z = 0.03u^2 + 0.02u^3
/// for 4 mm, right z = -0.1u^2 - 0.02u^3 for 3 mm; both flat at the edge.
pub fn tangent_5x4() -> String {
    two_tops(
        Edge::Curve(polynomial(&[0.0, 0.03, 0.02], 4.0, -1.0)),
        polynomial(&[0.0, -0.1, -0.02], 3.0, 1.0),
    )
}

/// CamCraftLabs#1081 item 3: a flat into a fourth-order face, z = -0.08u^2 + 0.022u^3 -
/// 0.005u^4, flat at the edge.
pub fn fourth_order() -> String {
    two_tops(
        Edge::Line([0.0, 0.0, 0.0], [-8.0, 0.0, 0.0]),
        polynomial(&[0.0, -0.08, 0.022, -0.005], 3.0, 1.0),
    )
}

/// The solid of a flat into a cubic Bezier, pulled `len` mm along y: the flat top z = 0 from
/// x = -8 to the edge, the Bezier face from the edge to its last control point.
fn bezier_flat(cps: &[P], len: f64, bottom: f64) -> String {
    let end = *cps.last().expect("a curve has points");
    let rev: Vec<P> = cps.iter().rev().copied().collect();
    extruded(
        -len / 2.0,
        len / 2.0,
        &[
            Edge::Line([0.0, 0.0, 0.0], [-8.0, 0.0, 0.0]),
            Edge::Line([-8.0, 0.0, 0.0], [-8.0, 0.0, bottom]),
            Edge::Line([-8.0, 0.0, bottom], [end[0], 0.0, bottom]),
            Edge::Line([end[0], 0.0, bottom], [end[0], 0.0, end[2]]),
            Edge::Curve(rev),
        ],
    )
}

/// CamCraftLabs#1081 item 4: an inside crease of 8.77 degrees, the flat into the Bezier
/// (0, 0), (3.338, 0.515), (7.910, -0.691), (12.377, 1.812), pulled 39.83 mm.
pub fn bezier_877() -> String {
    bezier_flat(
        &[
            [0.0, 0.0, 0.0],
            [3.338, 0.0, 0.515],
            [7.910, 0.0, -0.691],
            [12.377, 0.0, 1.812],
        ],
        39.83,
        -3.0,
    )
}

/// CamCraftLabs#1081 item 4: a crease of 2.59 degrees (an outside one here), the flat into the Bezier
/// (0, 0), (16.863, -0.763), (32.488, 0.802), (39.730, -4.794), pulled 47.56 mm.
pub fn bezier_259() -> String {
    bezier_flat(
        &[
            [0.0, 0.0, 0.0],
            [16.863, 0.0, -0.763],
            [32.488, 0.0, 0.802],
            [39.730, 0.0, -4.794],
        ],
        47.56,
        -6.0,
    )
}

/// CamCraftLabs#1081 item 4: the rows reproduction, the flat into the Bezier (0, 0), (3.667, 0),
/// (7.751, 0.449), (10.775, -0.28), pulled 20 mm. Its mesh rows at x = 1.876, 5.602 and 9.114 lie
/// on the chords of the boundary, off the surface: a boundary step there is 4/3 of a grid step, so
/// `densify` splits it in two for a real fraction, not for rounding noise.
pub fn bezier_rows() -> String {
    bezier_flat(
        &[
            [0.0, 0.0, 0.0],
            [3.667, 0.0, 0.0],
            [7.751, 0.0, 0.449],
            [10.775, 0.0, -0.28],
        ],
        20.0,
        -3.0,
    )
}

/// A lip that runs out to a feather edge at the origin: under it the flat z = 0, over it a Bezier
/// face that leaves the edge at `rise` mm in 3 mm, so a wedge of 0 degrees for 0 and of 0.57
/// degrees for 0.03. The two normals there are opposite, or nearly.
fn feather(rise: f64, high: f64) -> String {
    let over = vec![
        [0.0, 0.0, 0.0],
        [-3.0, 0.0, rise],
        [-6.0, 0.0, high - 1.0],
        [-8.0, 0.0, high],
    ];
    extruded(
        -10.0,
        10.0,
        &[
            Edge::Curve(over),
            Edge::Line([-8.0, 0.0, high], [-12.0, 0.0, high]),
            Edge::Line([-12.0, 0.0, high], [-12.0, 0.0, 0.0]),
            Edge::Line([-12.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
        ],
    )
}

/// Every reproduction solid, by its file stem under data/mold/freeform.
pub fn solids() -> Vec<(&'static str, String)> {
    vec![
        ("q1081_crease_5x5", crease_5x5()),
        ("q1081_tangent_5x4", tangent_5x4()),
        ("q1081_fourth_order", fourth_order()),
        ("q1081_bezier_877", bezier_877()),
        ("q1081_bezier_259", bezier_259()),
        ("q1081_bezier_rows", bezier_rows()),
        ("q1081_feather_0", feather(0.0, 4.0)),
        ("q1081_feather_057", feather(0.03, 2.0)),
    ]
}
