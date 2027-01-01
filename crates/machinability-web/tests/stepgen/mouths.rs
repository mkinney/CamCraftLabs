//! A block with an upright round hole through it, with or without a countersink, whose top is level,
//! sloped or round, as STEP text (CamCraftLabs#1617). The rim is a B-spline, as for
//! [`super::sloped`]. Our own code; the entities are those of ISO 10303-42.

use super::lids::Lid;
use super::sloped::{Along, angles};
use super::{P, Step, X, Y, Z};

/// The hole goes along z through (MID, MID) of a block 2 MID wide.
pub const MID: f64 = 15.0;
/// The height of the top over the axis of the hole.
const HIGH: f64 = 30.0;

/// The top of the block.
#[derive(Debug, Clone, Copy)]
pub enum Top {
    /// It rises along x by this angle, in degrees; 0 is level.
    Slope(f64),
    /// It is a round bar along y of this radius; the hole is this far beside its crest.
    Bar(f64, f64),
    /// It is level, and the mouth of the hole is rounded with this radius: no countersink.
    Round(f64),
    /// It rises as a slope does, by the first angle, and the mouth is a part of a round of the second
    /// radius that is tangent to the hole. The round starts the third length under the top, at the
    /// axis, and runs out through the top: no countersink.
    Shallow(f64, f64, f64),
    /// It rises as a slope does, by the first angle, and the mouth is a hollow dish: a part of a ball
    /// of the second radius about the axis of the hole, which is wider than the hole. The dish starts
    /// the third length under the top, at the axis: no countersink.
    Dish(f64, f64, f64),
}

/// The hole and its mouth.
#[derive(Debug, Clone, Copy)]
pub struct Mouth {
    pub r: f64,
    pub top: Top,
    /// The included angle of the countersink in degrees, and its width where it is narrowest.
    pub sink: Option<(f64, f64)>,
    pub along: Along,
}

impl Top {
    /// The height at `x` from the axis of the hole, and its slope there.
    fn at(self, x: f64) -> (f64, f64) {
        match self {
            Top::Slope(deg) | Top::Shallow(deg, ..) | Top::Dish(deg, ..) => {
                let steep = deg.to_radians().tan();
                (HIGH + steep * x, steep)
            }
            Top::Bar(r, off) => {
                let half = |x: f64| (r * r - (x + off).powi(2)).sqrt();
                (HIGH + half(x) - half(0.0), -(x + off) / half(x))
            }
            Top::Round(_) => (HIGH, 0.0),
        }
    }
}

/// The radius of the rim at the angle `t`, and its change with `t`, for a cone that has the radius
/// `r` at the height `low` and widens by `k` for each mm.
fn rim(top: Top, (r, low, k): (f64, f64, f64), t: f64) -> (f64, f64) {
    let (sin, cos) = t.sin_cos();
    let mut far = r;
    for _ in 0..40 {
        let (z, steep) = top.at(far * cos);
        let step = (far - r - k * (z - low)) / (1.0 - k * steep * cos);
        far -= step;
        if step.abs() < 1e-14 {
            break;
        }
    }
    let steep = top.at(far * cos).1;
    (far, -k * steep * far * sin / (1.0 - k * steep * cos))
}

/// The same as [`rim`] for a round of the radius `round` that starts at the height `low`, tangent to
/// a hole of the radius `r`. Not a number where the round does not reach the top.
fn shallow_rim(top: Top, (r, low, round): (f64, f64, f64), t: f64) -> (f64, f64) {
    let (sin, cos) = t.sin_cos();
    let mut far = r;
    for _ in 0..200 {
        let up = top.at(far * cos).0 - low;
        let next = r + up * up / (round + (round * round - up * up).sqrt());
        let step = next - far;
        far = next;
        if step.abs() < 1e-14 {
            break;
        }
    }
    let (z, steep) = top.at(far * cos);
    let up = z - low;
    let k = up / (round * round - up * up).sqrt();
    let good = up > 0.0 && k * steep.abs() < 0.9;
    let far = if good { far } else { f64::NAN };
    (far, -k * steep * far * sin / (1.0 - k * steep * cos))
}

/// The same as [`rim`] for a ball of the radius `ball` that starts at the height `low` on a hole of
/// the radius `r`. Not a number where the lower half of the ball does not reach the top.
fn dish_rim(top: Top, (r, low, ball): (f64, f64, f64), t: f64) -> (f64, f64) {
    let (sin, cos) = t.sin_cos();
    let middle = low + (ball * ball - r * r).sqrt();
    let mut far = r;
    for _ in 0..200 {
        let down = middle - top.at(far * cos).0;
        let next = (ball * ball - down * down).sqrt();
        let step = next - far;
        far = next;
        if step.abs() < 1e-14 {
            break;
        }
    }
    let (z, steep) = top.at(far * cos);
    let k = (middle - z) / far;
    let good = z > low && z < middle && k * steep.abs() < 0.9;
    let far = if good { far } else { f64::NAN };
    (far, -k * steep * far * sin / (1.0 - k * steep * cos))
}

impl Mouth {
    /// The width of a dish where it is narrowest; None when it does not come out of the top inside
    /// the block all round the hole.
    pub fn dish(&self) -> Option<f64> {
        let Top::Dish(_, ball, deep) = self.top else {
            return None;
        };
        let turns = (0..360).map(|i| f64::from(i).to_radians());
        let far = turns.map(|t| dish_rim(self.top, (self.r, HIGH - deep, ball), t).0);
        let far: Vec<f64> = far.collect();
        let fits = far.iter().all(|x| *x < MID - 1.0);
        fits.then(|| far.into_iter().fold(f64::MAX, f64::min) - self.r)
    }

    /// The angle in degrees by which the round of a shallow mouth turns at most; None when it does
    /// not come out of the top inside the block all round the hole.
    pub fn turn(&self) -> Option<f64> {
        let Top::Shallow(_, round, deep) = self.top else {
            return None;
        };
        let mut most = 0.0_f64;
        for i in 0..360 {
            let t = f64::from(i).to_radians();
            let far = shallow_rim(self.top, (self.r, HIGH - deep, round), t).0;
            if far.is_nan() || far > MID - 1.0 {
                return None;
            }
            let up = self.top.at(far * t.cos()).0 - HIGH + deep;
            most = most.max((up / round).asin().to_degrees());
        }
        Some(most)
    }

    /// The height where the cone starts and how much it widens for each mm; None when the cone does
    /// not come out of the top inside the block.
    pub fn cone(&self) -> Option<(f64, f64)> {
        let (included, width) = self.sink?;
        let k = (included / 2.0).to_radians().tan();
        let turns = || (0..180).map(|i| f64::from(i).to_radians() * 2.0);
        let least = |low: f64| {
            let far = turns().map(|t| rim(self.top, (self.r, low, k), t).0);
            far.fold(
                f64::MAX,
                |a, b| if b.is_finite() { a.min(b) } else { f64::MIN },
            )
        };
        // The deeper it starts, the wider the rim.
        let (mut deep, mut high) = (0.5, HIGH + 1.0);
        for _ in 0..60 {
            let low = (deep + high) / 2.0;
            let far = least(low);
            if far > self.r + width || far < 0.0 {
                deep = low;
            } else {
                high = low;
            }
        }
        let low = (deep + high) / 2.0;
        let far = turns().map(|t| rim(self.top, (self.r, low, k), t));
        let fits = far
            .into_iter()
            .all(|(r, _)| r.is_finite() && r > 0.0 && r < MID - 1.0);
        let steep = turns().all(|t| k * self.top.at(MID * t.cos()).1 * t.cos() < 0.97);
        (fits && steep && (least(low) - self.r - width).abs() < 1e-6).then_some((low, k))
    }

    /// The highest point of the top.
    fn highest(&self) -> f64 {
        let ends = [-MID, 0.0, MID].map(|x| self.top.at(x).0);
        let crest = match self.top {
            Top::Bar(_, off) if off < MID => self.top.at(-off).0,
            _ => HIGH,
        };
        ends.into_iter().fold(crest, f64::max)
    }

    /// The faces of the hole and its mouth, the edge of the mouth on the top, and that on the
    /// bottom.
    fn hole(&self, s: &mut Step) -> (Vec<usize>, usize, usize) {
        let r = self.r;
        let on = |far: f64, z: f64| [MID + far, MID, z];
        let centre = |z: f64| [MID, MID, z];
        let start = s.vertex(on(r, 0.0));
        let bottom = s.arc(start, start, centre(0.0), Z, X, r);
        let cone = self.cone();
        let around = |seam, high, low| [(seam, true), (high, true), (seam, false), (low, false)];
        let mut faces = Vec::new();
        let (mut from, mut ring) = (start, bottom);
        let low = match self.top {
            Top::Round(round) => Some(HIGH - round),
            Top::Shallow(_, _, deep) | Top::Dish(_, _, deep) => Some(HIGH - deep),
            _ => cone.map(|c| c.0),
        };
        if let Some(low) = low {
            let end = s.vertex(on(r, low));
            let edge = s.arc(end, end, centre(low), Z, X, r);
            let (seam, wall) = (s.line(start, end), s.cylinder(centre(0.0), Z, X, r));
            faces.push(s.face(wall, false, &around(seam, edge, bottom)));
            (from, ring) = (end, edge);
        }
        if let Top::Round(round) = self.top {
            let end = s.vertex(on(r + round, HIGH));
            let edge = s.arc(end, end, centre(HIGH), Z, X, r + round);
            let middle = on(r + round, HIGH - round);
            let seam = s.arc(from, end, middle, Y, [-1.0, 0.0, 0.0], round);
            let tube = s.torus(centre(HIGH - round), Z, X, r + round, round);
            faces.push(s.face(tube, true, &around(seam, edge, ring)));
            return (faces, edge, bottom);
        }
        // The rim: on the cone, or on the wall of the hole itself.
        let (low, k) = cone.unwrap_or((0.0, 0.0));
        let at = |t: f64| {
            let (far, more) = match self.top {
                Top::Shallow(_, round, deep) => shallow_rim(self.top, (r, HIGH - deep, round), t),
                Top::Dish(_, ball, deep) => dish_rim(self.top, (r, HIGH - deep, ball), t),
                _ => rim(self.top, (r, low, k), t),
            };
            let (sin, cos) = t.sin_cos();
            let (z, steep) = self.top.at(far * cos);
            let dx = more * cos - far * sin;
            let way = [dx, more * sin + far * cos, steep * dx];
            ([MID + far * cos, MID + far * sin, z], way)
        };
        let speed = |t: f64| at(t).1.iter().map(|x| x * x).sum::<f64>().sqrt();
        let points: Vec<(P, P)> = angles(speed, self.along)
            .into_iter()
            .map(|(t, dt)| {
                let (p, way) = at(t);
                (p, way.map(|x| x * dt))
            })
            .collect();
        let end = s.vertex(points[0].0);
        let edge = s.smooth_ring(end, &points);
        if let Top::Shallow(_, round, deep) = self.top {
            let low = HIGH - deep;
            let middle = on(r + round, low);
            let seam = s.arc(from, end, middle, Y, [-1.0, 0.0, 0.0], round);
            let tube = s.torus(centre(low), Z, X, r + round, round);
            faces.push(s.face(tube, true, &around(seam, edge, ring)));
            return (faces, edge, bottom);
        }
        if let Top::Dish(_, ball, deep) = self.top {
            let middle = centre(HIGH - deep + (ball * ball - r * r).sqrt());
            let seam = s.arc(from, end, middle, [0.0, -1.0, 0.0], X, ball);
            let side = s.ball_surface(middle, ball);
            faces.push(s.face(side, false, &around(seam, edge, ring)));
            return (faces, edge, bottom);
        }
        let seam = s.line(from, end);
        let side = match self.sink {
            Some((included, _)) => s.cone(centre(low), Z, X, r, (included / 2.0).to_radians()),
            None => s.cylinder(centre(0.0), Z, X, r),
        };
        faces.push(s.face(side, false, &around(seam, edge, ring)));
        (faces, edge, bottom)
    }

    /// The part with `lids` over the hole, `gap` over the highest point of the top. The wall of the
    /// hole is face 0.
    pub fn text(&self, lids: &[Lid], gap: f64) -> String {
        let mut s = Step::new();
        let (mut faces, rim, bottom) = self.hole(&mut s);
        let wide = 2.0 * MID;
        let xy = [[0.0, 0.0], [wide, 0.0], [wide, wide], [0.0, wide]];
        let low = xy.map(|q| s.vertex([q[0], q[1], 0.0]));
        let high = xy.map(|q| s.vertex([q[0], q[1], self.top.at(q[0] - MID).0]));
        let next = |i: usize| (i + 1) % 4;
        let under = [0, 1, 2, 3].map(|i| s.line(low[i], low[next(i)]));
        let up = [0, 1, 2, 3].map(|i| s.line(low[i], high[i]));
        let over = [0, 1, 2, 3].map(|i| match self.top {
            Top::Bar(r, off) if i % 2 == 0 => {
                let o = [MID - off, xy[i][1], HIGH - (r * r - off * off).sqrt()];
                let axis = if i == 0 { Y } else { [0.0, -1.0, 0.0] };
                s.arc(high[i], high[next(i)], o, axis, X, r)
            }
            _ => s.line(high[i], high[next(i)]),
        });
        let top = match self.top {
            Top::Bar(r, off) => {
                let o = [MID - off, 0.0, HIGH - (r * r - off * off).sqrt()];
                s.cylinder(o, Y, X, r)
            }
            Top::Slope(deg) | Top::Shallow(deg, ..) | Top::Dish(deg, ..) => {
                let (sin, cos) = deg.to_radians().sin_cos();
                s.plane(high[0].1, [-sin, 0.0, cos], Y)
            }
            Top::Round(_) => s.plane(high[0].1, Z, Y),
        };
        let outer = over.map(|e| (e, true));
        faces.push(s.face_with_holes(top, true, &[&outer, &[(rim, false)]]));
        let floor = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
        let outer: Vec<(usize, bool)> = under.iter().rev().map(|e| (*e, false)).collect();
        faces.push(s.face_with_holes(floor, true, &[&outer, &[(bottom, true)]]));
        let normals = [[0.0, -1.0, 0.0], X, Y, [-1.0, 0.0, 0.0]];
        for i in 0..4 {
            let side = s.plane(low[i].1, normals[i], Z);
            let around = [
                (under[i], true),
                (up[next(i)], true),
                (over[i], false),
                (up[i], false),
            ];
            faces.push(s.face(side, true, &around));
        }
        // A loose body is a solid of its own: a whole ring is alone in its shell.
        let z = self.highest() + gap;
        let loose: Vec<Vec<usize>> = lids.iter().map(|lid| lid.faces(&mut s, z)).collect();
        let all = std::iter::once(&faces).chain(&loose);
        let all: Vec<&[usize]> = all.map(Vec::as_slice).collect();
        s.solids(&all)
    }
}
