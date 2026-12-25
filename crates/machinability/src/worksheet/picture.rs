//! The part in the vise for the Make it page (CamCraftLabs#1295): the part as it stands in the
//! clamping, up on the page as in the vise, with the two jaws as line drawings, and the block round
//! it in the first clamping.
//! Provenance: our own drawing on render.rs; the jaws are those of the jaws module.

use super::route::{Clamp, Kind};
use super::stock::{CLEAR, SKIM, Stock};
use crate::brep::Brep;
use crate::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub};
use crate::jaws::Sizes;
use crate::render::{Scene, View, picture};
use crate::text::tr;
use std::collections::BTreeMap;

/// The part in the picture (Okabe-Ito sky blue).
const PART: (u8, u8, u8) = (86, 180, 233);

/// Axes of a clamping: along the jaws, from the movable jaw to the fixed one, and up.
struct Axes {
    x: V,
    y: V,
    z: V,
    origin: V,
}

impl Axes {
    /// The point `p` of the file as it stands in the vise.
    fn stand(&self, p: V) -> V {
        let q = sub(p, self.origin);
        [dot(q, self.x), dot(q, self.y), dot(q, self.z)]
    }
}

/// The 12 edges of a box.
fn edges(lo: V, hi: V) -> Vec<(V, V)> {
    let at = |i: usize| [0, 1, 2].map(|k| if i >> k & 1 == 1 { hi[k] } else { lo[k] });
    let pairs = (0..8usize).flat_map(|i| (0..3).map(move |k| (i, i | 1 << k)));
    pairs
        .filter(|(i, j)| i != j)
        .map(|(i, j)| (at(i), at(j)))
        .collect()
}

/// The triangles, cut in halves until no side is longer than `most`: the picture sorts whole
/// triangles by depth, and a long one would let a pocket behind it show through.
fn cut(tris: impl Iterator<Item = Tri>, most: f64) -> Vec<Tri> {
    let mut open: Vec<Tri> = tris.collect();
    let mut done = Vec::new();
    while let Some(t) = open.pop() {
        let long = |p: V, q: V| len(sub(p, q));
        let (ab, bc, ca) = (long(t.a, t.b), long(t.b, t.c), long(t.c, t.a));
        let (a, b, c) = if ab >= bc && ab >= ca {
            (t.a, t.b, t.c)
        } else if bc >= ca {
            (t.b, t.c, t.a)
        } else {
            (t.c, t.a, t.b)
        };
        if ab.max(bc).max(ca) <= most {
            done.push(t);
            continue;
        }
        let m = scale(add(a, b), 0.5);
        open.push(Tri { a, b: m, c, ..t });
        open.push(Tri { a: m, b, c, ..t });
    }
    done
}

/// The picture of the clamping, or none when the hold has no jaws that we draw.
pub fn svg(brep: &Brep, mesh: &Mesh, c: &Clamp, stock: &Stock) -> Option<String> {
    let mut lines = Vec::new();
    let axes;
    match (&c.jaws, c.kind) {
        (Some(j), _) => {
            let f = &j.frame;
            axes = Axes {
                x: f.x,
                y: f.y,
                z: f.z,
                origin: f.origin,
            };
            for jaw in [&j.fixed, &j.movable] {
                lines.extend(edges(jaw.lo, jaw.hi));
            }
        }
        (None, Kind::First) => {
            let sizes = Sizes::load().ok()?;
            let z = c.setup.direction;
            let (lo, hi) = brep.bbox();
            let k = (0..3).find(|&k| z[k].abs() > 0.5)?;
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            // The jaws close on the narrow side of the block.
            let long = if hi[i] - lo[i] >= hi[j] - lo[j] { i } else { j };
            let mut x = [0.0; 3];
            x[long] = 1.0;
            let y = cross(z, x);
            let middle = scale(add(lo, hi), 0.5);
            let half = (hi[k] - lo[k]) / 2.0;
            // The origin: the middle of the part, at the bottom of the block.
            let origin = add(middle, scale(z, -half - stock.foot));
            axes = Axes { x, y, z, origin };
            let (w, l) = (stock.width / 2.0, stock.length / 2.0);
            let top = half * 2.0 + stock.foot + SKIM;
            lines.extend(edges([-l, -w, 0.0], [l, w, top]));
            let up = stock.foot - CLEAR;
            let (jw, low) = (sizes.jaw_w / 2.0, up - sizes.jaw_h);
            lines.extend(edges([-jw, w, low], [jw, w + sizes.jaw_t, up]));
            lines.extend(edges([-jw, -w - sizes.jaw_t, low], [jw, -w, up]));
        }
        _ => return None,
    }
    let tri = |t: &Tri| Tri {
        a: axes.stand(t.a),
        b: axes.stand(t.b),
        c: axes.stand(t.c),
        n: [dot(t.n, axes.x), dot(t.n, axes.y), dot(t.n, axes.z)],
        ..*t
    };
    let (lo, hi) = brep.bbox();
    let size = (0..3).map(|k| hi[k] - lo[k]).fold(1.0, f64::max);
    // The back of a closed part is never seen; without it the page is less than half as long.
    let (eye, _) = View::Iso.axes();
    let seen = mesh.tris.iter().map(tri).filter(|t| dot(t.n, eye) > 0.0);
    let stood = Mesh {
        tris: cut(seen, size / 6.0),
        ..Mesh::default()
    };
    let scene = Scene {
        mesh: &stood,
        colours: brep
            .faces
            .iter()
            .map(|f| (f.id, PART))
            .collect::<BTreeMap<_, _>>(),
        dots: Vec::new(),
        lines,
        label: tr!("worksheet.picture", side = c.setup.side),
    };
    Some(picture(&scene, View::Iso))
}
