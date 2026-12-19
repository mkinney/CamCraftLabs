//! The outside corners of the Round corners fix (CamCraftLabs#614): which sharp outside edges to
//! round with the inside radius plus the wall, and which round outside corners the fix cannot
//! change.
//! Provenance: our own code on the mold crate's corner measure (docs/decisions/614-outside-corner.md).

use machinability::brep::{Brep, Edge};
use machinability::geom::{Mesh, V};
use mold::Check;
use std::collections::BTreeSet;

/// `r` mm rounded up to 0.01 mm.
pub(crate) fn up(r: f64) -> f64 {
    (r * 100.0 - 1e-6).ceil() / 100.0
}

/// The outside corners of the corner rule: the frame of the check, the mesh and the rounded
/// inside corners of the part. None for a casting check or a part without a nominal wall, where
/// the outside corner is not checked.
pub(crate) struct Outsides {
    frame: mold::corner_out::Frame,
    mesh: Mesh,
    corners: Vec<mold::corner_out::Corner>,
    /// The faces of the bosses and the rib sides, the same set as the check: a sharp inside edge
    /// there is a joint, not a corner.
    joints: BTreeSet<usize>,
    /// The most the section across a corner may be, in mm (the rule's ratio times the wall).
    limit: f64,
}

/// What rounding a sharp inside edge leaves behind it.
pub(crate) enum Behind {
    /// A sharp outside edge (a point on it) to round with this radius.
    Sharp(V, f64),
    /// A round outside corner that is too small: after the inside rounding it is a finding. Its
    /// radius in mm, and the radius it needs (the inside radius plus the wall).
    Small(f64, f64),
}

impl Outsides {
    pub(crate) fn of(check: &Check, brep: &Brep) -> Result<Option<Outsides>, String> {
        let Some(wall) = check.nominal_wall.filter(|_| check.cast.is_none()) else {
            return Ok(None);
        };
        let ratio = mold::rules::rules()?.limit("MOLD-CORNER", "outside_section_ratio")?;
        let frame = mold::corner_out::Frame {
            wall,
            pull: check.pull,
            parting: check.parting,
        };
        let mesh = Mesh::from_brep(brep);
        let field = mold::sample::Field::compute(&mesh, check.spacing);
        let joints = mold::corner_out::joints(brep, &field, &mold::bosses::find(brep), check.pull);
        let corners = mold::corner_out::rounded(brep, &mesh, &frame, &joints);
        Ok(Some(Outsides {
            frame,
            mesh,
            corners,
            joints,
            limit: ratio * wall,
        }))
    }

    /// The sharp outside edges, with their radius, of the outside-corner finding that marks
    /// `faces` (its inside roundings and its outside corners).
    pub(crate) fn of_finding(&self, faces: &[usize]) -> Vec<(V, f64)> {
        self.corners
            .iter()
            .filter(|c| {
                c.inside
                    .iter()
                    .chain(&c.outside.faces)
                    .all(|f| faces.contains(f))
            })
            .filter_map(|c| Some((c.outside.edge?, up(c.radius + self.frame.wall))))
            .collect()
    }

    /// The sharp outside edge behind the sharp inside edge `e`, that a rounding of `e` with
    /// `r` makes too thick: its radius is `r` plus the wall. A round outside corner that is
    /// already there is `Small` when the section after the rounding (a right-angled corner) is
    /// over the limit; the fix cannot round it, the feature that makes it must.
    pub(crate) fn behind(&self, brep: &Brep, e: &Edge, r: f64) -> Option<Behind> {
        if e.faces.iter().any(|f| self.joints.contains(f)) {
            return None;
        }
        let o = mold::corner_out::behind_edge(brep, &self.mesh, e, &self.frame)?;
        match o.edge {
            Some(p) => Some(Behind::Sharp(p, up(r + self.frame.wall))),
            None => {
                let section = mold::corner_out::right_section(self.frame.wall, r, o.radius);
                (section > self.limit + 1e-6)
                    .then_some(Behind::Small(o.radius, up(r + self.frame.wall)))
            }
        }
    }
}
