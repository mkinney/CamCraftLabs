//! The part as its setups stand it (CamCraftLabs#1642). The part's own frame and its stock block are found
//! about the vertical axis (frame.rs). When every setup is from the right or the left, or every one from the
//! front or the back, that axis is not the Z axis of the file: the part is looked at with that side up, so
//! that its rating is the same as that of the part really rotated so.
//! Provenance: our own geometry.

use crate::brep::Brep;
use crate::frame;
use crate::geom::{V, dot};
use std::borrow::Cow;

/// A direction this close to an axis of the file lies along it.
const ALONG: f64 = 0.9999;

pub(crate) struct Stand<'a> {
    /// The axis of the file that is vertical in the setups: 0, 1 or 2.
    up: usize,
    /// The part with that axis along Z.
    laid: Cow<'a, Brep>,
    /// Its own horizontal direction, as `laid` has it.
    frame: Option<V>,
}

fn laid(up: usize, v: V) -> V {
    [v[(up + 1) % 3], v[(up + 2) % 3], v[up]]
}

fn back(up: usize, v: V) -> V {
    let mut out = [0.0; 3];
    (out[(up + 1) % 3], out[(up + 2) % 3], out[up]) = (v[0], v[1], v[2]);
    out
}

impl<'a> Stand<'a> {
    /// The part for setups from `directions`. As it lies in the file, unless all of them lie along X or all
    /// of them along Y.
    pub fn new(brep: &'a Brep, directions: &[V]) -> Stand<'a> {
        let along = |k: &usize| directions.iter().all(|d| d[*k].abs() > ALONG);
        let side = (0..2).find(along).filter(|_| !directions.is_empty());
        let part = side.map_or(Cow::Borrowed(brep), |up| {
            let mut part = brep.clone();
            for f in &mut part.faces {
                f.vertices.iter_mut().for_each(|v| *v = laid(up, *v));
                f.normal = laid(up, f.normal);
                f.axis = f.axis.map(|v| laid(up, v));
                f.origin = f.origin.map(|v| laid(up, v));
            }
            Cow::Owned(part)
        });
        Stand {
            up: side.unwrap_or(2),
            frame: part.frame(),
            laid: part,
        }
    }

    /// The axis that is vertical in the setups, in the directions of the file.
    pub fn up(&self) -> V {
        back(self.up, [0.0, 0.0, 1.0])
    }

    /// [`Brep::frame`], in the directions of the file.
    pub fn frame(&self) -> Option<V> {
        self.frame.map(|f| back(self.up, f))
    }

    /// The direction `d` of the file, turned about the vertical axis into the part's own frame. It keeps the
    /// names of the axes of the file.
    pub fn seen(&self, d: V) -> V {
        back(self.up, frame::seen(self.frame, laid(self.up, d)))
    }

    /// [`Brep::stock_faces`].
    pub fn stock_faces(&self) -> Vec<bool> {
        self.laid.stock_faces()
    }

    /// [`Brep::square_walls`], in the directions of the file.
    pub fn square_walls(&self) -> Vec<V> {
        let walls = self.laid.square_walls().into_iter();
        walls.map(|n| back(self.up, n)).collect()
    }

    /// The part's own directions, the vertical one last, with their axis of the file; none without a frame.
    pub fn axes(&self) -> Option<[(V, usize); 3]> {
        let [c, s, _] = self.frame?;
        let own = [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]];
        let at = |k: usize| (back(self.up, own[k]), (self.up + 1 + k) % 3);
        Some([at(0), at(1), at(2)])
    }
}

/// What a direction across the tool direction `d` is measured from: the part's own `frame` (from
/// [`Stand::frame`]) when it lies across `d`, else the vertical axis of the file.
pub(crate) fn reference(frame: Option<V>, d: V) -> V {
    let is_across = |f: &V| f[2].abs() > 1e-9 && dot(*f, d).abs() < 1e-6;
    if d[2].abs() >= 0.9 {
        frame.unwrap_or([1.0, 0.0, 0.0])
    } else {
        frame.filter(is_across).unwrap_or([0.0, 0.0, 1.0])
    }
}
