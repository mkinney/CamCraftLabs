//! Blocks and wedges with holes and windows along Z (CamCraftLabs#1291), as B-rep facts with a
//! mesh: strips side by side along X, each with a flat or sloped top and at most one opening. All
//! sizes in mm; every part stands on z = 0.
//! Provenance: our own geometry, with the helpers of `shapes.rs`.
#![allow(dead_code)]

use crate::shapes::{P, Shape, down, rect};
use machinability::brep::Brep;
use machinability::geom::{V, cross, sub, unit};
use std::f64::consts::{FRAC_PI_4, TAU};

#[derive(Clone, Copy)]
pub enum Cut {
    None,
    /// A round hole: its middle and its diameter.
    Hole(P, f64),
    /// A window in the middle of the strip: its sizes along X and Y.
    Window(f64, f64),
}

/// A strip from `x[0]` to `x[1]`, `tall[0]` and `tall[1]` high at these ends.
#[derive(Clone, Copy)]
pub struct Strip {
    pub x: [f64; 2],
    pub tall: [f64; 2],
    pub cut: Cut,
}

/// A strip with a flat top.
pub fn flat(x: [f64; 2], tall: f64, cut: Cut) -> Strip {
    let tall = [tall, tall];
    Strip { x, tall, cut }
}

impl Strip {
    fn height(&self, x: f64) -> f64 {
        let share = (x - self.x[0]) / (self.x[1] - self.x[0]);
        self.tall[0] + share * (self.tall[1] - self.tall[0])
    }

    fn top(&self, p: P) -> V {
        [p[0], p[1], self.height(p[0])]
    }
}

/// The face between a rectangle and a round hole in it, in triangles that all turn left.
fn round_ring(outer: &[P], c: P, r: f64) -> (Vec<P>, Vec<Vec<P>>) {
    let turn = |p: &P| (p[1] - c[1]).atan2(p[0] - c[0]);
    let on = |a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
    let (mut circle, mut ring) = (Vec::new(), Vec::new());
    for (k, a) in outer.iter().enumerate() {
        let b = outer[(k + 1) % 4];
        let (from, span) = (turn(a), (turn(&b) - turn(a)).rem_euclid(TAU));
        let n = 2 * (span / FRAC_PI_4 * 4.0).ceil() as usize;
        let at = |i: usize| on(from + span * i as f64 / n as f64);
        for i in 0..n {
            let corner = if i < n / 2 { *a } else { b };
            ring.push(vec![corner, at(i + 1), at(i)]);
            circle.push(at(i));
        }
        ring.push(vec![*a, b, at(n / 2)]);
    }
    (circle, ring)
}

/// The part that the strips make, `wide` along Y. The strips touch, from left to right.
pub fn strips(strips: &[Strip], wide: f64) -> Brep {
    let y = wide / 2.0;
    let mut s = Shape::default();
    let (mut bottom, mut front, mut back) = (Vec::new(), Vec::new(), Vec::new());
    // The walls of the holes: their middles, in the order of their faces.
    let (mut faces, mut holes) = (0, Vec::new());
    for t in strips {
        let [a, b] = t.x;
        let outer: [P; 4] = [[a, -y], [b, -y], [b, y], [a, y]];
        let mut wall = Vec::new();
        let ring: Vec<Vec<P>> = match t.cut {
            Cut::None => vec![outer.to_vec()],
            Cut::Hole(c, d) => {
                let (circle, ring) = round_ring(&outer, c, d / 2.0);
                wall = circle;
                ring
            }
            Cut::Window(x, y) => {
                let c = (a + b) / 2.0;
                let inner: Vec<P> = rect(x, y).iter().map(|p| [p[0] + c, p[1]]).collect();
                let next = |k: usize| (k + 1) % 4;
                let ring = (0..4).map(|k| vec![outer[k], outer[next(k)], inner[next(k)], inner[k]]);
                let ring = ring.collect();
                wall = inner;
                ring
            }
        };
        let slope = (t.tall[1] - t.tall[0]) / (b - a);
        let top = ring.iter().map(|p| p.iter().map(|q| t.top(*q)).collect());
        s.plane(unit([-slope, 0.0, 1.0]), top.collect());
        faces += 1;
        bottom.extend(ring.iter().map(|p| down(p, 0.0)));
        let quads: Vec<Vec<V>> = (0..wall.len())
            .map(|k| {
                let (p, q) = (wall[k], wall[(k + 1) % wall.len()]);
                vec![[q[0], q[1], 0.0], [p[0], p[1], 0.0], t.top(p), t.top(q)]
            })
            .collect();
        match t.cut {
            Cut::None => {}
            Cut::Hole(c, d) => {
                s.round(d / 2.0, quads);
                holes.push((faces, c));
                faces += 1;
            }
            Cut::Window(..) => {
                for q in quads {
                    s.plane(unit(cross(sub(q[1], q[0]), sub(q[2], q[0]))), vec![q]);
                    faces += 1;
                }
            }
        }
        let ends = [(a, t.tall[0]), (b, t.tall[1])];
        let [low, high] = [-y, y].map(|y| {
            let [(a, ha), (b, hb)] = ends;
            [[a, y, 0.0], [b, y, 0.0], [b, y, hb], [a, y, ha]]
        });
        front.push(low.to_vec());
        back.push(high.into_iter().rev().collect());
    }
    s.plane([0.0, 0.0, -1.0], bottom);
    s.plane([0.0, -1.0, 0.0], front);
    s.plane([0.0, 1.0, 0.0], back);
    // The ends of the part and the steps between the strips.
    let mut upright = |x: f64, left: f64, right: f64| {
        let quad = |z: [f64; 2]| vec![[x, -y, z[0]], [x, y, z[0]], [x, y, z[1]], [x, -y, z[1]]];
        if left > right + 1e-9 {
            s.plane([1.0, 0.0, 0.0], vec![quad([right, left])]);
        } else if right > left + 1e-9 {
            let turned = quad([left, right]).into_iter().rev().collect();
            s.plane([-1.0, 0.0, 0.0], vec![turned]);
        }
    };
    let (mut x, mut tall) = (strips[0].x[0], 0.0);
    for t in strips {
        upright(x, tall, t.tall[0]);
        (x, tall) = (t.x[1], t.tall[1]);
    }
    upright(x, tall, 0.0);
    let mut out = s.done();
    for (face, c) in holes {
        out.faces[face].origin = Some([c[0], c[1], 0.0]);
        out.faces[face].concave = Some(true);
    }
    out
}

/// A plate `x` by `y` by `h` with one opening.
pub fn plate((x, y, h): (f64, f64, f64), cut: Cut) -> Brep {
    strips(&[flat([-x / 2.0, x / 2.0], h, cut)], y)
}
