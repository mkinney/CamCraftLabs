//! Sheets with walls that lie on something in the flat, or only just do not (CamCraftLabs#1629): two
//! walls at an inside corner of their floor, and a wall in a slot of its floor whose head is wider than
//! the slot. Our own code and our own shapes.

use super::P;
use super::flats::{Bend, solid};
use super::strips::random;

/// The neutral axis of the default settings, in thicknesses from the inside of a bend.
const K: f64 = 0.445;

/// The flat length of a bend of 90 degrees with no inside radius.
fn bend(t: f64) -> f64 {
    std::f64::consts::FRAC_PI_2 * K * t
}

/// A wall on the side of an arm of the floor.
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    /// The length of the arm, from the outer corner of the floor.
    pub long: f64,
    /// From the inside corner to the wall.
    pub gap: f64,
    /// Its height over the floor.
    pub high: f64,
    /// Whether the outside of its bend is a square corner and not round.
    pub square: bool,
}

/// A floor like an L of thickness `t`, both arms `arm` wide, with a wall on each side of its inside
/// corner: the first along X, the second along Y.
#[derive(Clone, Copy, Debug)]
pub struct Walls {
    pub t: f64,
    pub arm: f64,
    pub walls: [Wall; 2],
}

fn turned(mut f: Vec<P>) -> Vec<P> {
    f.reverse();
    f
}

impl Walls {
    /// The part of the test in `boxes.rs`, `long` and not 100 mm long.
    pub fn like_the_test(long: f64, high: f64) -> Walls {
        let wall = Wall {
            long,
            gap: 10.0,
            high,
            square: false,
        };
        Walls {
            t: 2.0,
            arm: 0.38 * long.min(100.0),
            walls: [wall; 2],
        }
    }

    /// The two sides of the rectangle that both walls cover in the flat; less than 0 when they do not
    /// meet. In the flat the first wall lies at `arm + gap ..` in X and at `arm + bend .. + high` in Y.
    pub fn lap(&self) -> [f64; 2] {
        let [a, b] = self.walls;
        let part = |on: Wall, other: Wall| {
            let end = (bend(self.t) + other.high).min(on.long - self.arm);
            end - on.gap.max(bend(self.t))
        };
        [part(a, b), part(b, a)]
    }

    /// Whether a flat piece is there: Some(false) when a disc of a little more than `t` fits into what
    /// both walls cover, and None close to that limit.
    pub fn is_sheet(&self) -> Option<bool> {
        let [a, b] = self.lap();
        let disc = a.min(b) / 2.0 / self.t;
        (!(0.99..1.08).contains(&disc)).then_some(disc < 1.0)
    }

    pub fn volume(&self) -> f64 {
        let (t, arm) = (self.t, self.arm);
        let [a, b] = self.walls;
        let floor = arm * (a.long + b.long - arm);
        let wall = |w: Wall| {
            let corner = if w.square {
                t
            } else {
                t * std::f64::consts::FRAC_PI_4
            };
            (w.long - arm - w.gap) * (w.high + corner)
        };
        t * (floor + wall(a) + wall(b))
    }

    pub fn step(&self) -> String {
        let (t, arm) = (self.t, self.arm);
        let [a, b] = self.walls;
        let mirror = |p: &P| [p[1], p[0], p[2]];
        let mut low: Vec<P> = vec![[0.0, 0.0, 0.0]];
        // Along the first arm, round the corner and back along the second.
        let rim = |w: Wall, z: f64, out: bool| -> Vec<P> {
            let y = if out { arm + t } else { arm };
            let mut at = vec![[w.long, 0.0, z], [w.long, y, z], [arm + w.gap, y, z]];
            if out {
                at.push([arm + w.gap, arm, z]);
            }
            at
        };
        let round = |z: f64, out: [bool; 2]| -> Vec<P> {
            let mut all = rim(a, z, out[0]);
            all.push([arm, arm, z]);
            all.extend(turned(rim(b, z, out[1])).iter().map(mirror));
            all
        };
        low.extend(round(0.0, [a.square, b.square]));
        let mut top: Vec<P> = vec![[0.0, 0.0, t]];
        top.extend(round(t, [false, false]));
        let mut faces = vec![turned(low), top];
        let mut bends = Vec::new();
        for (i, w) in self.walls.iter().enumerate() {
            let (half, own) = self.half(w);
            let flip = |f: Vec<P>| turned(f.iter().map(mirror).collect());
            faces.extend(half.into_iter().map(|f| if i == 0 { f } else { flip(f) }));
            if w.square {
                continue;
            }
            bends.push(if i == 0 {
                Bend {
                    o: [0.0, arm, t],
                    at: own,
                }
            } else {
                Bend {
                    o: [arm, 0.0, t],
                    at: [3, 2, 1, 0].map(|k| mirror(&own[k])),
                }
            });
        }
        solid(&faces, &bends)
    }

    /// The faces of a wall along X with the rim of its arm, and the corners of its round bend.
    fn half(&self, w: &Wall) -> (Vec<Vec<P>>, [P; 4]) {
        let (t, arm) = (self.t, self.arm);
        let (x0, x1, z, y) = (arm + w.gap, w.long, t + w.high, arm + t);
        // Where the outside of the wall starts, and the end of the sheet at the bend.
        let foot = if w.square { 0.0 } else { t };
        let wide = |y: f64, x: [f64; 2], z: [f64; 2]| -> Vec<P> {
            let xz = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
            xz.map(|q| [q[0], y, q[1]]).to_vec()
        };
        let at = |x: f64, yz: &[[f64; 2]]| yz.iter().map(|q| [x, q[0], q[1]]).collect();
        let bottom: &[[f64; 2]] = if w.square {
            &[[y, 0.0]]
        } else {
            &[[arm, 0.0], [y, t]]
        };
        let mut far = vec![[0.0, 0.0]];
        far.extend(bottom);
        far.extend([[y, z], [arm, z], [arm, t], [0.0, t]]);
        let mut near = vec![[arm, 0.0], [arm, t], [arm, z], [y, z]];
        near.extend(bottom.iter().rev().filter(|q| q[0] > arm));
        let faces = vec![
            wide(0.0, [0.0, x1], [0.0, t]),
            turned(wide(arm, [arm, x0], [0.0, t])),
            wide(arm, [x0, x1], [t, z]),
            turned(wide(y, [x0, x1], [foot, z])),
            vec![[x0, arm, z], [x1, arm, z], [x1, y, z], [x0, y, z]],
            at(x1, &far),
            at(x0, &near),
        ];
        (
            faces,
            [[x1, y, t], [x1, arm, 0.0], [x0, arm, 0.0], [x0, y, t]],
        )
    }

    /// A random one: walls that miss each other, that touch, and that lie on each other.
    pub fn any(seed: &mut u64) -> Walls {
        loop {
            let t = random(seed, 0.8, 3.0);
            let arm = random(seed, 15.0 * t, 60.0);
            let mut wall = |square: bool| {
                let gap = random(seed, 2.0 * t, 15.0 * t);
                // Every third one is very long.
                let far = if random(seed, 0.0, 3.0) < 1.0 {
                    2000.0
                } else {
                    200.0
                };
                Wall {
                    long: arm + gap + random(seed, 10.0 * t, far),
                    gap,
                    high: random(seed, 2.0 * t, 25.0 * t),
                    square,
                }
            };
            let first = wall(false);
            let second = wall(first.high * 1e3 % 2.0 < 1.0);
            let part = Walls {
                t,
                arm,
                walls: [first, second],
            };
            if part.is_sheet().is_some() {
                return part;
            }
        }
    }
}

/// A floor of 100 x 80 x 2 mm with a slot of 40 mm from its back edge to the middle, a wall that stands
/// at the end of the slot on a square bend, and a wall at the front on a round one. The wall in the slot
/// is 36 mm wide up to 12 mm over the floor, and `head` mm wide from there to 32 mm. In the flat it lies
/// in the slot, and what its head has beside the slot lies on the floor beyond the bend.
pub fn wide_head(head: f64) -> String {
    let (t, y, z) = (2.0, 30.0, [14.0, 34.0]);
    let (stem, head) = ([32.0, 68.0], [50.0 - head / 2.0, 50.0 + head / 2.0]);
    let flat = |xy: &[[f64; 2]], z: f64| -> Vec<P> { xy.iter().map(|q| [q[0], q[1], z]).collect() };
    let arms = [
        [100.0, 0.0],
        [100.0, 80.0],
        [70.0, 80.0],
        [70.0, y],
        [stem[1], y],
    ];
    let rest = [
        [stem[0], y],
        [30.0, y],
        [30.0, 80.0],
        [0.0, 80.0],
        [0.0, 0.0],
    ];
    let mut top = arms.to_vec();
    top.extend(rest);
    let mut low = arms.to_vec();
    low.extend([[stem[1], y + t], [stem[0], y + t]]);
    low.extend(rest);
    // The sides of the floor, from `low` to `top`, but not at the two walls.
    let mut faces = vec![turned(flat(&low, 0.0)), flat(&top, t)];
    for (a, b) in [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 4),
        (5, 6),
        (6, 7),
        (7, 8),
        (8, 9),
    ] {
        let (a, b) = (top[a], top[b]);
        let (a, b) = ([a[0], a[1]], [b[0], b[1]]);
        let mut side = vec![
            [a[0], a[1], 0.0],
            [b[0], b[1], 0.0],
            [b[0], b[1], t],
            [a[0], a[1], t],
        ];
        // The two ends of the front wall belong to these sides.
        if a == [100.0, 0.0] {
            side.extend([[100.0, 0.0, 22.0], [100.0, -t, 22.0], [100.0, -t, t]]);
        }
        if b == [0.0, 0.0] {
            side.splice(
                2..3,
                [
                    [0.0, -t, t],
                    [0.0, -t, 22.0],
                    [0.0, 0.0, 22.0],
                    [0.0, 0.0, t],
                ],
            );
        }
        faces.push(side);
    }
    // The front wall.
    faces.push(vec![
        [100.0, 0.0, t],
        [0.0, 0.0, t],
        [0.0, 0.0, 22.0],
        [100.0, 0.0, 22.0],
    ]);
    faces.push(vec![
        [0.0, -t, t],
        [100.0, -t, t],
        [100.0, -t, 22.0],
        [0.0, -t, 22.0],
    ]);
    faces.push(vec![
        [0.0, -t, 22.0],
        [100.0, -t, 22.0],
        [100.0, 0.0, 22.0],
        [0.0, 0.0, 22.0],
    ]);
    let front = Bend {
        o: [0.0, 0.0, t],
        at: [
            [0.0, -t, t],
            [0.0, 0.0, 0.0],
            [100.0, 0.0, 0.0],
            [100.0, -t, t],
        ],
    };
    // The wall in the slot: its outline in X and Z, from its foot on.
    let shape = |foot: f64| {
        [
            [stem[0], foot],
            [stem[1], foot],
            [stem[1], z[0]],
            [head[1], z[0]],
            [head[1], z[1]],
            [head[0], z[1]],
            [head[0], z[0]],
            [stem[0], z[0]],
        ]
    };
    let wall =
        |foot: f64, y: f64| -> Vec<P> { shape(foot).iter().map(|q| [q[0], y, q[1]]).collect() };
    faces.push(wall(t, y));
    faces.push(turned(wall(0.0, y + t)));
    let (inner, outer) = (wall(t, y), wall(0.0, y + t));
    for i in 1..8 {
        let j = (i + 1) % 8;
        let mut side = vec![inner[j], inner[i], outer[i], outer[j]];
        // At the foot of the stem the sheet goes down to the lower side of the floor.
        if i == 1 {
            side.insert(2, [stem[1], y, 0.0]);
        }
        if j == 0 {
            side.insert(0, [stem[0], y, 0.0]);
        }
        faces.push(side);
    }
    solid(&faces, &[front])
}
