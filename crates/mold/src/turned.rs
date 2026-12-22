//! Tells if a step in the wall stands on another copy of its face too: its two points are turned
//! about the pull axis onto the copy, and the wall is measured there (CamCraftLabs#967). So the
//! answer does not depend on where the samples found the step on each copy.
//! Provenance: our own geometry; the ray test is machinability's.

use crate::repeat::{COPY_MM, Polar};
use machinability::geom::{Mesh, Sample, V, add, cross, dot, len, scale, sub, unit};

/// The wall at a turned point is the same when it differs by at most this (mm, for the flat
/// triangles of a curved face) plus CHANGE_PART of the change of the step (our own choice).
const WALL_TOL_MM: f64 = 0.1;
/// With both ends off by this share the change itself is off by a quarter, as for other places.
const CHANGE_PART: f64 = 0.125;

/// The pull axis through the middle of the part, with two directions across it.
pub(crate) struct Axis {
    mid: V,
    pull: V,
    e1: V,
    e2: V,
}

impl Axis {
    pub(crate) fn new(mid: V, pull: V) -> Axis {
        let e0 = if dot(pull, [1.0, 0.0, 0.0]).abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let e1 = unit(sub(e0, scale(pull, dot(e0, pull))));
        let e2 = cross(pull, e1);
        Axis { mid, pull, e1, e2 }
    }

    /// A point about the axis: (distance from it, height along it, angle around it).
    pub(crate) fn polar(&self, p: V) -> Polar {
        let v = sub(p, self.mid);
        let h = dot(v, self.pull);
        let w = sub(v, scale(self.pull, h));
        (len(w), h, f64::atan2(dot(w, self.e2), dot(w, self.e1)))
    }

    /// The direction `v` turned about the axis by `angle`.
    fn turn(&self, v: V, angle: f64) -> V {
        let (sin, cos) = angle.sin_cos();
        let along = scale(self.pull, dot(v, self.pull));
        let across = sub(v, along);
        let side = cross(self.pull, across);
        add(along, add(scale(across, cos), scale(side, sin)))
    }

    /// True when the step between `ends`, each a sample with its wall in mm, is found again on
    /// `faces` when it is turned by `angle`: both ends stand there, on the same walls.
    pub(crate) fn repeats(
        &self,
        mesh: &Mesh,
        ends: &[(Sample, f64); 2],
        angle: f64,
        faces: &[usize],
    ) -> bool {
        let tol = WALL_TOL_MM + CHANGE_PART * (ends[0].1 - ends[1].1).abs();
        ends.iter().all(|(sm, wall)| {
            let p = add(self.mid, self.turn(sub(sm.p, self.mid), angle));
            wall_at(mesh, p, self.turn(sm.n, angle), faces).is_some_and(|t| (t - wall).abs() <= tol)
        })
    }
}

/// The length of the ray into the part from `p`, against the outward direction `n`, where the
/// surface within COPY_MM of `p` is one of `faces`. `Field::wall` asks more of a wall, but the step
/// that is compared passed that, and at its limits the flat triangles of a copy decide by chance.
fn wall_at(mesh: &Mesh, p: V, n: V, faces: &[usize]) -> Option<f64> {
    let inward = scale(n, -1.0);
    let (near, k) = mesh.hit(add(p, scale(n, COPY_MM)), inward)?;
    if near > 2.0 * COPY_MM || !faces.contains(&mesh.tris.get(k)?.face) {
        return None;
    }
    let start = near - COPY_MM + 1e-3;
    let (wall, _) = mesh.hit(add(p, scale(inward, start)), inward)?;
    Some(wall + 1e-3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::Field;
    use machinability::reader::load;

    /// The 16 flutes of the cup of CamCraftLabs#966 stand 22.5 degrees apart.
    #[test]
    fn a_step_repeats_on_the_next_flute_only() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/mold/solidcraft/");
        let brep = load(&format!("{root}fluted_cup.brep.json")).unwrap();
        let mesh = Mesh::from_brep(&brep);
        let field = Field::compute(&mesh, 3.0);
        let axis = Axis::new(scale(add(mesh.lo, mesh.hi), 0.5), [0.0, 0.0, 1.0]);
        let walls = field.of_face(68).into_iter();
        let walls = walls.filter_map(|i| field.wall(i).map(|t| (field.samples[i], t)));
        let walls: Vec<(Sample, f64)> = walls.collect();
        let thin = *walls.iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        let thick = *walls.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        assert!(thick.1 - thin.1 > 1.0);
        let flutes: Vec<usize> = (38..=68).step_by(2).collect();
        let gap = 22.5_f64.to_radians();
        let found = |ends, angle, faces: &[usize]| axis.repeats(&mesh, &ends, angle, faces);
        for k in 0..16 {
            assert!(found([thin, thick], f64::from(k) * gap, &flutes), "{k}");
        }
        // Between two flutes, on another face, and with half the change there is no such step.
        assert!(!found([thin, thick], 0.5 * gap, &flutes));
        assert!(!found([thin, thick], gap, &[68]));
        let half = (thick.0, (thin.1 + thick.1) / 2.0);
        assert!(!found([thin, half], gap, &flutes));
    }
}
