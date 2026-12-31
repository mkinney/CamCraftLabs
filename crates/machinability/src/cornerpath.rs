//! The walls round a corner in the plane across its edge, and where the middle of a round tool can
//! be that touches them (cornerroom.rs).
//! Provenance: our own plane geometry: lines and circles, and the points where they cross.

use std::f64::consts::{PI, TAU};

/// Lengths below this are nothing, in mm.
pub const TINY: f64 = 1e-6;

pub type P = [f64; 2];

pub fn dot2(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// `a + k b`.
pub fn plus(a: P, k: f64, b: P) -> P {
    [a[0] + k * b[0], a[1] + k * b[1]]
}

pub fn size(a: P) -> f64 {
    a[0].hypot(a[1])
}

pub fn apart(a: P, b: P) -> f64 {
    size(plus(a, -1.0, b))
}

/// One wall, cut by the plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A flat wall that looks to `normal`.
    Line { a: P, b: P, normal: P },
    /// A round wall: the angle where it starts and how far it goes on from there, counterclockwise.
    /// Hollow: its middle lies in the open.
    Arc {
        centre: P,
        radius: f64,
        from: f64,
        sweep: f64,
        hollow: bool,
    },
    /// A place on another surface.
    Point(P),
}

fn on(centre: P, radius: f64, angle: f64) -> P {
    let (s, c) = angle.sin_cos();
    [centre[0] + radius * c, centre[1] + radius * s]
}

impl Shape {
    pub fn ends(&self) -> [P; 2] {
        match *self {
            Shape::Line { a, b, .. } => [a, b],
            Shape::Arc {
                centre,
                radius,
                from,
                sweep,
                ..
            } => [on(centre, radius, from), on(centre, radius, from + sweep)],
            Shape::Point(p) => [p, p],
        }
    }

    /// The place on the wall that is nearest to `c`.
    pub fn nearest(&self, c: P) -> P {
        match *self {
            Shape::Line { a, b, .. } => {
                let d = plus(b, -1.0, a);
                let t = dot2(plus(c, -1.0, a), d) / dot2(d, d);
                plus(a, t.clamp(0.0, 1.0), d)
            }
            Shape::Arc {
                centre,
                radius,
                from,
                sweep,
                ..
            } => {
                let out = plus(c, -1.0, centre);
                let angle = out[1].atan2(out[0]);
                if (angle - from).rem_euclid(TAU) <= sweep {
                    return on(centre, radius, angle);
                }
                let [a, b] = self.ends();
                if apart(a, c) < apart(b, c) { a } else { b }
            }
            Shape::Point(p) => p,
        }
    }

    /// The way that the wall looks to at its end number `k`.
    pub fn normal_at(&self, k: usize) -> Option<P> {
        match *self {
            Shape::Line { normal, .. } => Some(normal),
            Shape::Arc {
                centre,
                radius,
                hollow,
                ..
            } => {
                let side = if hollow { -radius } else { radius };
                let out = plus(self.ends()[k], -1.0, centre);
                Some([out[0] / side, out[1] / side])
            }
            Shape::Point(_) => None,
        }
    }

    /// The path of the middle of a tool of radius `r` along the wall, without its ends.
    pub fn path(&self, r: f64) -> Option<Path> {
        match *self {
            Shape::Line { a, normal, .. } => Some(Path::Line {
                normal,
                at: dot2(normal, a) + r,
            }),
            Shape::Arc {
                centre,
                radius,
                hollow,
                ..
            } => {
                let radius = if hollow { radius - r } else { radius + r };
                (radius > 0.0).then_some(Path::Circle { centre, radius })
            }
            Shape::Point(_) => None,
        }
    }

    /// The hollow round that has the flat from `a` to `b` as a chord which spans `turn`.
    pub fn round(a: P, b: P, normal: P, turn: f64) -> Shape {
        let (sin, cos) = (turn / 2.0).sin_cos();
        let radius = apart(a, b) / 2.0 / sin;
        let half = plus(a, 0.5, plus(b, -1.0, a));
        let centre = plus(half, radius * cos, normal);
        let angle = |p: P| (p[1] - centre[1]).atan2(p[0] - centre[0]);
        let sweep = (angle(b) - angle(a)).rem_euclid(TAU);
        let (from, sweep) = if sweep <= PI {
            (angle(a), sweep)
        } else {
            (angle(b), TAU - sweep)
        };
        Shape::Arc {
            centre,
            radius,
            from,
            sweep,
            hollow: true,
        }
    }

    /// True when a flat wall stands between the corner and `c`.
    pub fn hides(&self, c: P) -> bool {
        let Shape::Line { a, b, .. } = *self else {
            return false;
        };
        if size(a) < TINY || size(b) < TINY {
            return false;
        }
        let left = |o: P, d: P, p: P| d[0] * (p[1] - o[1]) > d[1] * (p[0] - o[0]);
        let d = plus(b, -1.0, a);
        left([0.0; 2], c, a) != left([0.0; 2], c, b) && left(a, d, [0.0; 2]) != left(a, d, c)
    }
}

/// Where the middle of a tool that touches a wall can be.
#[derive(Debug, Clone, Copy)]
pub enum Path {
    /// The points `p` with `normal . p = at`.
    Line {
        normal: P,
        at: f64,
    },
    Circle {
        centre: P,
        radius: f64,
    },
}

impl Path {
    /// The point of the path that is nearest to the corner.
    pub fn foot(&self) -> Option<P> {
        match *self {
            Path::Line { normal, at } => Some([at * normal[0], at * normal[1]]),
            Path::Circle { centre, radius } => {
                let l = size(centre);
                (l > TINY).then(|| plus(centre, -radius / l, centre))
            }
        }
    }

    /// How near to the corner the path comes.
    pub fn off(&self) -> f64 {
        match self {
            Path::Line { at, .. } => at.abs(),
            Path::Circle { centre, radius } => (size(*centre) - radius).abs(),
        }
    }
}

/// Where the middle of a tool that touches both walls can be.
pub fn both(a: &Path, b: &Path) -> [Option<P>; 2] {
    match (*a, *b) {
        (Path::Line { normal, at }, Path::Line { normal: n, at: far }) => {
            let d = normal[0] * n[1] - normal[1] * n[0];
            let c = [
                (at * n[1] - far * normal[1]) / d,
                (far * normal[0] - at * n[0]) / d,
            ];
            [(d.abs() > 1e-9).then_some(c), None]
        }
        (Path::Line { normal, at }, Path::Circle { centre, radius })
        | (Path::Circle { centre, radius }, Path::Line { normal, at }) => {
            crossing(normal, at, centre, radius)
        }
        (
            Path::Circle { centre, radius },
            Path::Circle {
                centre: o,
                radius: s,
            },
        ) => {
            // The points on both circles lie on a line across the way between the middles.
            let to = plus(o, -1.0, centre);
            let l = size(to);
            if l < TINY {
                return [None; 2];
            }
            let normal = [to[0] / l, to[1] / l];
            let at = dot2(normal, centre) + (l * l + radius * radius - s * s) / (2.0 * l);
            crossing(normal, at, centre, radius)
        }
    }
}

/// The two points of a circle on the line of the points `p` with `normal . p = at`.
fn crossing(normal: P, at: f64, centre: P, radius: f64) -> [Option<P>; 2] {
    let off = at - dot2(normal, centre);
    let half = radius * radius - off * off;
    if half < 0.0 {
        return [None; 2];
    }
    let foot = plus(centre, off, normal);
    let along = [-normal[1], normal[0]];
    [1.0, -1.0].map(|s| Some(plus(foot, s * half.sqrt(), along)))
}
