//! A solid turned about Z by a multiple of 90 degrees (CamCraftLabs#578), so a gate on another side
//! of the part moves the sprue, the runner and the gate with it. Provenance: our own geometry.

use crate::shape::Shape;
use machinability::geom::V;

impl Shape {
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
}
