//! Folds that only the mesh of a ball has (CamCraftLabs#1617, drill_room.rs). Beside the top point of
//! a dome the mesh has points on the straight lines of the rim of a hole, a little inside the circle
//! of its drill, and triangles there turn over. The true ball tells that its shadow does not end there.
//! Provenance: our own code on school geometry (the shadow of a ball).

use crate::brep::{Brep, Face};
use crate::disc::Solid;
use crate::exact_round;
use crate::geom::V;
use crate::outlines::{GENTLE, Outline};

/// The middle and the radius of the balls of a part, where the file tells them, by the number of
/// their face.
pub struct Balls(Vec<Option<(V, f64)>>);

impl Balls {
    pub fn new(brep: &Brep) -> Balls {
        let ball = |f: &Face| (f.kind == "sphere").then(|| exact_round::ball(brep, f))?;
        Balls(brep.faces.iter().map(ball).collect())
    }

    /// The middle and the radius of the ball `face`.
    pub fn of(&self, face: usize) -> Option<(V, f64)> {
        *self.0.get(face)?
    }

    /// True when `o` is a fold of the mesh of a ball and the shadow of the true ball does not end
    /// there: it ends at the edges of the face and half way up the ball, and both ends of `o` lie
    /// further from there than a step of the mesh. `seen` gives a point in the axes of the look.
    pub fn has_no(&self, o: &Outline, seen: &dyn Fn(V) -> Solid) -> bool {
        let Some(Some((middle, r))) = self.0.get(o.face).filter(|_| o.fold) else {
            return false;
        };
        let half = seen(*middle).level;
        let [a, b] = o.ends.map(|p| (p.level - half) / r);
        a * b > 0.0 && a.abs().min(b.abs()) > GENTLE
    }
}
