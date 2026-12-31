//! A drilling square to an upright bore that comes out in the wall of that bore, or goes on through
//! it to the far side: from the side x = 0 of a block, or from the skin of a round bar. And a slot
//! along a side with a step in it.
//! Provenance: our own code on `stepgen`.

use super::more::turned_round;
use super::{Bore, Loop, Vertex, Work, ring};
use crate::stepgen::{P, X, Y, Z};

/// The part and where its two holes are.
#[derive(Clone, Debug)]
pub struct Crossed {
    /// The block; for a bar only its height counts.
    pub size: P,
    /// The radius of a round bar about Z. The drilling comes from its side x < 0.
    pub bar: Option<f64>,
    /// The upright bore.
    pub at: [f64; 2],
    pub bore: Bore,
    pub from_top: bool,
    /// The drilling: its radius, its height, and how far its axis passes beside that of the bore.
    pub r: f64,
    pub z: f64,
    pub off: f64,
    /// The piece of the wall of the bore (a cylinder) that it comes out in; `None`: it passes the bore
    /// and goes right through the part.
    pub piece: Option<usize>,
    pub through: bool,
}

/// The STEP text of the part.
pub fn crossed(c: &Crossed) -> String {
    let mut w = Work::new(c.bar.unwrap_or(0.0));
    let (r, y0, z0) = (c.r, c.at[1] + c.off, c.z);
    // Right-handed about +x, from +y.
    let y = move |a: f64| y0 + r * a.cos();
    let round = |x: f64| [x, y0, z0];
    // Where the drilling meets an upright cylinder, before its axis (-1) or behind it (1).
    let on = |w: &mut Work, middle: [f64; 2], radius: f64, side: f64| -> (Loop, Vertex) {
        let half = move |a: f64| (radius * radius - (y(a) - middle[1]).powi(2)).sqrt();
        let at = move |a: f64| [middle[0] + side * half(a), y(a), z0 + r * a.sin()];
        w.mouth(&at, &move |a| {
            let dy = -r * a.sin();
            let dx = -side * (y(a) - middle[1]) * dy / half(a);
            [dx, dy, r * a.cos()]
        })
    };
    let outer = |w: &mut Work, side: f64| match c.bar {
        Some(bar) => on(w, [0.0; 2], bar, side),
        None => {
            let x = if side < 0.0 { 0.0 } else { c.size[0] };
            let (e, v) = ring(&mut w.s, round(x), X, Y, r);
            (vec![(e, true)], v)
        }
    };
    let surface = w.s.cylinder(round(0.0), X, Y, r);
    let first = outer(&mut w, -1.0);
    let mut last = None;
    if let Some(k) = c.piece {
        let wide = c.bore.wall[k][1];
        let into = on(&mut w, c.at, wide, -1.0);
        w.tunnel(surface, &first, &into);
        let mut loops = vec![turned_round(&into.0)];
        if c.through {
            let (from, to) = (on(&mut w, c.at, wide, 1.0), outer(&mut w, 1.0));
            w.tunnel(surface, &from, &to);
            loops.push(from.0);
            last = Some(to);
        }
        w.drilled_into = (k, loops);
    } else {
        let to = outer(&mut w, 1.0);
        w.tunnel(surface, &first, &to);
        last = Some(to);
    }
    let last = last.map(|l| turned_round(&l.0));
    if c.bar.is_some() {
        w.skin.push(first.0);
        w.skin.extend(last);
    } else {
        w.left.push(first.0);
        w.right.extend(last);
    }
    // The seams lie beside the drilling.
    w.upright_from(c.at, &c.bore, c.from_top, Y);
    match c.bar {
        Some(bar) => w.bar_from_y(bar, c.size[2]),
        None => w.block(c.size, 0.0, false),
    }
    w.s.text(&w.faces)
}

impl Work {
    /// The outside of a round bar about Z, its seam at +y.
    fn bar_from_y(&mut self, r: f64, high: f64) {
        let ends = [[0.0; 3], [0.0, 0.0, high]];
        let rings = ends.map(|o| ring(&mut self.s, o, Z, Y, r));
        let seam = self.s.line(rings[0].1, rings[1].1);
        let surface = self.s.cylinder(ends[0], Z, Y, r);
        let round: Loop = vec![
            (rings[0].0, true),
            (seam, true),
            (rings[1].0, false),
            (seam, false),
        ];
        let cuts = std::mem::take(&mut self.skin);
        self.side(surface, round, &cuts);
        self.ends(ends, [vec![(rings[0].0, false)], vec![(rings[1].0, true)]]);
    }
}

/// A block 20 high with an upright slot R5 along x from 20 to 50, `wall` from the side y = 0. That
/// side goes up to x = `near`; from there on it stands 10 mm farther out.
pub fn slot_by_a_step(near: f64, wall: f64) -> String {
    let (mut w, high) = (Work::new(0.0), 20.0);
    w.slot_from([20.0, 50.0], 5.0 + wall, 5.0, [0.0, high]);
    // Counter-clockwise from above.
    let line = [
        [0.0, 0.0],
        [near, 0.0],
        [near, -10.0],
        [70.0, -10.0],
        [70.0, 40.0],
        [0.0, 40.0],
    ];
    let v = [0.0, high].map(|z| line.map(|p| w.s.vertex([p[0], p[1], z])));
    let all = [0, 1, 2, 3, 4, 5];
    let level = [0, 1].map(|k| all.map(|i| w.s.line(v[k][i], v[k][(i + 1) % 6])));
    let up = all.map(|i| w.s.line(v[0][i], v[1][i]));
    for i in all {
        let (a, b) = (line[i], line[(i + 1) % 6]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let far = dx.hypot(dy);
        let along = [dx / far, dy / far, 0.0];
        let plane = w.s.plane(v[0][i].1, [along[1], -along[0], 0.0], along);
        let round = [
            (level[0][i], true),
            (up[(i + 1) % 6], true),
            (level[1][i], false),
            (up[i], false),
        ];
        let face = w.s.face(plane, true, &round);
        w.faces.push(face);
    }
    let [low, top] = level.map(|l| l.map(|e| (e, true)).to_vec());
    w.ends([[0.0; 3], [0.0, 0.0, high]], [turned_round(&low), top]);
    w.s.text(&w.faces)
}
