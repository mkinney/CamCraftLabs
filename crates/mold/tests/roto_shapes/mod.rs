//! Closed hollow boxes for the rotational molding tests (CamCraftLabs#618), as the B-rep facts
//! that the STEP reader writes: a plan outline (counter-clockwise, every corner rounded) raised
//! to a height, its top and bottom edges rounded by a swept radius, flat or domed caps, and an
//! inside skin one wall in. Faces: a plane or cylinder for each side and corner of the outline, a
//! cylinder, sphere or torus for each swept rounding (sphere and torus carry no radius, as from
//! the reader), a plane or a dome (`other`) for each cap. Our own code.
#![allow(dead_code)]

use machinability::brep::{Brep, Edge, Face};

pub mod open;
mod outline;

pub use outline::hollow_box;
use outline::{outline, sub2, unit2};

type V = [f64; 3];
type P = [f64; 2];

/// Steps of each quarter round: fine enough that the mesh normal of a round stays within about
/// a degree of the surface's, so tangent faces do not read as sharp edges.
const STEPS: usize = 64;
/// Rings of a cap, from its middle out.
const RINGS: usize = 8;

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len(a: V) -> f64 {
    dot(a, a).sqrt()
}

/// One skin: an outline from `z0` to `z1`, rounded by `round` at top and bottom, caps domed by
/// `dome` (0: flat). `inside`: the skin of the hollow, its faces looking into it.
pub struct Skin<'a> {
    pub pts: &'a [P],
    pub radius: &'a [f64],
    pub z: (f64, f64),
    pub round: f64,
    pub dome: f64,
    /// The cap's rim beyond this Y (the rib) stays flat.
    pub split: f64,
    pub inside: bool,
}

#[derive(Default)]
pub struct Builder {
    faces: Vec<Face>,
    edges: Vec<Edge>,
}

struct Spec {
    kind: &'static str,
    normal: V,
    origin: Option<V>,
    axis: Option<V>,
    radius: Option<f64>,
    concave: Option<bool>,
}

impl Builder {
    /// A face from triangles each given with the outward normal it should have.
    fn face(&mut self, s: Spec, tris: Vec<([V; 3], V)>, inside: bool) -> usize {
        let id = self.faces.len();
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        let mut area = 0.0;
        for (mut t, want) in tris {
            let x = cross(sub(t[1], t[0]), sub(t[2], t[0]));
            if len(x) < 1e-12 {
                continue;
            }
            if (dot(x, want) < 0.0) != inside {
                t.swap(1, 2);
            }
            area += len(x) / 2.0;
            let k = vertices.len();
            vertices.extend(t);
            triangles.push([k, k + 1, k + 2]);
        }
        let flip = |v: V| if inside { v.map(|x| -x) } else { v };
        self.faces.push(Face {
            tolerance: 0.0,
            id,
            kind: s.kind.into(),
            area,
            normal: flip(s.normal),
            origin: s.origin,
            axis: s.axis,
            radius: s.radius,
            concave: s.concave.map(|c| c != inside),
            vertices,
            triangles,
        });
        id
    }

    fn edge(&mut self, a: usize, b: usize, ends: (V, V), mid: V, line: bool) {
        self.edges.push(Edge {
            faces: vec![a, b],
            line,
            a: ends.0,
            b: ends.1,
            mid,
            normals: None,
        });
    }

    pub fn skin(&mut self, s: &Skin) {
        let segs = outline(s.pts, s.radius);
        let (z0, z1, rc) = (s.z.0, s.z.1, s.round);
        let (lo, hi) = (z0 + rc, z1 - rc);
        let at = |p: P, z: f64| -> V { [p[0], p[1], z] };
        let mut band = Vec::new();
        let mut tops = Vec::new();
        let mut bottoms = Vec::new();
        for seg in &segs {
            // The side band.
            let mut tris = Vec::new();
            for j in 0..seg.pts.len() - 1 {
                let (p, q) = (seg.pts[j], seg.pts[j + 1]);
                let n = unit2([
                    seg.nrm[j][0] + seg.nrm[j + 1][0],
                    seg.nrm[j][1] + seg.nrm[j + 1][1],
                ]);
                let w = [n[0], n[1], 0.0];
                tris.push(([at(p, lo), at(q, lo), at(q, hi)], w));
                tris.push(([at(p, lo), at(q, hi), at(p, hi)], w));
            }
            let zm = (lo + hi) / 2.0;
            let spec = match seg.arc {
                None => Spec {
                    kind: "plane",
                    normal: [seg.nrm[0][0], seg.nrm[0][1], 0.0],
                    origin: Some(at(seg.pts[0], zm)),
                    axis: None,
                    radius: None,
                    concave: None,
                },
                Some((c, r, convex)) => Spec {
                    kind: "cylinder",
                    normal: [0.0, 0.0, 1.0],
                    origin: Some(at(c, zm)),
                    axis: Some([0.0, 0.0, 1.0]),
                    radius: Some(r),
                    concave: Some(!convex),
                },
            };
            band.push(self.face(spec, tris, s.inside));
            // The swept roundings, top (+1) and bottom (-1).
            for side in [1.0, -1.0] {
                let mut tris = Vec::new();
                let point = |j: usize, k: usize| -> V {
                    let a = std::f64::consts::FRAC_PI_2 * k as f64 / STEPS as f64;
                    let (p, n) = (seg.pts[j], seg.nrm[j]);
                    let base = if side > 0.0 { hi } else { lo };
                    [
                        p[0] - rc * n[0] + rc * a.cos() * n[0],
                        p[1] - rc * n[1] + rc * a.cos() * n[1],
                        base + side * rc * a.sin(),
                    ]
                };
                for j in 0..seg.pts.len() - 1 {
                    let n = unit2([
                        seg.nrm[j][0] + seg.nrm[j + 1][0],
                        seg.nrm[j][1] + seg.nrm[j + 1][1],
                    ]);
                    for k in 0..STEPS {
                        let a = std::f64::consts::FRAC_PI_2 * (k as f64 + 0.5) / STEPS as f64;
                        let w = [a.cos() * n[0], a.cos() * n[1], side * a.sin()];
                        let (p00, p10, p11, p01) = (
                            point(j, k),
                            point(j + 1, k),
                            point(j + 1, k + 1),
                            point(j, k + 1),
                        );
                        tris.push(([p00, p10, p11], w));
                        tris.push(([p00, p11, p01], w));
                    }
                }
                let base = if side > 0.0 { hi } else { lo };
                let spec = match seg.arc {
                    None => {
                        let d = sub2(seg.pts[1], seg.pts[0]);
                        let n = seg.nrm[0];
                        Spec {
                            kind: "cylinder",
                            normal: [n[0], n[1], 0.0],
                            origin: Some(at(
                                [seg.pts[0][0] - rc * n[0], seg.pts[0][1] - rc * n[1]],
                                base,
                            )),
                            axis: Some([unit2(d)[0], unit2(d)[1], 0.0]),
                            radius: Some(rc),
                            concave: Some(false),
                        }
                    }
                    Some((c, r, convex)) => Spec {
                        kind: if convex && (r - rc).abs() < 1e-9 {
                            "sphere"
                        } else {
                            "torus"
                        },
                        normal: [0.0, 0.0, side],
                        origin: Some(at(c, base)),
                        axis: None,
                        radius: None,
                        concave: None,
                    },
                };
                let id = self.face(spec, tris, s.inside);
                if side > 0.0 {
                    tops.push(id)
                } else {
                    bottoms.push(id)
                }
            }
        }
        // The caps: a fan of rings from the middle (0, 0) to the inset outline, domed by
        // `dome` with a slope of nothing at the rim.
        let rim: Vec<P> = segs
            .iter()
            .flat_map(|g| {
                g.pts
                    .iter()
                    .zip(&g.nrm)
                    .map(|(p, n)| [p[0] - rc * n[0], p[1] - rc * n[1]])
            })
            .collect();
        // The cap is the box's rim, domed about (0, 0), and the rib's part beyond `split`, flat;
        // a fan from (0, 0) over the rib's sides, which point at the middle, would make slivers.
        let main: Vec<P> = rim
            .iter()
            .copied()
            .filter(|p| p[1] <= s.split + 1e-6)
            .collect();
        let rib: Vec<P> = rim
            .iter()
            .copied()
            .filter(|p| p[1] >= s.split - 1e-6)
            .collect();
        let mut caps = Vec::new();
        for side in [1.0, -1.0] {
            let z = if side > 0.0 { z1 } else { z0 };
            let ring = |t: f64, p: P| -> V {
                [
                    t * p[0],
                    t * p[1],
                    z + side * s.dome * (1.0 - t * t).powi(2),
                ]
            };
            let t = |k: usize| (std::f64::consts::FRAC_PI_2 * k as f64 / RINGS as f64).sin();
            let w = [0.0, 0.0, side];
            let mut tris = Vec::new();
            for i in 0..main.len() {
                let (p, q) = (main[i], main[(i + 1) % main.len()]);
                for k in 0..RINGS {
                    let (a, b) = (t(k), t(k + 1));
                    tris.push(([ring(a, p), ring(b, p), ring(b, q)], w));
                    tris.push(([ring(a, p), ring(b, q), ring(a, q)], w));
                }
            }
            let c = [0.0, s.split, z];
            for i in 0..rib.len() {
                let (p, q) = (rib[i], rib[(i + 1) % rib.len()]);
                tris.push(([c, at(p, z), at(q, z)], w));
            }
            let flat = s.dome == 0.0;
            let spec = Spec {
                kind: if flat { "plane" } else { "other" },
                normal: w,
                origin: Some([0.0, 0.0, z]),
                axis: None,
                radius: None,
                concave: None,
            };
            caps.push(self.face(spec, tris, s.inside));
        }
        // Edges: band to band, band to rounding, rounding to rounding, rounding to cap.
        let n = segs.len();
        for (i, seg) in segs.iter().enumerate() {
            let next = (i + 1) % n;
            let end = *seg.pts.last().unwrap_or(&[0.0; 2]);
            self.edge(
                band[i],
                band[next],
                (at(end, lo), at(end, hi)),
                at(end, (lo + hi) / 2.0),
                true,
            );
            let m = seg.pts[seg.pts.len() / 2];
            let line = seg.arc.is_none();
            let first = seg.pts[0];
            self.edge(
                band[i],
                tops[i],
                (at(first, hi), at(end, hi)),
                at(m, hi),
                line,
            );
            self.edge(
                band[i],
                bottoms[i],
                (at(first, lo), at(end, lo)),
                at(m, lo),
                line,
            );
            let nm = seg.nrm[seg.nrm.len() / 2];
            let inset = |p: P| [p[0] - rc * nm[0], p[1] - rc * nm[1]];
            self.edge(
                tops[i],
                caps[0],
                (at(first, z1), at(end, z1)),
                at(inset(m), z1),
                line,
            );
            self.edge(
                bottoms[i],
                caps[1],
                (at(first, z0), at(end, z0)),
                at(inset(m), z0),
                line,
            );
            let ne = *seg.nrm.last().unwrap_or(&[0.0; 2]);
            let a = std::f64::consts::FRAC_PI_4;
            let arc_mid = |base: f64, side: f64| -> V {
                [
                    end[0] - rc * ne[0] + rc * a.cos() * ne[0],
                    end[1] - rc * ne[1] + rc * a.cos() * ne[1],
                    base + side * rc * a.sin(),
                ]
            };
            self.edge(
                tops[i],
                tops[next],
                (at(end, hi), at(end, z1)),
                arc_mid(hi, 1.0),
                false,
            );
            self.edge(
                bottoms[i],
                bottoms[next],
                (at(end, lo), at(end, z0)),
                arc_mid(lo, -1.0),
                false,
            );
        }
    }

    pub fn brep(self) -> Brep {
        let volume: f64 = self
            .faces
            .iter()
            .flat_map(|f| {
                f.triangles.iter().map(|t| {
                    let (a, b, c) = (f.vertices[t[0]], f.vertices[t[1]], f.vertices[t[2]]);
                    dot(a, cross(b, c)) / 6.0
                })
            })
            .sum();
        Brep {
            volume,
            faces: self.faces,
            edges: self.edges,
        }
    }
}
