//! A block with a bore from the top and one from the bottom on one line (CamCraftLabs#1294), as
//! B-rep facts with a mesh. All sizes in mm; the block stands on z = 0.
//! Provenance: our own geometry, with the helpers of `shapes.rs` and `posts.rs`.
#![allow(dead_code)]

use crate::posts::{circle, square_ring};
use crate::shapes::{P, Shape, Z, band, closed, down, rect, up, walls};
use machinability::brep::{Brep, Face};
use machinability::geom::V;

/// The size of the block, and its faces.
pub const BLOCK: [f64; 3] = [80.0, 60.0, 40.0];
pub const UPPER: usize = 6;
pub const LOWER: usize = 7;

/// `top` and `bottom`: the diameter and the depth of each bore. When the depths add up to the height
/// of the block, the two make one stepped hole, and the wider one is at the top.
pub fn bored(top: (f64, f64), bottom: (f64, f64)) -> Brep {
    build(top, None, bottom)
}

/// As [`bored`], with a hole of `between` in what is left between the two bores.
pub fn shouldered(top: (f64, f64), between: f64, bottom: (f64, f64)) -> Brep {
    build(top, Some(between), bottom)
}

fn build(top: (f64, f64), between: Option<f64>, bottom: (f64, f64)) -> Brep {
    let [x, y, h] = BLOCK;
    let (o, a, b) = (rect(x, y), circle(top.0 / 2.0), circle(bottom.0 / 2.0));
    let (upper, lower) = (h - top.1, bottom.1);
    let mut s = Shape::default();
    let ring = square_ring(&o, &b);
    let under = ring.iter().map(|p| down(p, 0.0));
    s.plane([0.0, 0.0, -1.0], under.collect());
    walls(&mut s, &o, &o, 0.0, h);
    s.plane(Z, square_ring(&o, &a).iter().map(|p| up(p, h)).collect());
    for (c, d, z) in [(&a, top.0, [upper, h]), (&b, bottom.0, [0.0, lower])] {
        let back: Vec<P> = closed(c).into_iter().rev().collect();
        s.round(d / 2.0, band(&back, &back, z[0], z[1]));
    }
    let next = |k: usize| (k + 1) % a.len();
    let ring = |o: &[P], i: &[P], k: usize| [o[k], o[next(k)], i[next(k)], i[k]];
    if let Some(d) = between {
        let c = circle(d / 2.0);
        let all = 0..a.len();
        let ledge = all.clone().map(|k| up(&ring(&a, &c, k), upper));
        s.plane(Z, ledge.collect());
        let ledge = all.map(|k| down(&ring(&b, &c, k), lower));
        s.plane([0.0, 0.0, -1.0], ledge.collect());
        let back: Vec<P> = closed(&c).into_iter().rev().collect();
        s.round(d / 2.0, band(&back, &back, lower, upper));
    } else if upper > lower + 1e-9 {
        s.plane(Z, vec![up(&a, upper)]);
        s.plane([0.0, 0.0, -1.0], vec![down(&b, lower)]);
    } else {
        let quad = |k: usize| up(&ring(&a, &b, k), upper);
        s.plane(Z, (0..a.len()).map(quad).collect());
    }
    let mut out = s.done();
    for f in out.faces.iter_mut().filter(|f| f.kind != "plane") {
        f.concave = Some(true);
    }
    out
}

/// The part and its mirror image below z = 0 as one solid: what is in its top is in both sides. The
/// faces of the image follow those of the part, in the same order.
pub fn both_sides(b: &Brep) -> Brep {
    let down = |v: V| [v[0], v[1], -v[2]];
    let is_under = |f: &&Face| f.normal[2] < -0.5;
    let under = b.faces.iter().find(is_under).expect("an underside").id;
    let half = b.faces.len() - 1;
    let id = |f: usize| if f > under { f - 1 } else { f };
    let mut faces: Vec<Face> = b.faces.iter().filter(|f| f.id != under).cloned().collect();
    let image = faces.clone();
    faces.extend(image.into_iter().map(|mut f| {
        f.vertices = f.vertices.into_iter().map(down).collect();
        f.triangles = f.triangles.iter().map(|t| [t[0], t[2], t[1]]).collect();
        (f.normal, f.origin) = (down(f.normal), f.origin.map(down));
        f
    }));
    for (k, f) in faces.iter_mut().enumerate() {
        f.id = k;
    }
    let mut edges = Vec::new();
    for e in &b.edges {
        let own: Vec<usize> = e.faces.iter().filter(|f| **f != under).copied().collect();
        let (mut one, mut two) = (e.clone(), e.clone());
        if let [side] = own[..] {
            // Where the underside was, the side meets its image.
            one.faces = vec![id(side), id(side) + half];
            edges.push(one);
            continue;
        }
        one.faces = own.iter().map(|f| id(*f)).collect();
        two.faces = own.iter().map(|f| id(*f) + half).collect();
        (two.a, two.b, two.mid) = (down(e.a), down(e.b), down(e.mid));
        edges.extend([one, two]);
    }
    let volume = 2.0 * b.volume;
    Brep {
        volume,
        faces,
        edges,
    }
}
