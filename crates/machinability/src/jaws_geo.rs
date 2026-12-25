//! The local frame and the solid model of the vise jaws (CamCraftLabs#1085): the frame the jaws
//! are built in, and a jaw body as a blank box with its cuts (the step, a relief groove, a V
//! groove). This is the geometry the plugin's script is built from and the overlap check reads; it
//! has no SolidCraft call in it.
//! Provenance: our own geometry; the shapes are those of our own 4 in jaws
//! (mkinney/cam-tools-and-fixtures, fixtures/models).

use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::sizes::square_to;

/// Distances within this (mm) count as touching, not as cutting into the part: the faces of a pair
/// may lie 1e-3 mm off their planes (pair.rs).
pub(crate) const TOUCH: f64 = 2e-3;
/// A piece of a triangle with less than this area (mm2) is only rounding.
const SPECK: f64 = 1e-9;
/// A relief groove is a prism with this many sides inside its cylinder.
const SIDES: u32 = 12;

/// A half space: the points `p` with `dot(normal, p) <= limit`.
type Half = (V, f64);

/// The local frame the jaws are built in: an origin and three world axes (unit, right handed). A
/// local point `p` is the world point `origin + p[0]*x + p[1]*y + p[2]*z`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame {
    pub(crate) origin: V,
    pub(crate) x: V,
    pub(crate) y: V,
    pub(crate) z: V,
}

impl Frame {
    /// The world point `p` in the local frame.
    pub(crate) fn to_local(self, p: V) -> V {
        let d = sub(p, self.origin);
        [dot(d, self.x), dot(d, self.y), dot(d, self.z)]
    }

    /// The rotation that turns the built (world aligned) axes onto this frame, as an axis and an
    /// angle (Euler's theorem): a `solid.move` turns a body about `axis` by `angle` about the
    /// origin, then translates it to `origin`.
    pub(crate) fn axis_angle(&self) -> (V, f64) {
        // The rotation matrix has the frame's axes as its columns: it sends e0 to x, e1 to y, e2
        // to z. `r(i, j)` is row i, column j.
        let (x, y, z) = (self.x, self.y, self.z);
        let r = |i: usize, j: usize| [x, y, z][j][i];
        let trace = r(0, 0) + r(1, 1) + r(2, 2);
        let theta = ((trace - 1.0) / 2.0).clamp(-1.0, 1.0).acos();
        if theta < 1e-7 {
            return ([1.0, 0.0, 0.0], 0.0);
        }
        if (std::f64::consts::PI - theta).abs() < 1e-6 {
            // Half a turn: the axis is the fixed vector, read off the diagonal of the matrix.
            let d = [
                (r(0, 0) + 1.0) / 2.0,
                (r(1, 1) + 1.0) / 2.0,
                (r(2, 2) + 1.0) / 2.0,
            ];
            let i = if d[0] >= d[1] && d[0] >= d[2] {
                0
            } else if d[1] >= d[2] {
                1
            } else {
                2
            };
            let mut k = [0.0; 3];
            k[i] = d[i].max(0.0).sqrt();
            for j in (0..3).filter(|j| *j != i) {
                k[j] = if k[i] > 1e-9 {
                    r(i, j) / (2.0 * k[i])
                } else {
                    0.0
                };
            }
            return (unit(k), std::f64::consts::PI);
        }
        let s = 2.0 * theta.sin();
        let k = [
            (r(2, 1) - r(1, 2)) / s,
            (r(0, 2) - r(2, 0)) / s,
            (r(1, 0) - r(0, 1)) / s,
        ];
        (unit(k), theta)
    }
}

/// A cut out of a jaw blank, in the local frame: a box (the step of the step jaws), a cylinder (a
/// relief groove), or a V wedge (the groove of the V jaws).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Cut {
    Box {
        lo: V,
        hi: V,
    },
    Cyl {
        base: V,
        axis: V,
        radius: f64,
        height: f64,
    },
    /// A V groove: its apex line runs along `axis` through `apex`, it opens towards the fixed jaw
    /// (local `+y`, square to `axis`), and its half angle is `half` in radians.
    Wedge {
        apex: V,
        axis: V,
        half: f64,
    },
}

/// The six sides of a box.
fn sides(lo: V, hi: V) -> Vec<Half> {
    let unit = |i: usize, sign: f64| {
        let mut n = [0.0; 3];
        n[i] = sign;
        n
    };
    (0..3)
        .flat_map(|i| [(unit(i, 1.0), hi[i]), (unit(i, -1.0), -lo[i])])
        .collect()
}

impl Cut {
    /// The half spaces that the cut is the common part of: each cut is convex.
    fn halves(&self) -> Vec<Half> {
        match *self {
            Cut::Box { lo, hi } => sides(lo, hi),
            Cut::Cyl {
                base,
                axis,
                radius,
                height,
            } => {
                let foot = dot(axis, base);
                let mut out = vec![(axis, foot + height), (scale(axis, -1.0), -foot)];
                let (u, v) = square_to(axis);
                let inside = radius * (std::f64::consts::PI / f64::from(SIDES)).cos();
                out.extend((0..SIDES).map(|k| {
                    let turn = f64::from(k) * std::f64::consts::TAU / f64::from(SIDES);
                    let n = add(scale(u, turn.cos()), scale(v, turn.sin()));
                    (n, dot(n, base) + inside)
                }));
                out
            }
            Cut::Wedge { apex, axis, half } => {
                let open = [0.0, 1.0, 0.0];
                let across = cross(axis, open);
                [1.0, -1.0]
                    .map(|side| {
                        let out = scale(across, side * half.cos());
                        let n = sub(out, scale(open, half.sin()));
                        (n, dot(n, apex))
                    })
                    .to_vec()
            }
        }
    }
}

/// The parts of a flat convex outline inside and outside a half space.
fn split(outline: &[V], (n, limit): Half) -> (Vec<V>, Vec<V>) {
    let (mut inside, mut outside) = (Vec::new(), Vec::new());
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let (over_a, over_b) = (dot(n, *a) - limit, dot(n, b) - limit);
        if over_a <= 0.0 {
            inside.push(*a);
        }
        if over_a >= 0.0 {
            outside.push(*a);
        }
        if over_a * over_b < 0.0 {
            let cross = add(*a, scale(sub(b, *a), over_a / (over_a - over_b)));
            inside.push(cross);
            outside.push(cross);
        }
    }
    (inside, outside)
}

/// The area of a flat convex outline.
fn area(outline: &[V]) -> f64 {
    let Some((first, rest)) = outline.split_first() else {
        return 0.0;
    };
    let twice = rest
        .windows(2)
        .map(|w| cross(sub(w[0], *first), sub(w[1], *first)))
        .fold([0.0; 3], add);
    len(twice) / 2.0
}

/// One jaw body in the local frame: a blank box with its cuts taken out of it.
#[derive(Debug, Clone)]
pub(crate) struct Solid {
    pub(crate) lo: V,
    pub(crate) hi: V,
    pub(crate) cuts: Vec<Cut>,
}

impl Solid {
    /// A plain box jaw.
    pub(crate) fn blank(lo: V, hi: V) -> Solid {
        Solid {
            lo,
            hi,
            cuts: Vec::new(),
        }
    }

    /// This box with a cut taken out of it.
    pub(crate) fn cut(mut self, c: Cut) -> Solid {
        self.cuts.push(c);
        self
    }

    /// About how deep the local triangle `t` goes into the jaw's material, more than [`TOUCH`]
    /// inside every side of it; `None` when it does not.
    pub(crate) fn cut_by(&self, t: [V; 3]) -> Option<f64> {
        let beside = |i: usize| {
            t.iter().all(|p| p[i] <= self.lo[i] + TOUCH)
                || t.iter().all(|p| p[i] >= self.hi[i] - TOUCH)
        };
        if (0..3).any(beside) {
            return None;
        }
        let mut inside = t.to_vec();
        for (n, limit) in sides(self.lo, self.hi) {
            inside = split(&inside, (n, limit - TOUCH)).0;
        }
        let mut pieces = vec![inside];
        for cut in &self.cuts {
            let halves = cut.halves();
            let left = pieces.iter().flat_map(|piece| {
                // What lies outside one half space of the cut is left; the rest may be cut.
                let mut rest = piece.clone();
                let mut left = Vec::new();
                for (n, limit) in &halves {
                    let (inside, outside) = split(&rest, (*n, limit + TOUCH));
                    left.push(outside);
                    rest = inside;
                }
                left
            });
            pieces = left.filter(|p| area(p) > SPECK).collect();
        }
        pieces
            .iter()
            .filter(|p| area(p) > SPECK)
            .map(|p| self.deepest(p))
            .reduce(f64::max)
    }

    /// The deepest of an outline's corners, its middle, and the middles between them.
    fn deepest(&self, outline: &[V]) -> f64 {
        let sum = outline.iter().fold([0.0; 3], |s, p| add(s, *p));
        let middle = scale(sum, 1.0 / outline.len() as f64);
        let half = |p: &V| scale(add(*p, middle), 0.5);
        outline
            .iter()
            .flat_map(|p| [*p, half(p)])
            .chain([middle])
            .map(|p| self.depth(p))
            .fold(0.0, f64::max)
    }

    /// How far the local point `p` lies inside the blank box (mm), the depth of an overlap.
    fn depth(&self, p: V) -> f64 {
        (0..3)
            .map(|i| (p[i] - self.lo[i]).min(self.hi[i] - p[i]))
            .fold(f64::MAX, f64::min)
            .max(0.0)
    }
}

#[cfg(test)]
#[path = "jaws_geo_tests.rs"]
mod tests;
