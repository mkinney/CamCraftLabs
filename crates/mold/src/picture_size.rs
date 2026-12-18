//! The size of a mold piece in words, for the mold page (split from `picture`, which keeps files
//! under 400 lines). Provenance: our own code.

use crate::make_runner_shape as one_half;
use crate::shape::Shape;

/// The size of a solid in words, mm.
pub fn size(shape: &Shape) -> String {
    match *shape {
        Shape::Box { min, max } => format!(
            "{:.2} x {:.2} x {:.2}",
            max[0] - min[0],
            max[1] - min[1],
            max[2] - min[2]
        ),
        Shape::Cylinder { radius, height, .. } => {
            format!("dia. {:.2}, length {:.2}", 2.0 * radius, height)
        }
        Shape::Frustum {
            radius,
            taper_deg,
            length,
            ..
        } => format!(
            "dia. {:.2} to {:.2}, length {:.2}",
            2.0 * radius,
            2.0 * (radius + length * taper_deg.to_radians().tan()),
            length
        ),
        Shape::Sphere { radius, .. } => format!("ball dia. {:.2}", 2.0 * radius),
        Shape::HalfCylinder { .. } | Shape::TaperedBox { .. } => {
            one_half::size(shape).unwrap_or_default()
        }
    }
}
