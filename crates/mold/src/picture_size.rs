//! The size of a mold piece in words, for the mold page (split from `picture`, which keeps files
//! under 400 lines). Provenance: our own code.

use crate::catalog::{f2, tr};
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
        Shape::Cylinder { radius, height, .. } => tr!(
            "picture.size.cylinder",
            d = f2(2.0 * radius),
            length = f2(height)
        ),
        Shape::Frustum {
            radius,
            taper_deg,
            length,
            ..
        } => tr!(
            "picture.size.cone",
            d = f2(2.0 * radius),
            end = f2(2.0 * (radius + length * taper_deg.to_radians().tan())),
            length = f2(length)
        ),
        Shape::Sphere { radius, .. } => tr!("picture.size.ball", d = f2(2.0 * radius)),
        Shape::HalfCylinder { .. } | Shape::TaperedBox { .. } => {
            one_half::size(shape).unwrap_or_default()
        }
    }
}
