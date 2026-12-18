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
    /// The half of a round cylinder on the `side` of the plane through its axis (CamCraftLabs#580,
    /// a half-round runner): `side` is a unit world axis square to `axis`.
    HalfCylinder {
        base: V,
        axis: V,
        radius: f64,
        height: f64,
        side: V,
    },
    /// A box of `size` (along X, along Y) centred on `base`, square to `axis` (+Z or -Z): straight
    /// for the first `flat` mm along the axis, then each side grows by tan(`taper_deg`) per mm up
    /// to `length` (CamCraftLabs#580, a trapezoid runner whose wide side lies on the parting plane).
    TaperedBox {
        base: V,
        axis: V,
        size: [f64; 2],
        flat: f64,
        taper_deg: f64,
        length: f64,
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
            Shape::HalfCylinder {
                base,
                axis,
                radius,
                height,
                side,
            } => {
                let (t, r) = along(base, axis, p);
                (0.0..=height).contains(&t) && r <= radius && dot(sub(p, base), side) >= 0.0
            }
            Shape::TaperedBox {
                base,
                axis,
                size,
                flat,
                taper_deg,
                length,
            } => {
                let t = dot(sub(p, base), axis);
                let grow = (t - flat).max(0.0) * taper_deg.to_radians().tan();
                (0.0..=length).contains(&t)
                    && (p[0] - base[0]).abs() <= size[0] / 2.0 + grow
                    && (p[1] - base[1]).abs() <= size[1] / 2.0 + grow
            }
        }
    }

    /// A tapered box's size at its far end (along X, along Y).
    fn far_size(size: [f64; 2], flat: f64, taper_deg: f64, length: f64) -> [f64; 2] {
        let g = 2.0 * (length - flat).max(0.0) * taper_deg.to_radians().tan();
        [size[0] + g, size[1] + g]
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
            Shape::HalfCylinder { radius, height, .. } => PI * radius * radius * height / 2.0,
            Shape::TaperedBox {
                size,
                flat,
                taper_deg,
                length,
                ..
            } => {
                // The straight part, then the integral of (a + 2kt)(b + 2kt) over the tapered part.
                let (k, l) = (taper_deg.to_radians().tan(), (length - flat).max(0.0));
                let [a, b] = size;
                a * b * length.min(flat)
                    + a * b * l
                    + (a + b) * k * l * l
                    + 4.0 / 3.0 * k * k * l.powi(3)
            }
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
            Shape::HalfCylinder {
                axis,
                radius,
                height,
                side,
                ..
            } if axis[2].abs() < 0.5 && side[2].abs() < 0.5 => radius * height,
            Shape::HalfCylinder {
                axis,
                radius,
                height,
                ..
            } if axis[2].abs() < 0.5 => 2.0 * radius * height,
            Shape::HalfCylinder { radius, .. } => PI * radius * radius / 2.0,
            Shape::TaperedBox {
                size,
                flat,
                taper_deg,
                length,
                ..
            } => {
                let [a, b] = Shape::far_size(size, flat, taper_deg, length);
                a.max(size[0]) * b.max(size[1])
            }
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
            Shape::HalfCylinder {
                base,
                axis,
                radius,
                height,
                side,
            } => Shape::HalfCylinder {
                base: f(base),
                axis: f(axis),
                radius,
                height,
                side: f(side),
            },
            // The axis is +Z or -Z, so a turn keeps it; a quarter turn swaps the X and Y sizes.
            Shape::TaperedBox {
                base,
                axis,
                size,
                flat,
                taper_deg,
                length,
            } => Shape::TaperedBox {
                base: f(base),
                axis: f(axis),
                size: if f([1.0, 0.0, 0.0])[0].abs() < 0.5 {
                    [size[1], size[0]]
                } else {
                    size
                },
                flat,
                taper_deg,
                length,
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
            Shape::HalfCylinder {
                base,
                axis,
                radius,
                height,
                side,
            } => {
                let (mut lo, mut hi) = round_bounds(base, axis, radius, radius, height);
                for k in 0..3 {
                    if side[k] > 0.5 {
                        lo[k] = lo[k].max(base[k]);
                    } else if side[k] < -0.5 {
                        hi[k] = hi[k].min(base[k]);
                    }
                }
                (lo, hi)
            }
            Shape::TaperedBox {
                base,
                axis,
                size,
                flat,
                taper_deg,
                length,
            } => {
                let [a, b] = Shape::far_size(size, flat, taper_deg, length);
                let (a, b) = (a.max(size[0]) / 2.0, b.max(size[1]) / 2.0);
                let z1 = base[2] + axis[2] * length;
                (
                    [base[0] - a, base[1] - b, base[2].min(z1)],
                    [base[0] + a, base[1] + b, base[2].max(z1)],
                )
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

    #[test]
    fn half_cylinder_and_tapered_box() {
        let h = Shape::HalfCylinder {
            base: [0.0; 3],
            axis: [1.0, 0.0, 0.0],
            radius: 1.0,
            height: 4.0,
            side: [0.0, 0.0, -1.0],
        };
        assert!(h.contains([2.0, 0.0, -0.9]) && !h.contains([2.0, 0.0, 0.1]));
        assert!((h.volume() - std::f64::consts::PI * 2.0).abs() < 1e-12);
        let (lo, hi) = h.bounds();
        assert!((lo[2] + 1.0).abs() < 1e-12 && hi[2].abs() < 1e-12 && (hi[1] - 1.0).abs() < 1e-12);
        assert!((h.shadow_z() - 8.0).abs() < 1e-12);
        // 45 deg: 2 x 2 at the base, straight for 1, then 2 more along -Z to 6 x 6.
        let t = Shape::TaperedBox {
            base: [0.0; 3],
            axis: [0.0, 0.0, -1.0],
            size: [2.0, 2.0],
            flat: 1.0,
            taper_deg: 45.0,
            length: 3.0,
        };
        assert!(t.contains([0.9, 0.9, -1.0]) && !t.contains([1.1, 0.0, -0.5]));
        assert!(t.contains([2.9, 0.0, -3.0]) && !t.contains([0.0, 0.0, 0.1]));
        let frustum = 2.0 * (4.0 + 36.0 + 12.0) / 3.0;
        assert!(
            (t.volume() - (4.0 + frustum)).abs() < 1e-9,
            "{}",
            t.volume()
        );
        assert!((t.shadow_z() - 36.0).abs() < 1e-9);
        let (lo, hi) = t.bounds();
        assert!((lo[0] + 3.0).abs() < 1e-9 && (lo[2] + 3.0).abs() < 1e-9 && hi[2].abs() < 1e-9);
    }
}
