//! A block with a slanted hole through it (CamCraftLabs#1644). All sizes in mm. Provenance: our own geometry.
#![allow(dead_code)]

use super::shapes::{P, Shape, Z, band, down, up, walls};
use machinability::brep::Brep;
use machinability::geom::V;

/// A block with a hole through it from the front, `high` up, down to the middle of the underside at 45 degrees.
pub fn slanted(size: V, d: f64) -> Brep {
    slanted_beside(size, d, 0.0)
}

/// The same with the block `more` longer to the back, and a square window of half that size upright through the
/// middle of the longer piece; no window when `more` is 0.
pub fn slanted_beside([x, y, z]: V, d: f64, more: f64) -> Brep {
    let middle = y / 2.0;
    let n = 48;
    let round = |i: usize| (i as f64 * 360.0 / n as f64).to_radians().sin_cos();
    // Across the hole, and along the slope: a circle seen at 45 degrees on both faces.
    let mouth = |i: usize| {
        let (s, c) = round(i);
        (d / 2.0 * c, d / 2.0 * s * std::f64::consts::SQRT_2)
    };
    let front = |i: usize| [mouth(i).0, -y / 2.0, middle + mouth(i).1];
    let under = |i: usize| [mouth(i).0, mouth(i).1, 0.0];
    // From a point of the mouth out to the edge of its face.
    let out = |(a, b): (f64, f64), (w, lo, hi): (f64, f64, f64), mid: f64| -> P {
        let (ca, cb) = (a, b - mid);
        let tb = match cb {
            _ if cb.abs() < 1e-9 => f64::MAX,
            _ if cb > 0.0 => (hi - mid) / cb,
            _ => (lo - mid) / cb,
        };
        let k = (w / ca.abs()).min(tb);
        [ca * k, mid + cb * k]
    };
    let ring = |at: &dyn Fn(P) -> V, mid: f64, size: (f64, f64, f64), flip: bool| -> Vec<Vec<V>> {
        let corner = [45.0_f64, 135.0, 225.0, 315.0];
        let mut all = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            let [p, q] = [i, j].map(|i| (mouth(i).0, mid + mouth(i).1));
            let [a, b] = [p, q].map(|p| out(p, size, mid));
            let mut poly = vec![at([p.0, p.1]), at(a)];
            // Two sides of the face meet between the two points.
            if (a[0] - b[0]).abs() > 1e-9 && (a[1] - b[1]).abs() > 1e-9 {
                let wide = |p: P| (p[0].abs() - size.0).abs() < 1e-9;
                let c = if wide(a) { [a[0], b[1]] } else { [b[0], a[1]] };
                poly.push(at(c));
            }
            poly.extend([at(b), at([q.0, q.1])]);
            if flip {
                poly.reverse();
            }
            all.push(poly);
        }
        assert_eq!(corner.len(), all.iter().filter(|p| p.len() == 5).count());
        all
    };
    let (w, l, end) = (x / 2.0, y / 2.0, y / 2.0 + more);
    let (mid, half) = (l + more / 2.0, more / 4.0);
    let outer = [[-w, l], [w, l], [w, end], [-w, end], [-w, l]];
    let inner = [
        [-1.0, -1.0],
        [1.0, -1.0],
        [1.0, 1.0],
        [-1.0, 1.0],
        [-1.0, -1.0],
    ];
    let inner = inner.map(|[a, b]| [a * half, mid + b * half]);
    let frame = |k: usize| [outer[k - 1], outer[k], inner[k], inner[k - 1]];
    let frame: Vec<[P; 4]> = (1..5).filter(|_| more > 0.0).map(frame).collect();
    let mut low = ring(&|p| [p[0], p[1], 0.0], 0.0, (w, -l, l), true);
    low.extend(frame.iter().map(|p| down(p, 0.0)));
    let mut high = vec![up(&[[-w, -l], [w, -l], [w, l], [-w, l]], z)];
    high.extend(frame.iter().map(|p| up(p, z)));
    let mut s = Shape::default();
    s.plane(Z.map(|x| -x), low);
    s.plane(
        [0.0, -1.0, 0.0],
        ring(&|p| [p[0], -l, p[1]], middle, (w, 0.0, z), false),
    );
    s.plane(
        [1.0, 0.0, 0.0],
        band(&[[w, -l], [w, end]], &[[w, -l], [w, end]], 0.0, z),
    );
    s.plane(
        [-1.0, 0.0, 0.0],
        band(&[[-w, end], [-w, -l]], &[[-w, end], [-w, -l]], 0.0, z),
    );
    s.plane(
        [0.0, 1.0, 0.0],
        band(&[[w, end], [-w, end]], &[[w, end], [-w, end]], 0.0, z),
    );
    s.plane(Z, high);
    if more > 0.0 {
        let back: Vec<P> = inner[..4].iter().rev().copied().collect();
        walls(&mut s, &back, &back, 0.0, z);
    }
    let wall = |i: usize| {
        let j = (i + 1) % n;
        vec![under(i), front(i), front(j), under(j)]
    };
    s.round(d / 2.0, (0..n).map(wall).collect());
    let mut b = s.done();
    let hole = b.faces.last_mut().expect("the hole");
    let half = std::f64::consts::FRAC_1_SQRT_2;
    (hole.axis, hole.origin) = (Some([0.0, -half, half]), Some([0.0; 3]));
    hole.concave = Some(true);
    b
}
