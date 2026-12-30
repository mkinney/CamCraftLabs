//! The class of CamCraftLabs#1583: shapes on which the polygon library under
//! `camcraft-geometry` leaves the 64-bit integer range.
//!
//! Provenance: our own reading of the public source of `clipper2-rust` 1.2.0
//! (Boost licence), `do_horizontal` and `top_x`. At the end of a level edge the
//! library carries another edge that passes there on to the height of the next
//! point, however far that is. A flat edge times a large height is then more
//! than an `i64` holds: a panic with overflow checks, a wrapped number without.

use camcraft_geometry::geo2d::{Point2, SCALE};

/// The end of the integer range, in lattice units.
const RANGE: f64 = i64::MAX as f64;

/// CamCraft's own limit for a coordinate, in mm (`COORD_LIMIT` in its `geo2d`,
/// which is private). `Loop::new` refuses a point at or past it.
const REFUSED_FROM: f64 = 1e12;

/// True when an edge of these rings, carried over the height of all of them,
/// leaves the integer range. Only then can the library overflow there. False
/// when CamCraft itself refuses one of the points: such rings never get to the
/// library, and the refusal is what the search has to see.
pub fn leaves_the_range(rings: &[&[Point2]]) -> bool {
    let refused = |mm: f64| !mm.is_finite() || mm.abs() >= REFUSED_FROM;
    let units = |mm: f64| (mm * SCALE).round();
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in rings.iter().copied().flatten() {
        if refused(p.x) || refused(p.y) {
            return false;
        }
        lo = lo.min(units(p.y));
        hi = hi.max(units(p.y));
    }
    let height = hi - lo;
    rings.iter().any(|ring| {
        ring.iter().zip(ring.iter().cycle().skip(1)).any(|(a, b)| {
            let (dx, dy) = (units(b.x) - units(a.x), units(b.y) - units(a.y));
            // A level edge is not carried on.
            dy != 0.0 && (dx / dy).abs() * height + units(a.x).abs() >= RANGE
        })
    })
}
