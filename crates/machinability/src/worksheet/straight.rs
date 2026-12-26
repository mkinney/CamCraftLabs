//! The part laid along its own sides (CamCraftLabs#1357): the Make it page measures along the axes of
//! the file, so a part at an angle is turned straight about the vertical axis first. The findings
//! keep the places of the drawing.
//! Provenance: our own geometry on the part's own frame (frame.rs).

use super::Line;
use super::tools::size;
use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::directions::six_axes;
use crate::frame::{fold, seen};
use crate::geom::{V, dot};
use crate::text::{t, tr};

/// A smaller angle (in radians) is rounding: the part lies straight.
const STRAIGHT: f64 = 1e-9;
/// The steps in 1 mm: the points and directions of the turned part are whole numbers of them.
const GRID: f64 = 1e9;
/// From this angle on (in degrees) the page says it; a smaller one would read as 0.
const SAY: f64 = 0.005;

/// How the part lies in the file.
pub struct Straight {
    /// The part turned straight; none when it lies straight.
    pub part: Option<Brep>,
    /// Its own direction as [`Brep::frame`] gives it, or square to that: the one within 45 degrees
    /// of the X axis, for the smallest turn. None when it lies straight.
    frame: Option<V>,
}

impl Straight {
    pub fn of(brep: &Brep) -> Straight {
        let angle = brep.frame().map(|[c, s, _]| fold(s.atan2(c)));
        let angle = angle.filter(|a| a.abs() > STRAIGHT);
        let frame = angle.map(|a| [a.cos(), a.sin(), 0.0]);
        Straight {
            part: frame.map(|f| laid(brep, f)),
            frame,
        }
    }

    /// The six sides of the part, as directions of the file.
    pub fn sides(&self) -> Vec<V> {
        let back = self.frame.map(|[c, s, z]| [c, -s, z]);
        six_axes().into_iter().map(|d| seen(back, d)).collect()
    }

    /// The setups of `a`, which was made with [`Straight::sides`], as sides of the straight part.
    pub fn turn_setups(&self, a: &mut Analysis) {
        if self.frame.is_none() {
            return;
        }
        for p in &mut a.setup_plan {
            let d = seen(self.frame, p.direction);
            let near = |x: &V, y: &V| dot(*x, d).total_cmp(&dot(*y, d));
            // Exactly along an axis, with no rounding of the turn.
            p.direction = six_axes().into_iter().max_by(near).unwrap_or(d);
        }
    }

    /// The line that says how to turn the part before anything is programmed.
    pub fn line(&self) -> Option<Line> {
        let [c, s, _] = self.frame?;
        // Back to straight: the other way round.
        let angle = -s.atan2(c).to_degrees();
        let text = || tr!("worksheet.start.angle", angle = size(angle));
        (angle.abs() >= SAY).then(|| Line::new(text(), t("worksheet.start.angle.why")))
    }
}

/// The part with every point and direction seen in `frame`, without the rounding of the turn: a side
/// of exactly 40 mm is one again, and no limit of the page is passed by the last digit.
fn laid(brep: &Brep, frame: V) -> Brep {
    let to = |v: V| seen(Some(frame), v).map(|x| (x * GRID).round() / GRID);
    let mut out = brep.clone();
    for f in &mut out.faces {
        f.vertices.iter_mut().for_each(|v| *v = to(*v));
        f.normal = to(f.normal);
        f.origin = f.origin.map(to);
        f.axis = f.axis.map(to);
    }
    for e in &mut out.edges {
        [e.a, e.b, e.mid] = [e.a, e.b, e.mid].map(to);
        e.normals = e.normals.map(|n| n.map(to));
    }
    out
}
