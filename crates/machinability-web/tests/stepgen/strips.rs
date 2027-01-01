//! Strips of sheet with bends, one after the other, each with an inside radius or none and with a
//! round or a square outside (CamCraftLabs#1629). A strip whose outline does not cross itself is bent
//! from one flat piece, by the way it is built. Our own code and our own shapes.

use super::{P, Step, X, Z};

type Q = [f64; 2];
/// A corner of the outline, and the centre of the arc from it to the next one.
type Node = (Q, Option<Q>);

/// A bend: its angle in degrees (more than 0 turns left), its inside radius, and whether the outside
/// of one with no radius is a square corner.
#[derive(Clone, Copy, Debug)]
pub struct Fold {
    pub angle: f64,
    pub radius: f64,
    pub square: bool,
}

/// The flat legs between the bends, measured on the inside.
#[derive(Clone, Debug)]
pub struct Strip {
    pub t: f64,
    pub wide: f64,
    pub legs: Vec<f64>,
    pub folds: Vec<Fold>,
    /// Round holes: the leg, the middle from the start of the leg and from the edge, the radius.
    pub holes: Vec<(usize, Q, f64)>,
}

/// The faces of a hole, and the middle and the edges of each of its mouths.
struct Hole {
    walls: [usize; 2],
    mouths: [(P, Vec<(usize, bool)>); 2],
}

/// A number from `lo` to `hi`, the next one of the row that `seed` starts.
pub fn random(seed: &mut u64, lo: f64, hi: f64) -> f64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    lo + (hi - lo) * ((*seed >> 33) as f64 / (1u64 << 31) as f64)
}

impl Strip {
    /// The outline, counter-clockwise, and where the left side of each leg starts, with its angle.
    fn outline(&self) -> (Vec<Node>, Vec<(Q, f64)>) {
        let t = self.t;
        let step = |p: Q, d: Q, by: f64| [p[0] + d[0] * by, p[1] + d[1] * by];
        let (mut p, mut turn) = ([0.0, 0.0], 0.0f64);
        let along = |turn: f64| [turn.cos(), turn.sin()];
        let left = |turn: f64| [-turn.sin(), turn.cos()];
        // The left side and the right one.
        let mut sides: [Vec<Node>; 2] = [Vec::new(), Vec::new()];
        let both = |p: Q, turn: f64| [p, step(p, left(turn), -t)];
        for (side, q) in sides.iter_mut().zip(both(p, turn)) {
            side.push((q, None));
        }
        let mut starts = Vec::new();
        for (i, leg) in self.legs.iter().enumerate() {
            starts.push((p, turn));
            p = step(p, along(turn), *leg);
            let Some(f) = self.folds.get(i) else {
                for (side, q) in sides.iter_mut().zip(both(p, turn)) {
                    side.push((q, None));
                }
                break;
            };
            let angle = f.angle.to_radians();
            // From the left side to the axis.
            let far = if angle > 0.0 { f.radius } else { -t - f.radius };
            let centre = step(p, left(turn), far);
            let (from, next) = (both(p, turn), turn + angle);
            p = step(centre, left(next), -far);
            for (k, side) in sides.iter_mut().enumerate() {
                let inner = (k == 0) == (angle > 0.0);
                if f.radius == 0.0 && inner {
                    side.push((centre, None));
                } else if f.radius == 0.0 && f.square {
                    let past = t * (angle.abs() / 2.0).tan();
                    side.push((step(from[k], along(turn), past), None));
                } else {
                    side.push((from[k], Some(centre)));
                    side.push((both(p, next)[k], None));
                }
            }
            turn = next;
        }
        let [left, mut out] = sides;
        for i in (0..left.len()).rev() {
            let arc = i.checked_sub(1).and_then(|j| left[j].1);
            out.push((left[i].0, arc));
        }
        (out, starts)
    }

    /// Whether the strip stays clear of itself by a thickness.
    pub fn is_clear(&self) -> bool {
        let (nodes, _) = self.outline();
        let n = nodes.len();
        let mut points: Vec<(usize, Q)> = Vec::new();
        for (i, (a, arc)) in nodes.iter().enumerate() {
            let b = nodes[(i + 1) % n].0;
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            let steps = (long / (0.25 * self.t)).ceil().max(1.0) as usize;
            for s in 0..steps {
                let at = s as f64 / steps as f64;
                let q = [0, 1].map(|k| a[k] + at * (b[k] - a[k]));
                points.push(match arc {
                    Some(c) => {
                        let r = (a[0] - c[0]).hypot(a[1] - c[1]);
                        let far = (q[0] - c[0]).hypot(q[1] - c[1]).max(1e-9);
                        (i, [0, 1].map(|k| c[k] + (q[k] - c[k]) * r / far))
                    }
                    None => (i, q),
                });
            }
        }
        // Along the outline two near points are near; else they are two places of the strip.
        let m = points.len();
        let mut pairs = (0..m).flat_map(|i| (i + 1..m).map(move |j| (i, j)));
        pairs.all(|(i, j)| {
            let ((e, p), (f, q)) = (points[i], points[j]);
            let next = (f - e).min(n - (f - e)) <= 3;
            next || (p[0] - q[0]).hypot(p[1] - q[1]) > 0.9 * self.t
        }) && !self.crosses(&points)
    }

    fn crosses(&self, points: &[(usize, Q)]) -> bool {
        let m = points.len();
        let side = |a: Q, b: Q, c: Q| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        (0..m).any(|i| {
            let (a, b) = (points[i].1, points[(i + 1) % m].1);
            (i + 2..m).filter(|j| (j + 1) % m != i).any(|j| {
                let (c, d) = (points[j].1, points[(j + 1) % m].1);
                side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
            })
        })
    }

    /// The volume, by hand.
    pub fn volume(&self) -> f64 {
        let t = self.t;
        let bend = |f: &Fold| {
            let a = f.angle.abs().to_radians();
            if f.radius == 0.0 && f.square {
                t * t * (a / 2.0).tan()
            } else {
                a * t * (f.radius + t / 2.0)
            }
        };
        let area = t * self.legs.iter().sum::<f64>() + self.folds.iter().map(bend).sum::<f64>();
        let holes = self.holes.iter().map(|h| std::f64::consts::PI * h.2 * h.2);
        area * self.wide - t * holes.sum::<f64>()
    }

    pub fn step(&self) -> String {
        let (nodes, legs) = self.outline();
        let n = nodes.len();
        let mut s = Step::new();
        let holes: Vec<Hole> = self
            .holes
            .iter()
            .map(|h| self.hole(&mut s, &legs, h))
            .collect();
        let level = |s: &mut Step, z: f64| -> (Vec<_>, Vec<usize>) {
            let at: Vec<_> = nodes
                .iter()
                .map(|q| s.vertex([q.0[0], q.0[1], z]))
                .collect();
            let edge = |i: usize| {
                let (a, b) = (at[i], at[(i + 1) % n]);
                let Some(c) = nodes[i].1 else {
                    return s.line(a, b);
                };
                let axis = if turns_left(c, a.1, b.1) {
                    Z
                } else {
                    [0.0, 0.0, -1.0]
                };
                let r = (a.1[0] - c[0]).hypot(a.1[1] - c[1]);
                s.arc(a, b, [c[0], c[1], z], axis, X, r)
            };
            let edges = (0..n).map(edge).collect();
            (at, edges)
        };
        let (low, below) = level(&mut s, 0.0);
        let (high, above) = level(&mut s, self.wide);
        let up: Vec<usize> = (0..n).map(|i| s.line(low[i], high[i])).collect();
        let mut faces = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b) = (low[i].1, low[j].1);
            let round = [
                (below[i], true),
                (up[j], true),
                (above[i], false),
                (up[i], false),
            ];
            faces.push(match nodes[i].1 {
                Some(c) => {
                    let r = (a[0] - c[0]).hypot(a[1] - c[1]);
                    let wall = s.cylinder([c[0], c[1], 0.0], Z, X, r);
                    s.face(wall, turns_left(c, a, b), &round)
                }
                None => {
                    let long = (b[0] - a[0]).hypot(b[1] - a[1]);
                    let wall = s.plane(a, [(b[1] - a[1]) / long, (a[0] - b[0]) / long, 0.0], Z);
                    // The mouths of the holes that open on this side.
                    let on = |q: &P| {
                        let d = [q[0] - a[0], q[1] - a[1]];
                        let (u, v) = ((b[0] - a[0]) / long, (b[1] - a[1]) / long);
                        let along = d[0] * u + d[1] * v;
                        (d[0] * v - d[1] * u).abs() < 1e-6 && along > 0.0 && along < long
                    };
                    let mouths = holes.iter().flat_map(|h| &h.mouths);
                    let mouths = mouths.filter(|m| on(&m.0)).map(|m| m.1.as_slice());
                    let loops: Vec<&[(usize, bool)]> =
                        std::iter::once(round.as_slice()).chain(mouths).collect();
                    s.face_with_holes(wall, true, &loops)
                }
            });
        }
        faces.extend(holes.iter().flat_map(|h| h.walls));
        let bottom = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
        let back: Vec<(usize, bool)> = below.iter().rev().map(|e| (*e, false)).collect();
        faces.push(s.face(bottom, true, &back));
        let top = s.plane([0.0, 0.0, self.wide], Z, X);
        let round: Vec<(usize, bool)> = above.iter().map(|e| (*e, true)).collect();
        faces.push(s.face(top, true, &round));
        s.text(&faces)
    }

    /// The wall of a round hole, in two halves, and its mouths on the left and on the right side.
    fn hole(&self, s: &mut Step, legs: &[(Q, f64)], (leg, at, r): &(usize, Q, f64)) -> Hole {
        let (p, turn) = legs[*leg];
        let (d, n) = (
            [turn.cos(), turn.sin(), 0.0],
            [-turn.sin(), turn.cos(), 0.0],
        );
        let left = [p[0] + at[0] * d[0], p[1] + at[0] * d[1], at[1]];
        let right = [0, 1, 2].map(|k| left[k] - self.t * n[k]);
        let mut rim = |o: P| {
            let ends = [1.0, -1.0].map(|w| s.vertex([0, 1, 2].map(|k| o[k] + w * r * d[k])));
            let half = |s: &mut Step, i: usize| s.arc(ends[i], ends[1 - i], o, n, d, *r);
            (ends, [half(s, 0), half(s, 1)])
        };
        let ((l, a), (m, b)) = (rim(left), rim(right));
        let across = [0, 1].map(|i| s.line(m[i], l[i]));
        let walls = [0, 1].map(|i| {
            let wall = s.cylinder(right, n, d, *r);
            let j = 1 - i;
            let round = [
                (a[i], true),
                (across[j], false),
                (b[i], false),
                (across[i], true),
            ];
            s.face(wall, false, &round)
        });
        Hole {
            walls,
            mouths: [
                (left, vec![(a[1], false), (a[0], false)]),
                (right, vec![(b[0], true), (b[1], true)]),
            ],
        }
    }

    /// A random strip that stays clear of itself: one bend with a round outside, and up to three more,
    /// half of them square.
    pub fn any(seed: &mut u64) -> Strip {
        loop {
            let t = random(seed, 0.8, 3.0);
            let n = random(seed, 1.0, 5.0) as usize;
            let round = random(seed, 0.0, n as f64) as usize;
            let folds = (0..n).map(|i| {
                let way = if random(seed, 0.0, 1.0) < 0.5 {
                    -1.0
                } else {
                    1.0
                };
                let square = i != round && random(seed, 0.0, 1.0) < 0.6;
                let sharp = square || random(seed, 0.0, 1.0) < 0.3;
                let least = if square { 60.0 } else { 20.0 };
                Fold {
                    angle: way * random(seed, least, 150.0),
                    radius: if sharp { 0.0 } else { random(seed, 0.5, 6.0) },
                    square,
                }
            });
            let folds = folds.collect();
            let strip = Strip {
                t,
                wide: random(seed, 12.0 * t, 80.0),
                legs: (0..=n).map(|_| random(seed, 3.0 * t, 60.0)).collect(),
                folds,
                holes: Vec::new(),
            };
            if strip.is_clear() {
                return strip;
            }
        }
    }
}

/// Whether the arc from `a` to `b` about `c` turns left.
fn turns_left(c: Q, a: [f64; 3], b: [f64; 3]) -> bool {
    (a[0] - c[0]) * (b[1] - c[1]) - (a[1] - c[1]) * (b[0] - c[0]) > 0.0
}
