//! What the two samples of a wall step read, for the rows of `partial`: the walls measured squarely, and
//! whether two steps are at the same part of the wall (review of CamCraftLabs#1184).
//! Provenance: our own geometry.

use super::Look;
use crate::copies::{square, square_change, walls_of};
use crate::sample::Field;
use machinability::geom::{V, add, scale};
use std::collections::BTreeSet;

/// A ray meets the other side squarely when the cosine of the angle is within this of 1 (rounding).
const SQUARE: f64 = 1e-9;

/// The faces of `field` with a sample whose ray meets a surface that is parallel to the face.
pub(super) fn level(field: &Field) -> BTreeSet<usize> {
    let samples = field.samples.iter().zip(&field.facing);
    let level = samples.filter(|(_, facing)| **facing <= SQUARE - 1.0);
    level.map(|(sm, _)| sm.face).collect()
}

/// Two steps are at the same part of the wall when their walls share more than this part of the smaller
/// of the two changes (our own choice, between two measures). The walls of the fluted cup taper, and
/// some samples of one step at two heights share less than 45 %. Of two steps one above the other, the
/// one ends where the other starts; on arms that differ they were seen to share 38 %.
const PART_SHARE: f64 = 0.4;

/// True for two steps at the same part of the wall. Two steps one above the other on the same arms are
/// not.
pub(super) fn same_part([lo, hi]: [f64; 2], [thin, thick]: [f64; 2]) -> bool {
    hi.min(thick) - lo.max(thin) > (hi - lo).min(thick - thin) * PART_SHARE
}

impl Look<'_> {
    /// The faces that the two samples of a step stand on.
    pub(super) fn faces(&self, s: usize) -> [usize; 2] {
        [self.steps[s].0, self.steps[s].1].map(|i| self.part.2.samples[i].face)
    }

    /// The place of a step: between its two samples.
    pub(super) fn middle(&self, s: usize) -> V {
        let [a, b] = [self.steps[s].0, self.steps[s].1].map(|i| self.part.2.samples[i].p);
        scale(add(a, b), 0.5)
    }

    /// The change of a step, as the samples of a row are compared.
    pub(super) fn change(&self, s: usize) -> f64 {
        square_change(self.part.2, &self.steps[s])
    }

    /// True for two samples whose rays land on a flat face, as those of a ramp over it do. The rays run
    /// along the ramp's normal and are too long (`copies::square`). Those of two samples of the flat
    /// face land on the ramp and are not, and a part whose walls all curve or taper has no flat face
    /// to measure from.
    fn over_flat(&self, s: usize) -> bool {
        let ends = [self.steps[s].0, self.steps[s].1].into_iter();
        let mut back = ends.map(|i| self.part.2.ray[i]);
        back.all(|r| r.is_some_and(|(_, face)| self.level.contains(&face)))
    }

    /// The thinner and the thicker wall of a step, measured squarely to its flat side.
    pub(super) fn walls(&self, s: usize) -> [f64; 2] {
        let step = &self.steps[s];
        let part = if self.over_flat(s) {
            square(self.part.2, step)
        } else {
            1.0
        };
        walls_of(self.part.2, step).map(|w| w * part)
    }
}
