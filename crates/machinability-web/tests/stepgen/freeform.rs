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

/// CamCraftLabs#1081 item 1: a crease of 2.29 degrees between two freeform faces, five rows
/// each. Left z = -0.03u^2 - 0.03u^3 (flat at the edge), right z = -0.04u + 0.03u^2 + 0.03u^3
/// (slope -0.04 at the edge).
pub fn crease_5x5() -> String {
    let zl = |u: f64| -0.03 * u * u - 0.03 * u * u * u;
    let zr = |u: f64| -0.04 * u + 0.03 * u * u + 0.03 * u * u * u;
    let left: Vec<P> = vec![
        [0.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-2.0, 0.0, zl(2.0)],
        [-3.0, 0.0, zl(3.0)],
        [-4.0, 0.0, zl(4.0)],
    ];
    let right: Vec<P> = vec![
        [4.0, 0.0, zr(4.0)],
        [3.0, 0.0, zr(3.0)],
        [2.0, 0.0, zr(2.0)],
        [1.0, 0.0, -0.04],
        [0.0, 0.0, 0.0],
    ];
    extruded(
        -5.0,
        5.0,
        &[
            Edge::Curve(left),
            Edge::Line([-4.0, 0.0, zl(4.0)], [-4.0, 0.0, -3.0]),
            Edge::Line([-4.0, 0.0, -3.0], [4.0, 0.0, -3.0]),
            Edge::Line([4.0, 0.0, -3.0], [4.0, 0.0, zr(4.0)]),
            Edge::Curve(right),
        ],
    )
}

/// CamCraftLabs#1081 item 2: two tangent faces with different row counts. Left z = 0.03u^2 +
/// 0.02u^3 with five rows, right z = -0.1u^2 - 0.02u^3 with four; both flat at the edge.
pub fn tangent_5x4() -> String {
    let zl = |u: f64| 0.03 * u * u + 0.02 * u * u * u;
    let zr = |u: f64| -0.1 * u * u - 0.02 * u * u * u;
    let left: Vec<P> = vec![
        [0.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-2.0, 0.0, zl(2.0)],
        [-3.0, 0.0, zl(3.0)],
        [-4.0, 0.0, zl(4.0)],
    ];
    let right: Vec<P> = vec![
        [3.0, 0.0, zr(3.0)],
        [2.0, 0.0, zr(2.0)],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];
    extruded(
        -5.0,
        5.0,
        &[
            Edge::Curve(left),
            Edge::Line([-4.0, 0.0, zl(4.0)], [-4.0, 0.0, -3.0]),
            Edge::Line([-4.0, 0.0, -3.0], [3.0, 0.0, -3.0]),
            Edge::Line([3.0, 0.0, -3.0], [3.0, 0.0, zr(3.0)]),
            Edge::Curve(right),
        ],
    )
}

/// CamCraftLabs#1081 item 3: a flat into a fourth-order face with four rows, z = -0.08u^2 +
/// 0.022u^3 - 0.005u^4, flat at the edge.
pub fn fourth_order() -> String {
    let z = |u: f64| -0.08 * u * u + 0.022 * u * u * u - 0.005 * u * u * u * u;
    let curve: Vec<P> = vec![
        [3.0, 0.0, z(3.0)],
        [2.0, 0.0, z(2.0)],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];
    extruded(
        -5.0,
        5.0,
        &[
            Edge::Line([0.0, 0.0, 0.0], [-8.0, 0.0, 0.0]),
            Edge::Line([-8.0, 0.0, 0.0], [-8.0, 0.0, -3.0]),
            Edge::Line([-8.0, 0.0, -3.0], [3.0, 0.0, -3.0]),
            Edge::Line([3.0, 0.0, -3.0], [3.0, 0.0, z(3.0)]),
            Edge::Curve(curve),
        ],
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

/// CamCraftLabs#1081 item 4: an inside crease of 2.59 degrees, the flat into the Bezier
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
/// (7.751, 0.449), (10.775, -0.28), pulled 20 mm; before the fix its mesh rows at x = 1.876,
/// 5.602 and 9.114 lay off the surface.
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

/// Every reproduction solid, by its file stem under data/mold/freeform.
pub fn solids() -> Vec<(&'static str, String)> {
    vec![
        ("q1081_crease_5x5", crease_5x5()),
        ("q1081_tangent_5x4", tangent_5x4()),
        ("q1081_fourth_order", fourth_order()),
        ("q1081_bezier_877", bezier_877()),
        ("q1081_bezier_259", bezier_259()),
        ("q1081_bezier_rows", bezier_rows()),
    ]
}
