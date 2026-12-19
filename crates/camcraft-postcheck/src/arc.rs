//! Arc geometry in the active plane: centre, start and end radius, and the extreme points of
//! the swept arc. Plane geometry from RS-274/NGC (NIST IR 6556) section 3.5.3; our own code.

/// A point in the plane.
pub type P2 = (f64, f64);

fn dist(a: P2, b: P2) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Start and end radius of a centre-format arc.
pub fn radii(start: P2, end: P2, centre: P2) -> (f64, f64) {
    (dist(start, centre), dist(end, centre))
}

/// The start and end point coincide (within a part of the unit that no control resolves).
pub fn same_point(a: P2, b: P2) -> bool {
    dist(a, b) < 1e-9
}

/// The centre of a radius-format arc (`R` positive: at most a half circle; negative: more),
/// for direction `cw`. `None` when the chord is longer than the diameter or zero.
pub fn centre_from_radius(start: P2, end: P2, r: f64, cw: bool) -> Option<P2> {
    let chord = dist(start, end);
    if chord < 1e-12 || chord > 2.0 * r.abs() + 1e-9 {
        return None;
    }
    let mid = ((start.0 + end.0) / 2.0, (start.1 + end.1) / 2.0);
    let h = (r * r - chord * chord / 4.0).max(0.0).sqrt();
    // Unit normal to the chord, to the left of start -> end.
    let n = (-(end.1 - start.1) / chord, (end.0 - start.0) / chord);
    // A CW arc of at most 180 degrees has its centre to the right of the chord.
    let side = if cw == (r > 0.0) { -1.0 } else { 1.0 };
    Some((mid.0 + side * h * n.0, mid.1 + side * h * n.1))
}

/// The bounding box (min, max) of the arc from `start` to `end` about `centre`, direction `cw`.
/// A start equal to the end is a full circle.
pub fn extents(start: P2, end: P2, centre: P2, cw: bool) -> (P2, P2) {
    let r = dist(start, centre);
    let ang = |p: P2| (p.1 - centre.1).atan2(p.0 - centre.0);
    let (a0, a1) = (ang(start), ang(end));
    let tau = std::f64::consts::TAU;
    // Sweep counter-clockwise from `from` by `span`.
    let (from, mut span) = if cw { (a1, a0 - a1) } else { (a0, a1 - a0) };
    span = span.rem_euclid(tau);
    if same_point(start, end) {
        span = tau;
    }
    let mut lo = (start.0.min(end.0), start.1.min(end.1));
    let mut hi = (start.0.max(end.0), start.1.max(end.1));
    for k in 0..4 {
        let q = f64::from(k) * std::f64::consts::FRAC_PI_2;
        if (q - from).rem_euclid(tau) <= span {
            let p = (centre.0 + r * q.cos(), centre.1 + r * q.sin());
            lo = (lo.0.min(p.0), lo.1.min(p.1));
            hi = (hi.0.max(p.0), hi.1.max(p.1));
        }
    }
    (lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn radius_format_centre() {
        // Quarter circle CCW from (1,0) to (0,1) about the origin, R positive.
        let c = centre_from_radius((1.0, 0.0), (0.0, 1.0), 1.0, false);
        assert!(c.is_some_and(|c| near(c.0, 0.0) && near(c.1, 0.0)));
        let c = centre_from_radius((1.0, 0.0), (0.0, 1.0), 1.0, true);
        assert!(c.is_some_and(|c| near(c.0, 1.0) && near(c.1, 1.0)));
        assert!(centre_from_radius((0.0, 0.0), (3.0, 0.0), 1.0, true).is_none());
    }

    #[test]
    fn extents_of_half_and_full_circles() {
        // CCW half circle from (1,0) to (-1,0): passes (0,1).
        let (lo, hi) = extents((1.0, 0.0), (-1.0, 0.0), (0.0, 0.0), false);
        assert!(near(hi.1, 1.0) && near(lo.1, 0.0));
        // CW from (1,0) to (-1,0): passes (0,-1).
        let (lo, hi) = extents((1.0, 0.0), (-1.0, 0.0), (0.0, 0.0), true);
        assert!(near(lo.1, -1.0) && near(hi.1, 0.0));
        let (lo, hi) = extents((1.0, 0.0), (1.0, 0.0), (0.0, 0.0), true);
        assert!(near(lo.0, -1.0) && near(hi.0, 1.0) && near(lo.1, -1.0) && near(hi.1, 1.0));
    }

    #[test]
    fn radii_differ() {
        let (a, b) = radii((1.0, 0.0), (0.0, 1.001), (0.0, 0.0));
        assert!(near(a, 1.0) && near(b, 1.001));
    }
}
