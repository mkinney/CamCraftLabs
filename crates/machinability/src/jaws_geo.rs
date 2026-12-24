//! The local frame and the solid model of the vise jaws (CamCraftLabs#1085): the frame the jaws
//! are built in, and a jaw body as a blank box with its cuts (the step, a relief groove, a V
//! groove). This is the geometry the plugin's script is built from and the overlap check reads; it
//! has no SolidCraft call in it.
//! Provenance: our own geometry; the shapes are those of our own 4 in jaws
//! (mkinney/cam-tools-and-fixtures, fixtures/models).

use crate::geom::{V, cross, dot, len, scale, sub, unit};

/// Distances within this (mm) count as touching, not as cutting into the part.
pub(crate) const EPS: f64 = 1e-4;
/// A cut is taken this far past its stated bounds, so a point on a cut counts as cut.
pub(crate) const CUT_EPS: f64 = 1e-3;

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

/// A cut out of a jaw blank: a box (the step of the step jaws), a cylinder (a relief groove), or a
/// V wedge (the groove of the V jaws).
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
    /// A V groove: its apex line runs along `axis` through `apex`, it opens towards `open`
    /// (square to `axis`), and its half angle is `half` in radians.
    Wedge {
        apex: V,
        axis: V,
        open: V,
        half: f64,
    },
}

impl Cut {
    /// Whether the local point `p` lies in this cut; a point on a cut counts as cut.
    pub(crate) fn holds(&self, p: V) -> bool {
        match self {
            Cut::Box { lo, hi } => {
                (0..3).all(|i| p[i] >= lo[i] - CUT_EPS && p[i] <= hi[i] + CUT_EPS)
            }
            Cut::Cyl {
                base,
                axis,
                radius,
                height,
            } => {
                let v = sub(p, *base);
                let along = dot(v, *axis);
                along >= -CUT_EPS
                    && along <= *height + CUT_EPS
                    && len(sub(v, scale(*axis, along))) <= *radius + CUT_EPS
            }
            Cut::Wedge {
                apex,
                axis,
                open,
                half,
            } => {
                let w = sub(p, *apex);
                let perp = sub(w, scale(*axis, dot(w, *axis)));
                let along = dot(perp, *open);
                let across = len(cross(perp, *open));
                along >= 0.0 && across <= along * half.tan() + CUT_EPS
            }
        }
    }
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

    /// Whether the local point `p` lies in the jaw's material: strictly inside the blank, and not
    /// in any cut.
    pub(crate) fn holds(&self, p: V) -> bool {
        let inside = (0..3).all(|i| p[i] > self.lo[i] + EPS && p[i] < self.hi[i] - EPS);
        inside && !self.cuts.iter().any(|c| c.holds(p))
    }

    /// How far the local point `p` lies inside the blank box (mm), the depth of an overlap.
    pub(crate) fn depth(&self, p: V) -> f64 {
        (0..3)
            .map(|i| (p[i] - self.lo[i]).min(self.hi[i] - p[i]))
            .fold(f64::MAX, f64::min)
            .max(0.0)
    }
}

#[cfg(test)]
#[path = "jaws_geo_tests.rs"]
mod tests;
