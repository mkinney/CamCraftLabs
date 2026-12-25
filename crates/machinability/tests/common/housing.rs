//! Blocks for the hints of CamCraftLabs#1292: pockets with rounded corners, and a plate with a
//! chamfer round its bottom edge. All sizes in mm; every part stands on z = 0.
//! Provenance: our own geometry, with the helpers of `shapes.rs`.
#![allow(dead_code)]

use crate::shapes::{P, Shape, Z, down, pocket, rect, up, walls};
use machinability::brep::Brep;
use machinability::geom::{V, cross, sub, unit};

/// The size of the block round each pocket, and the size and the depth of the pocket.
pub const CELL: [f64; 3] = [60.0, 50.0, 20.0];
pub const POCKET: [f64; 3] = [40.0, 30.0, 8.0];
/// Steps of a corner's arc.
const STEPS: usize = 8;

/// The face of the block that is the corner `k` of the first pocket.
pub fn corner(b: &Brep, r: f64) -> Vec<usize> {
    let round = b.faces.iter().filter(|f| f.kind == "cylinder");
    let round = round.filter(|f| f.radius.is_some_and(|x| (x - r).abs() < 1e-9));
    round.map(|f| f.id).collect()
}

/// Pockets side by side along X, each with the radii of its four corners.
pub fn housing(pockets: &[[f64; 4]]) -> Brep {
    let [wide, long, h] = CELL;
    let floor = h - POCKET[2];
    let (mut top, mut bottom, mut front, mut back) = (vec![], vec![], vec![], vec![]);
    let mut s = Shape::default();
    let (mut faces, mut arcs) = (0, Vec::new());
    for (i, radii) in pockets.iter().enumerate() {
        let x = i as f64 * wide;
        let shift = |p: P| [p[0] + x, p[1]];
        let outer: Vec<P> = rect(wide, long).into_iter().map(shift).collect();
        let sharp: Vec<P> = rect(POCKET[0], POCKET[1]).into_iter().map(shift).collect();
        // The outline of the pocket, corner by corner, counterclockwise.
        let corners: Vec<(P, Vec<P>)> = (0..4)
            .map(|k| {
                let r = radii[k];
                let (sx, sy) = ([1.0, -1.0, -1.0, 1.0][k], [1.0, 1.0, -1.0, -1.0][k]);
                let c = [sharp[k][0] + sx * r, sharp[k][1] + sy * r];
                let from = std::f64::consts::FRAC_PI_2 * (k as f64 + 2.0);
                let at = |j: usize| {
                    let a = from + std::f64::consts::FRAC_PI_2 * j as f64 / STEPS as f64;
                    [c[0] + r * a.cos(), c[1] + r * a.sin()]
                };
                (c, (0..=STEPS).map(at).collect())
            })
            .collect();
        let wall = |p: P, q: P| -> Vec<V> {
            vec![
                [q[0], q[1], floor],
                [p[0], p[1], floor],
                [p[0], p[1], h],
                [q[0], q[1], h],
            ]
        };
        for k in 0..4 {
            let next = (k + 1) % 4;
            let (c, arc) = &corners[k];
            let quads = arc.windows(2).map(|w| wall(w[0], w[1])).collect();
            s.round(radii[k], quads);
            arcs.push((faces, *c));
            let (a, b) = (arc[STEPS], corners[next].1[0]);
            let side = wall(a, b);
            let n = unit(cross(sub(side[1], side[0]), sub(side[2], side[0])));
            s.plane(n, vec![side]);
            faces += 2;
            top.extend(arc.windows(2).map(|w| up(&[outer[k], w[1], w[0]], h)));
            top.push(up(&[outer[k], outer[next], b, a], h));
        }
        let outline: Vec<P> = corners.iter().flat_map(|(_, arc)| arc.clone()).collect();
        s.plane(Z, vec![up(&outline, floor)]);
        faces += 1;
        bottom.push(down(&outer, 0.0));
        let side = |a: P, b: P| {
            let low = up(&[a, b], 0.0);
            let high = up(&[b, a], h);
            [low, high].concat()
        };
        front.push(side(outer[0], outer[1]));
        back.push(side(outer[2], outer[3]));
    }
    s.plane(Z, top);
    s.plane([0.0, 0.0, -1.0], bottom);
    s.plane([0.0, -1.0, 0.0], front);
    s.plane([0.0, 1.0, 0.0], back);
    let (left, right) = (-wide / 2.0, (pockets.len() as f64 - 0.5) * wide);
    let y = long / 2.0;
    for (x, [a, b], n) in [(left, [y, -y], -1.0), (right, [-y, y], 1.0)] {
        let end = vec![[x, a, 0.0], [x, b, 0.0], [x, b, h], [x, a, h]];
        s.plane([n, 0.0, 0.0], vec![end]);
    }
    let mut out = s.done();
    for (face, c) in arcs {
        out.faces[face].origin = Some([c[0], c[1], 0.0]);
        out.faces[face].concave = Some(true);
        out.faces[face].axis = Some(Z);
    }
    out
}

/// A plate with a pocket in its top and a chamfer `c` high and `run` wide round its bottom edge. The
/// chamfers are the faces 1 to 4.
pub fn chamfered((x, y, h): (f64, f64, f64), c: f64, run: f64) -> Brep {
    let (low, high) = (rect(x - 2.0 * run, y - 2.0 * run), rect(x, y));
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&low, 0.0)]);
    walls(&mut s, &low, &high, 0.0, c);
    walls(&mut s, &high, &high, c, h);
    pocket(&mut s, &high, &rect(x / 2.0, y / 2.0), h, h / 3.0);
    s.done()
}

/// The part on its side: what looked up looks to the back.
pub fn on_its_side(b: &Brep) -> Brep {
    let to = |v: V| [v[0], v[2], -v[1]];
    let mut out = b.clone();
    for f in &mut out.faces {
        f.vertices = f.vertices.iter().map(|v| to(*v)).collect();
        f.normal = to(f.normal);
        f.origin = f.origin.map(to);
        f.axis = f.axis.map(to);
    }
    for e in &mut out.edges {
        (e.a, e.b, e.mid) = (to(e.a), to(e.b), to(e.mid));
    }
    out
}
