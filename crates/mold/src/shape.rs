//! The solids that `mold make` cuts into the mold block (CamCraftLabs#234): boxes, cylinders,
//! tapered cylinders (frustums) and spheres, each with a test whether a point lies inside it.
//! The script writer turns each into SolidCraft commands; the void test of the stored mold reads
//! them back to say where the halves must leave empty space. Provenance: our own geometry.

use machinability::geom::{V, add, dot, len, scale, sub};
use serde::Serialize;

/// One solid, in mm, in the part's frame.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Shape {
    /// An axis-aligned box from `min` to `max`.
    Box {
        min: V,
        max: V,
    },
    /// A round cylinder: the centre of its base, a unit axis, radius and height along the axis.
    Cylinder {
        base: V,
        axis: V,
        radius: f64,
        height: f64,
    },
    /// A cylinder whose radius grows by tan(`taper_deg`) per mm along the axis: `radius` at the
    /// base, `radius + length * tan(taper_deg)` at the far end.
    Frustum {
        base: V,
        axis: V,
        radius: f64,
        taper_deg: f64,
        length: f64,
    },
    Sphere {
        center: V,
        radius: f64,
    },
}

impl Shape {
    /// True when `p` lies inside the solid (on its surface counts as inside).
    pub fn contains(&self, p: V) -> bool {
        match *self {
            Shape::Box { min, max } => (0..3).all(|k| p[k] >= min[k] && p[k] <= max[k]),
            Shape::Cylinder {
                base,
                axis,
                radius,
                height,
            } => {
                let (t, r) = along(base, axis, p);
                (0.0..=height).contains(&t) && r <= radius
            }
            Shape::Frustum {
                base,
                axis,
                radius,
                taper_deg,
                length,
            } => {
                let (t, r) = along(base, axis, p);
                (0.0..=length).contains(&t) && r <= radius + t * taper_deg.to_radians().tan()
            }
            Shape::Sphere { center, radius } => len(sub(p, center)) <= radius,
        }
    }

    /// The volume of the solid, in mm3.
    pub fn volume(&self) -> f64 {
        use std::f64::consts::PI;
        match *self {
            Shape::Box { min, max } => (0..3).map(|k| max[k] - min[k]).product(),
            Shape::Cylinder { radius, height, .. } => PI * radius * radius * height,
            Shape::Frustum {
                radius,
                taper_deg,
                length,
                ..
            } => {
                let r1 = radius + length * taper_deg.to_radians().tan();
                PI * length * (radius * radius + radius * r1 + r1 * r1) / 3.0
            }
            Shape::Sphere { radius, .. } => 4.0 / 3.0 * PI * radius.powi(3),
        }
    }

    /// Its area seen along +Z (its shadow on the parting plane), in mm2, for a solid whose axis
    /// is X, Y or Z. A shadow of a tilted solid is not needed by the mold layout.
    pub fn shadow_z(&self) -> f64 {
        use std::f64::consts::PI;
        match *self {
            Shape::Box { min, max } => (max[0] - min[0]) * (max[1] - min[1]),
            Shape::Cylinder {
                axis,
                radius,
                height,
                ..
            } if axis[2].abs() < 0.5 => 2.0 * radius * height,
            Shape::Cylinder { radius, .. } => PI * radius * radius,
            Shape::Frustum {
                radius,
                taper_deg,
                length,
                ..
            } => {
                let r1 = radius + length * taper_deg.to_radians().tan();
                PI * r1.max(radius).powi(2)
            }
            Shape::Sphere { radius, .. } => PI * radius * radius,
        }
    }

    /// The solid moved by `f`, a turn about Z by a multiple of 90 degrees (CamCraftLabs#578): the
    /// points and axes are mapped and a box's corners sorted again.
    pub fn mapped(&self, f: impl Fn(V) -> V) -> Shape {
        match *self {
            Shape::Box { min, max } => {
                let (a, b) = (f(min), f(max));
                Shape::Box {
                    min: [0, 1, 2].map(|k| a[k].min(b[k])),
                    max: [0, 1, 2].map(|k| a[k].max(b[k])),
                }
            }
            Shape::Cylinder {
                base,
                axis,
                radius,
                height,
            } => Shape::Cylinder {
                base: f(base),
                axis: f(axis),
                radius,
                height,
            },
            Shape::Frustum {
                base,
                axis,
                radius,
                taper_deg,
                length,
            } => Shape::Frustum {
                base: f(base),
                axis: f(axis),
                radius,
                taper_deg,
                length,
            },
            Shape::Sphere { center, radius } => Shape::Sphere {
                center: f(center),
                radius,
            },
        }
    }

    /// The smallest axis-aligned box that holds the solid: (min, max).
    pub fn bounds(&self) -> (V, V) {
        match *self {
            Shape::Box { min, max } => (min, max),
            Shape::Sphere { center, radius } => {
                (add(center, [-radius; 3]), add(center, [radius; 3]))
            }
            Shape::Cylinder {
                base,
                axis,
                radius,
                height,
            } => round_bounds(base, axis, radius, radius, height),
            Shape::Frustum {
                base,
                axis,
                radius,
                taper_deg,
                length,
            } => {
                let r1 = radius + length * taper_deg.to_radians().tan();
                round_bounds(base, axis, radius, r1, length)
            }
        }
    }
}

/// Distance along the axis from the base, and distance from the axis.
fn along(base: V, axis: V, p: V) -> (f64, f64) {
    let d = sub(p, base);
    let t = dot(d, axis);
    (t, len(sub(d, scale(axis, t))))
}

/// Bounds of a round solid from `base` along a unit `axis`, radius r0 at the base and r1 at the end.
fn round_bounds(base: V, axis: V, r0: f64, r1: f64, h: f64) -> (V, V) {
    let top = add(base, scale(axis, h));
    let mut lo = [0.0; 3];
    let mut hi = [0.0; 3];
    for k in 0..3 {
        // A circle of radius r square to the axis spans r * sqrt(1 - a_k^2) along world axis k.
        let s = (1.0 - axis[k] * axis[k]).max(0.0).sqrt();
        lo[k] = (base[k] - r0 * s).min(top[k] - r1 * s);
        hi[k] = (base[k] + r0 * s).max(top[k] + r1 * s);
    }
    (lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn containment_and_volume_of_each_solid() {
        let b = Shape::Box {
            min: [0.0; 3],
            max: [2.0, 3.0, 4.0],
        };
        assert!(b.contains([1.0, 1.0, 1.0]) && !b.contains([2.1, 1.0, 1.0]));
        assert!((b.volume() - 24.0).abs() < 1e-12);
        let c = Shape::Cylinder {
            base: [0.0; 3],
            axis: [1.0, 0.0, 0.0],
            radius: 1.0,
            height: 5.0,
        };
        assert!(c.contains([4.0, 0.5, 0.5]) && !c.contains([4.0, 0.8, 0.8]));
        assert!(!c.contains([-0.1, 0.0, 0.0]));
        assert!((c.shadow_z() - 10.0).abs() < 1e-12);
        let f = Shape::Frustum {
            base: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            radius: 1.0,
            taper_deg: 45.0,
            length: 2.0,
        };
        assert!(f.contains([2.9, 0.0, 2.0]) && !f.contains([1.5, 0.0, 0.2]));
        let cone = std::f64::consts::PI * 2.0 * (1.0 + 3.0 + 9.0) / 3.0;
        assert!((f.volume() - cone).abs() < 1e-9);
        let (lo, hi) = f.bounds();
        assert!((lo[0] + 3.0).abs() < 1e-9 && (hi[2] - 2.0).abs() < 1e-9);
        let s = Shape::Sphere {
            center: [0.0; 3],
            radius: 2.0,
        };
        assert!(s.contains([0.0, 1.9, 0.0]) && !s.contains([1.5, 1.5, 0.0]));
    }
}
