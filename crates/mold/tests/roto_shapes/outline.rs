//! The plan outline of the rotational molding test boxes (CamCraftLabs#618), its rounded pieces,
//! and the boxes themselves. Our own code.
#![allow(dead_code)]

use super::{Builder, P, STEPS, Skin};
use machinability::brep::Brep;

pub fn sub2(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn unit2(a: P) -> P {
    let l = (a[0] * a[0] + a[1] * a[1]).sqrt();
    [a[0] / l, a[1] / l]
}

/// One piece of the outline: a straight side or a corner round, its points and outward normals.
pub struct Seg {
    pub pts: Vec<P>,
    pub nrm: Vec<P>,
    /// Corner rounds: centre, radius, convex.
    pub arc: Option<(P, f64, bool)>,
}

/// The pieces of an outline whose corner `i` at `pts[i]` is rounded with `radius[i]`.
pub fn outline(pts: &[P], radius: &[f64]) -> Vec<Seg> {
    let n = pts.len();
    let mut corners = Vec::new();
    for i in 0..n {
        let (prev, v, next) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
        let (d1, d2) = (unit2(sub2(v, prev)), unit2(sub2(next, v)));
        let r = radius[i];
        let convex = d1[0] * d2[1] - d1[1] * d2[0] > 0.0;
        let c = [v[0] - r * d1[0] + r * d2[0], v[1] - r * d1[1] + r * d2[1]];
        let mut seg = Seg {
            pts: Vec::new(),
            nrm: Vec::new(),
            arc: Some((c, r, convex)),
        };
        for j in 0..=STEPS {
            let a = std::f64::consts::FRAC_PI_2 * j as f64 / STEPS as f64;
            let off = [
                r * (-a.cos() * d2[0] + a.sin() * d1[0]),
                r * (-a.cos() * d2[1] + a.sin() * d1[1]),
            ];
            let o = unit2(off);
            seg.pts.push([c[0] + off[0], c[1] + off[1]]);
            seg.nrm.push(if convex { o } else { [-o[0], -o[1]] });
        }
        corners.push((seg, d2));
    }
    let mut out = Vec::new();
    for i in 0..n {
        let (a, d2) = (&corners[i].0, corners[i].1);
        let b = &corners[(i + 1) % n].0;
        let (from, to) = (*a.pts.last().unwrap_or(&[0.0; 2]), b.pts[0]);
        let nrm = [d2[1], -d2[0]];
        out.push(Seg {
            pts: a.pts.clone(),
            nrm: a.nrm.clone(),
            arc: a.arc,
        });
        let l = sub2(to, from);
        if (l[0] * l[0] + l[1] * l[1]).sqrt() > 1e-9 {
            out.push(Seg {
                pts: vec![from, to],
                nrm: vec![nrm, nrm],
                arc: None,
            });
        }
    }
    out
}

/// The corners of a rectilinear outline moved in by `w` (each corner along both its sides'
/// normals).
pub fn inset(pts: &[P], w: f64) -> Vec<P> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let (prev, v, next) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (d1, d2) = (unit2(sub2(v, prev)), unit2(sub2(next, v)));
            let (n1, n2) = ([d1[1], -d1[0]], [d2[1], -d2[0]]);
            [v[0] - w * (n1[0] + n2[0]), v[1] - w * (n1[1] + n2[1])]
        })
        .collect()
}

/// True at the corners of the outline that turn left (convex).
pub fn convex(pts: &[P]) -> Vec<bool> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let (prev, v, next) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (d1, d2) = (sub2(v, prev), sub2(next, v));
            d1[0] * d2[1] - d1[1] * d2[0] > 0.0
        })
        .collect()
}

/// The plan of the test box: 400 x 300 mm with a hollow rib `rib` mm wide standing 30 mm out of
/// the +Y side, the whole box 200 mm high.
pub fn plan(rib: f64) -> Vec<P> {
    let h = rib / 2.0;
    vec![
        [-200.0, -150.0],
        [200.0, -150.0],
        [200.0, 150.0],
        [h, 150.0],
        [h, 180.0],
        [-h, 180.0],
        [-h, 150.0],
        [-200.0, 150.0],
    ]
}

/// A closed hollow box with a 4 mm wall: outline `plan(rib)` with every corner and edge rounded
/// with `r` outside, the caps domed by `dome`. The inside skin is one wall in; its convex corners
/// keep at least 1 mm of radius (the offset of a corner under the wall would be sharp).
pub fn hollow_box(r: f64, rib: f64, dome: f64) -> Brep {
    const WALL: f64 = 4.0;
    let outer = plan(rib);
    let inner = inset(&outer, WALL);
    let turn = convex(&outer);
    let r_out = vec![r; outer.len()];
    let r_in: Vec<f64> = turn
        .iter()
        .map(|c| if *c { (r - WALL).max(1.0) } else { r + WALL })
        .collect();
    let round_in = (r - WALL).max(1.0);
    let mut b = Builder::default();
    b.skin(&Skin {
        pts: &outer,
        radius: &r_out,
        z: (0.0, 200.0),
        round: r,
        dome,
        split: 150.0 - r,
        inside: false,
    });
    b.skin(&Skin {
        pts: &inner,
        radius: &r_in,
        z: (WALL, 200.0 - WALL),
        round: round_in,
        dome,
        split: 150.0 - WALL - round_in,
        inside: true,
    });
    b.brep()
}
