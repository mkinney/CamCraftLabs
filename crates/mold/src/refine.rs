//! Finer samples on the faces where MOLD-WALL-UNIFORM finds a step on a large part, to confirm
//! the step or to remove it (CamCraftLabs#967). The rest of the part keeps the normal samples.
//! Provenance: our own geometry, on the measures of `sample`.

use crate::repeat::same_faces;
use crate::sample::{Field, ball_radius, samples_lean, spacing_at};
use machinability::brep::Brep;
use machinability::geom::{Mesh, Sample, V};
use std::collections::{BTreeMap, BTreeSet};

/// The finer samples are spaced as if the whole part had about this many. At 12000 the fluted cup
/// of CamCraftLabs#966 still shows steps that are not there at 24000.
const FINE_SAMPLES: f64 = 24000.0;
/// The side of the cubes that sort the finer samples (speed only, no effect on a measure).
const CELL_MM: f64 = 5.0;

/// Points in cubes of side `side`, to find the ones near a place without a look at each point.
struct Grid {
    side: f64,
    cells: BTreeMap<(i64, i64, i64), Vec<usize>>,
}

impl Grid {
    fn new(points: impl Iterator<Item = V>, side: f64) -> Grid {
        let mut cells: BTreeMap<_, Vec<usize>> = BTreeMap::new();
        for (i, p) in points.enumerate() {
            cells.entry(cell(p, side)).or_default().push(i);
        }
        Grid { side, cells }
    }

    /// The points in the cubes that a ball of radius `r` about `p` can touch.
    fn around(&self, p: V, r: f64) -> impl Iterator<Item = usize> + '_ {
        let lo = cell([p[0] - r, p[1] - r, p[2] - r], self.side);
        let hi = cell([p[0] + r, p[1] + r, p[2] + r], self.side);
        (lo.0..=hi.0)
            .flat_map(move |x| (lo.1..=hi.1).map(move |y| (x, y)))
            .flat_map(move |(x, y)| self.cells.range((x, y, lo.2)..=(x, y, hi.2)))
            .flat_map(|(_, points)| points.iter().copied())
    }
}

fn cell(p: V, side: f64) -> (i64, i64, i64) {
    let k = |x: f64| (x / side).floor() as i64;
    (k(p[0]), k(p[1]), k(p[2]))
}

/// The measures on finer samples of the faces `stepped`, where a step is found, and of the faces
/// of the same kind and size: the normal samples can miss the step on some copies of a repeated
/// feature (5 of the 16 flutes of the cup). `asked` is the spacing that the caller asked for; no
/// sample is finer. None when there is no such face, or when `field` is as fine already.
pub(crate) fn on_faces(
    brep: &Brep,
    mesh: &Mesh,
    field: &Field,
    asked: f64,
    stepped: &BTreeSet<usize>,
) -> Option<Field> {
    let s = spacing_at(mesh, asked, FINE_SAMPLES);
    if stepped.is_empty() || s >= field.spacing {
        return None;
    }
    let shape = |i: usize| -> Vec<(&str, f64)> {
        let face = brep.faces.get(i);
        face.map(|f| (f.kind.as_str(), f.area))
            .into_iter()
            .collect()
    };
    let like = |i: usize| stepped.iter().any(|&k| same_faces(shape(i), shape(k)));
    let faces: BTreeSet<usize> = (0..brep.faces.len()).filter(|&i| like(i)).collect();
    let all = samples_lean(mesh, s);
    let local = all.iter().filter(|sm| faces.contains(&sm.face));
    let local: Vec<Sample> = local.copied().collect();
    let grid = Grid::new(all.iter().map(|sm| sm.p), CELL_MM);
    // A ball that is no wider than `cap` and touches `p` holds only points within `cap` of `p`.
    let ball =
        |sm: &Sample, cap: f64| ball_radius(sm.p, sm.n, grid.around(sm.p, cap).map(|k| &all[k]));
    Some(Field::measure(mesh, local, s, ball))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cup() -> (Brep, Mesh, Field) {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/mold/solidcraft/");
        let brep = machinability::reader::load(&format!("{root}fluted_cup.brep.json")).unwrap();
        let mesh = Mesh::from_brep(&brep);
        let field = Field::compute(&mesh, 1.0);
        (brep, mesh, field)
    }

    #[test]
    fn a_step_on_one_flute_measures_all_sixteen_again_and_no_other_face() {
        let (brep, mesh, field) = cup();
        let fine = on_faces(&brep, &mesh, &field, 1.0, &BTreeSet::from([68])).unwrap();
        assert!(fine.spacing < 0.51 * field.spacing);
        let faces: BTreeSet<usize> = fine.samples.iter().map(|sm| sm.face).collect();
        assert_eq!(faces, (38..=68).step_by(2).collect());
        // The sorted points give the ball that a look at every point gives.
        let all = crate::sample::samples(&mesh, fine.spacing);
        let points = |v: &[Sample]| v.iter().map(|sm| (sm.face, sm.p)).collect::<Vec<_>>();
        assert_eq!(points(&samples_lean(&mesh, fine.spacing)), points(&all));
        for i in (0..fine.samples.len()).step_by(97) {
            let (sm, cap) = (&fine.samples[i], fine.ray[i].map_or(0.0, |(t, _)| t));
            let every = (2.0 * ball_radius(sm.p, sm.n, &all)).min(cap);
            assert_eq!(fine.ball[i], every, "sample {i}");
        }
    }

    #[test]
    fn no_step_or_fine_enough_samples_need_no_second_look() {
        let (brep, mesh, field) = cup();
        assert!(on_faces(&brep, &mesh, &field, 1.0, &BTreeSet::new()).is_none());
        let wide = Field::compute(&mesh, 3.0);
        assert!(on_faces(&brep, &mesh, &wide, 3.0, &BTreeSet::from([68])).is_none());
    }
}
