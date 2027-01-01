//! An upright bore whose mouth has a round: the wall goes over into the face that it opens on.
//! Provenance: our own code on `stepgen`; the entities are those of ISO 10303-42.

use super::bore::{Frame, back, cross};
use super::{Bore, DOWN, Loop, Work};
use crate::stepgen::{X, Z};

impl Work {
    /// The faces of a bore with a round of the radius `q` at its mouth (0: none), the loop of the
    /// mouth, and that of its other end when it goes right through.
    pub(super) fn round_mouth(&mut self, f: Frame, bore: &Bore, q: f64) -> (Loop, Option<Loop>) {
        let [t, r] = bore.wall[bore.wall.len() - 1];
        let inner = self.round_edge(f, t, r);
        let through = self.bore(f, bore, inner.clone());
        if q == 0.0 {
            return (inner.0, through);
        }
        let outer = self.round_edge(f, t + q, r + q);
        let torus = self.s.torus(f.at(t, 0.0), f.out, f.x, r + q, q);
        // The seam goes a quarter of a turn, from the wall to the face.
        let (turn, start) = (cross(f.out, f.x), f.x.map(|x| -x));
        let middle = f.at(t, r + q);
        let seam = self.s.arc(inner.1, outer.1, middle, turn, start, q);
        let mut edge: Loop = vec![(seam, true)];
        edge.extend(&outer.0);
        edge.push((seam, false));
        edge.extend(back(&inner.0));
        // The material is inside the tube of the torus.
        let face = self.s.face(torus, true, &edge);
        self.faces.push(face);
        (outer.0, through)
    }

    /// Such a bore upright in a part, from its top or its bottom.
    pub(super) fn rounded(&mut self, at: [f64; 2], bore: &Bore, q: f64, from_top: bool) {
        let out = if from_top { Z } else { DOWN };
        let o = [at[0], at[1], 0.0];
        let (mouth, through) = self.round_mouth(Frame { o, out, x: X }, bore, q);
        let (near, far) = if from_top {
            (&mut self.top, &mut self.bottom)
        } else {
            (&mut self.bottom, &mut self.top)
        };
        near.push(back(&mouth));
        far.extend(through);
    }
}
