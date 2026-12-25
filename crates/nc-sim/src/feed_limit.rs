//! Highest speed of each linear axis on one feed move, for the per-axis feed limits.
//! Provenance: our own geometry (the speed of an axis is the path feed times the
//! direction cosine of that axis); the limits come from the machine file.

use std::f64::consts::TAU;

use crate::motion::plane_axes;

/// An arc of a feed move: its plane (170, 180, 190), centre and direction.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ArcOf {
    pub plane: i64,
    pub centre: [f64; 3],
    pub ccw: bool,
}

/// An upper bound of the speed of X, Y and Z on a feed move at `feed` along the path.
///
/// A straight move: `feed * |d_i| / L` (exact). An arc: the two axes of the plane may
/// reach the whole feed somewhere on the arc, so their bound is `feed`; the normal axis
/// of a helix gets `feed * |d_n| / sqrt(d_n² + (r·θ)²)` with one turn at most (more turns
/// make the path longer and the normal speed lower, so the bound still holds).
/// A move of no length has no axis speed.
pub(crate) fn axis_speeds(
    start: [f64; 6],
    end: [f64; 6],
    arc: Option<ArcOf>,
    feed: f64,
) -> [f64; 3] {
    let d = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let Some(arc) = arc else {
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if len <= 0.0 {
            return [0.0; 3];
        }
        return d.map(|di| feed * di.abs() / len);
    };
    let (a1, a2, an, _, _) = plane_axes(arc.plane);
    let c = arc.centre;
    let (s1, s2) = (start[a1] - c[a1], start[a2] - c[a2]);
    let (e1, e2) = (end[a1] - c[a1], end[a2] - c[a2]);
    let r = (s1 * s1 + s2 * s2).sqrt();
    let turn = e2.atan2(e1) - s2.atan2(s1);
    let mut sweep = (if arc.ccw { turn } else { -turn }).rem_euclid(TAU);
    if sweep < 1e-12 {
        sweep = TAU; // the same point in the plane: a whole circle
    }
    let along = r * sweep;
    let mut out = [0.0; 3];
    if r > 0.0 {
        out[a1] = feed;
        out[a2] = feed;
    }
    let helix = (d[an] * d[an] + along * along).sqrt();
    if helix > 0.0 {
        out[an] = feed * d[an].abs() / helix;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{ArcOf, axis_speeds};
    use std::f64::consts::{PI, TAU};

    fn p(x: f64, y: f64, z: f64) -> [f64; 6] {
        [x, y, z, 0.0, 0.0, 0.0]
    }

    fn g17(ccw: bool) -> Option<ArcOf> {
        Some(ArcOf {
            plane: 170,
            centre: [0.0; 3],
            ccw,
        })
    }

    #[test]
    fn a_straight_move_splits_the_feed_by_direction() {
        let v = axis_speeds(p(0.0, 0.0, 0.0), p(3.0, 0.0, -4.0), None, 100.0);
        assert!((v[0] - 60.0).abs() < 1e-9 && v[1] == 0.0 && (v[2] - 80.0).abs() < 1e-9);
        // A plunge is all Z.
        let v = axis_speeds(p(1.0, 1.0, 1.0), p(1.0, 1.0, -1.0), None, 300.0);
        assert_eq!(v, [0.0, 0.0, 300.0]);
    }

    #[test]
    fn a_move_of_no_length_has_no_axis_speed() {
        assert_eq!(
            axis_speeds(p(1.0, 2.0, 3.0), p(1.0, 2.0, 3.0), None, 300.0),
            [0.0; 3]
        );
    }

    #[test]
    fn a_quarter_helix_bounds_z_by_its_arc_length() {
        // G3 from (1,0) to (0,1), radius 1: a quarter turn, π/2 long; Z drops 1.
        let v = axis_speeds(p(1.0, 0.0, 0.0), p(0.0, 1.0, -1.0), g17(true), 100.0);
        assert_eq!(v[..2], [100.0, 100.0]);
        let want = 100.0 / (1.0 + (PI / 2.0).powi(2)).sqrt();
        assert!((v[2] - want).abs() < 1e-9, "{v:?}");
        // The same ends clockwise: three quarters of a turn, so Z is slower.
        let cw = axis_speeds(p(1.0, 0.0, 0.0), p(0.0, 1.0, -1.0), g17(false), 100.0);
        let want = 100.0 / (1.0 + (1.5 * PI).powi(2)).sqrt();
        assert!((cw[2] - want).abs() < 1e-9, "{cw:?}");
    }

    #[test]
    fn a_whole_helical_turn_is_one_circle_long() {
        // A helix entry: back to the same XY point, 0.05 lower, radius 0.2.
        let v = axis_speeds(p(0.2, 0.0, 0.0), p(0.2, 0.0, -0.05), g17(true), 300.0);
        let want = 300.0 * 0.05 / (0.05f64.powi(2) + (0.2 * TAU).powi(2)).sqrt();
        assert!((v[2] - want).abs() < 1e-9 && v[2] < 15.0, "{v:?}");
    }

    #[test]
    fn a_flat_arc_in_g18_moves_x_and_z_not_y() {
        let arc = Some(ArcOf {
            plane: 180,
            centre: [0.0; 3],
            ccw: true,
        });
        let v = axis_speeds(p(1.0, 0.0, 0.0), p(0.0, 0.0, 1.0), arc, 50.0);
        assert_eq!(v, [50.0, 0.0, 50.0]);
    }
}
