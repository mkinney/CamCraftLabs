//! The travel that a program needs on each axis, against the machine. The points of an arc that
//! are farthest along an axis count too, not only its end. The units decide what the numbers are:
//! before the program sets them (G20 or G21) only a number that is over the limit in both units is a
//! finding, and the run says that the rest is not checked.
//! Provenance: our own geometry; the travel comes from the machine file.

use std::f64::consts::{FRAC_PI_2, TAU};

use findings::Severity;
use nc_lint::token::Block;

use crate::feed_limit::ArcOf;
use crate::interp::{AXES, Sim};
use crate::motion::plane_axes;

/// Why the numbers of a program with no G20 or G21 are not compared with the machine.
pub const NO_UNITS: &str = "the program moves before it sets its units (G20 or G21), and the facts do not give the units at program start: for these moves feed and travel are compared only with the limit that is the larger number of the two units, and cycle time and collision are not checked";

/// The lowest and the highest X, Y and Z that a move reaches after its start (the end of the move
/// before, which counts there).
pub(crate) fn extents(start: [f64; 6], end: [f64; 6], arc: Option<&ArcOf>) -> [(f64, f64); 3] {
    let mut out = [0, 1, 2].map(|i| (end[i], end[i]));
    let Some(arc) = arc else {
        return out;
    };
    let (a1, a2, _, _, _) = plane_axes(arc.plane);
    let c = arc.centre;
    let from = (start[a2] - c[a2]).atan2(start[a1] - c[a1]);
    let to = (end[a2] - c[a2]).atan2(end[a1] - c[a1]);
    let r = (start[a1] - c[a1]).hypot(start[a2] - c[a2]);
    // The arc as a counter-clockwise turn from `low`.
    let (low, high) = if arc.ccw { (from, to) } else { (to, from) };
    let mut sweep = (high - low).rem_euclid(TAU);
    if sweep < 1e-9 {
        sweep = TAU; // the same point in the plane: a whole circle
    }
    for quarter in 0..4 {
        let angle = f64::from(quarter) * FRAC_PI_2;
        if (angle - low).rem_euclid(TAU) <= sweep {
            let (axis, sign) = [(a1, 1.0), (a2, 1.0), (a1, -1.0), (a2, -1.0)][quarter as usize];
            let v = c[axis] + sign * r;
            out[axis] = (out[axis].0.min(v), out[axis].1.max(v));
        }
    }
    out
}

/// The travel of a program that has not moved.
pub(crate) const NO_SPAN: [(f64, f64); 3] = [(f64::MAX, f64::MIN); 3];

impl Sim<'_> {
    /// Notes a move whose units are not known: the run says so once, at the first of them.
    pub(crate) fn note_units(&mut self, b: &Block) {
        if !self.st.units_set {
            if self.run.moves_without_units == 0 {
                self.run.not_checked.push((b.line, NO_UNITS.to_string()));
            }
            self.run.moves_without_units = self.run.moves.len();
        }
    }

    /// Sets the units (G20 or G21) and turns what is known so far into them.
    pub(crate) fn set_units(&mut self, inch: bool) -> bool {
        let first = !std::mem::replace(&mut self.st.units_set, true);
        let changed = self.st.inch != inch;
        self.st.inch = inch;
        if changed {
            let k = if inch { 1.0 / 25.4 } else { 25.4 };
            for p in self.st.pos.iter_mut().take(3) {
                *p *= k;
            }
            self.st.feed *= k;
            for s in &mut self.span {
                s.0 *= k;
                s.1 *= k;
            }
        }
        if first {
            // The numbers before it may be in the other unit.
            self.span = NO_SPAN;
        }
        changed
    }

    /// Factor from the machine's unit to the numbers of the program. Before the program sets its
    /// units it is the larger one: what is over that limit is over it in inch and in mm.
    pub(crate) fn limit_factor(&self) -> f64 {
        let k = |inch| self.machine.to_program(inch);
        if self.st.units_set {
            k(self.st.inch)
        } else {
            k(false).max(k(true))
        }
    }

    pub(crate) fn track_travel(&mut self, b: &Block, reach: [(f64, f64); 3]) {
        let k = self.limit_factor();
        let travel = [
            self.machine.travel.x,
            self.machine.travel.y,
            self.machine.travel.z,
        ];
        for i in 0..3 {
            let s = &mut self.span[i];
            s.0 = s.0.min(reach[i].0);
            s.1 = s.1.max(reach[i].1);
            let (span, limit) = (s.1 - s.0, travel[i] * k);
            if span > limit && !self.span_flagged[i] {
                self.span_flagged[i] = true;
                let axis = AXES[i];
                self.note_with(
                    b,
                    ["travel.x", "travel.y", "travel.z"][i],
                    "NS-TRAVEL",
                    Severity::WillFail,
                    format!("the program needs more {axis} travel than the machine has"),
                    "positions of the program are further apart than the axis can travel, so no work offset makes it fit",
                    Some((format!("{span:.3} span of {axis}"), format!("{limit:.3} travel"))),
                    Some(format!("move or split the part so that its {axis} extent fits")),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64, z: f64) -> [f64; 6] {
        [x, y, z, 0.0, 0.0, 0.0]
    }

    fn near(got: [(f64, f64); 3], want: [(f64, f64); 3]) {
        for (g, w) in got.iter().zip(want) {
            assert!(
                (g.0 - w.0).abs() < 1e-9 && (g.1 - w.1).abs() < 1e-9,
                "{got:?}"
            );
        }
    }

    fn arc(plane: i64, centre: [f64; 3], ccw: bool) -> Option<ArcOf> {
        Some(ArcOf { plane, centre, ccw })
    }

    #[test]
    fn a_whole_circle_reaches_all_round_its_centre() {
        for ccw in [true, false] {
            let a = arc(170, [50.0, 0.0, 0.0], ccw);
            let e = extents(p(0.0, 0.0, 0.0), p(0.0, 0.0, -1.0), a.as_ref());
            near(e, [(0.0, 100.0), (-50.0, 50.0), (-1.0, -1.0)]);
        }
    }

    #[test]
    fn a_part_of_a_circle_reaches_only_where_it_goes() {
        // Radius 1 about zero, from (1, 0) to (0, 1): the short way, then the long way.
        let (s, e) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0));
        let short = extents(s, e, arc(170, [0.0; 3], true).as_ref());
        near(short, [(0.0, 1.0), (1.0, 1.0), (0.0, 0.0)]);
        let long = extents(s, e, arc(170, [0.0; 3], false).as_ref());
        near(long, [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.0)]);
        near(extents(s, e, None), [(0.0, 0.0), (1.0, 1.0), (0.0, 0.0)]);
    }

    #[test]
    fn an_arc_in_another_plane_reaches_along_its_own_axes() {
        // G18, half a circle from X-1 to X1: it passes Z1 or Z-1.
        let (s, e) = (p(-1.0, 3.0, 0.0), p(1.0, 3.0, 0.0));
        for (ccw, z) in [(true, (0.0, 1.0)), (false, (-1.0, 0.0))] {
            let got = extents(s, e, arc(180, [0.0, 3.0, 0.0], ccw).as_ref());
            assert_eq!(
                (got[1], got[2].0.round(), got[2].1.round()),
                ((3.0, 3.0), z.0, z.1)
            );
        }
    }
}
