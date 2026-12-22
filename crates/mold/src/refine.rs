//! The steps in the wall for MOLD-WALL-UNIFORM, and finer samples on the faces where it finds a
//! step on a large part, to confirm the step or to remove it (CamCraftLabs#967). The rest of the
//! part keeps the normal samples.
//! Provenance: our own geometry, on the measures of `sample`.

use crate::repeat::same_faces;
use crate::sample::{Field, WALL_BALL_SHARE, ball_radius, dist, samples_lean, spacing_at};
use crate::topo::cluster_later;
use machinability::brep::Brep;
use machinability::geom::{Mesh, Sample, V, dot};
use std::collections::{BTreeMap, BTreeSet};

/// The finer samples are spaced as if the whole part had about this many. At 12000 the fluted cup
/// of CamCraftLabs#966 still shows steps that are not there at 24000.
const FINE_SAMPLES: f64 = 24000.0;
/// Two wall measures differ when they differ by more than this (mm) plus a tenth of the
/// thinner one (our measuring tolerance, not a design limit).
const STEP_TOL_MM: f64 = 0.1;
/// The side of the cubes that sort the samples (speed only, no effect on a measure).
const CELL_MM: f64 = 5.0;
/// Two samples of one wall have normals within this cosine of each other (about 8 degrees).
const ONE_WALL: f64 = 0.99;
/// Unit vectors within ONE_WALL differ by at most sqrt(2 - 2 x 0.99) = 0.1415.
const NORMAL_REACH: f64 = 0.1415;

/// Points in cubes of side `side`, to find the ones near a place without a look at each point.
struct Grid {
    side: f64,
    cells: BTreeMap<(i64, i64, i64), Vec<usize>>,
}

impl Grid {
    fn new(points: impl Iterator<Item = (usize, V)>, side: f64) -> Grid {
        let mut cells: BTreeMap<_, Vec<usize>> = BTreeMap::new();
        for (i, p) in points {
            cells.entry(cell(p, side)).or_default().push(i);
        }
        Grid { side, cells }
    }

    /// The points in the cubes that a ball of radius `r` about `p` can touch, in no set order.
    fn around(&self, p: V, r: f64) -> Vec<usize> {
        let lo = cell([p[0] - r, p[1] - r, p[2] - r], self.side);
        let hi = cell([p[0] + r, p[1] + r, p[2] + r], self.side);
        let mut out = Vec::new();
        let columns = (hi.0 - lo.0 + 1).saturating_mul(hi.1 - lo.1 + 1);
        if columns > self.cells.len() as i64 {
            for (c, points) in self.cells.range(lo..=hi) {
                if (lo.1..=hi.1).contains(&c.1) && (lo.2..=hi.2).contains(&c.2) {
                    out.extend_from_slice(points);
                }
            }
            return out;
        }
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for (_, points) in self.cells.range((x, y, lo.2)..=(x, y, hi.2)) {
                    out.extend_from_slice(points);
                }
            }
        }
        out
    }
}

fn cell(p: V, side: f64) -> (i64, i64, i64) {
    let k = |x: f64| (x / side).floor() as i64;
    (k(p[0]), k(p[1]), k(p[2]))
}

/// Two samples with a step in the wall between them: (i, j, change, distance).
pub(crate) type Step = (usize, usize, f64, f64);

/// The steepest change of the wall (up to `top` mm thick) seen from each sample of `field`, where
/// it takes less than `taper` times the change. Each sample looks at the later ones; of equal
/// steps, the first one counts.
pub(crate) fn steps(field: &Field, taper: f64, top: f64) -> Vec<Step> {
    let walls: Vec<(usize, f64)> = (0..field.samples.len())
        .filter_map(|i| field.wall(i).filter(|t| *t <= top).map(|t| (i, t)))
        .collect();
    let thin = walls.iter().fold(f64::MAX, |m, w| m.min(w.1));
    let thick = walls.iter().fold(0.0, |m: f64, w| m.max(w.1));
    // The samples by normal, and by place among those of like normal.
    let normal = |a: usize| field.samples[walls[a].0].n;
    let normals = Grid::new((0..walls.len()).map(|a| (a, normal(a))), NORMAL_REACH);
    let place = |a: usize| (a, field.samples[walls[a].0].p);
    let places: BTreeMap<_, Grid> = normals
        .cells
        .iter()
        .map(|(c, group)| (*c, Grid::new(group.iter().map(|&a| place(a)), CELL_MM)))
        .collect();
    let mut out = Vec::new();
    for (a, &(i, ti)) in walls.iter().enumerate() {
        let (pi, ni) = (field.samples[i].p, field.samples[i].n);
        // No step from here is larger than this, so none is farther away than `taper` times it.
        let most = (ti - thin).max(thick - ti);
        if most <= STEP_TOL_MM {
            continue;
        }
        let mut best: Option<Step> = None;
        let (x, y, z) = cell(ni, NORMAL_REACH);
        let near = places
            .range((x - 1, y - 1, z - 1)..=(x + 1, y + 1, z + 1))
            .filter(|(c, _)| (c.1 - y).abs() <= 1 && (c.2 - z).abs() <= 1)
            .flat_map(|(_, grid)| grid.around(pi, taper * most));
        for b in near {
            let (j, tj) = walls[b];
            let change = (ti - tj).abs();
            if b <= a
                || change <= STEP_TOL_MM + 0.1 * ti.min(tj)
                || dot(ni, field.samples[j].n) < ONE_WALL
            {
                continue;
            }
            let d = dist(pi, field.samples[j].p);
            let steep = change / d.max(1e-9);
            let wins = |b: Step| {
                let other = b.2 / b.3.max(1e-9);
                steep > other || (steep == other && j < b.1)
            };
            if d < taper * change && best.is_none_or(wins) {
                best = Some((i, j, change, d));
            }
        }
        out.extend(best);
    }
    out
}

/// Groups of points, each joined to the ones within `reach` mm: the groups, in their order, that
/// `cluster` gives for that distance.
pub(crate) fn near_groups(points: &[V], reach: f64) -> Vec<Vec<usize>> {
    let grid = Grid::new(points.iter().copied().enumerate(), reach);
    cluster_later(points.len(), |i| {
        let mut near = grid.around(points[i], reach);
        near.retain(|&j| j > i && dist(points[i], points[j]) <= reach);
        near.sort_unstable();
        near
    })
}

/// Where the cubes of the finer samples are counted from: the middle of the part, so that the same
/// part at another place gets the same samples, and equal halves get equal ones. The small offset
/// keeps a flat face off the side of a cube, where rounding would choose the cube.
fn origin(mesh: &Mesh) -> V {
    [0, 1, 2].map(|k| (mesh.lo[k] + mesh.hi[k]) / 2.0 - 1e-6)
}

/// The measures on finer samples of the faces `stepped`, where a step is found, and of the faces
/// of the same kind and size: the normal samples can miss the step on some copies of a repeated
/// feature (5 of the 16 flutes of the cup). `asked` is the spacing that the caller asked for; no
/// sample is finer. A ray over `top` mm measures no wall. Of these measures only `Field::wall` is meant for use: a ball that is wide
/// enough for a wall can come out too wide. None when there is no such face, or when `field` is as fine already.
pub(crate) fn on_faces(
    brep: &Brep,
    mesh: &Mesh,
    field: &Field,
    (asked, top): (f64, f64),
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
    let all = samples_lean(mesh, s, origin(mesh));
    let local = all.iter().filter(|sm| faces.contains(&sm.face));
    let local: Vec<Sample> = local.copied().collect();
    let grid = Grid::new(all.iter().map(|sm| sm.p).enumerate(), CELL_MM);
    // `Field::wall` asks only if the ball is as wide as WALL_BALL_SHARE of the ray. A narrower one
    // holds only points within that width of the sample; so no point farther away counts.
    let ball = |sm: &Sample, ray: f64| {
        if ray > top {
            return 0.0;
        }
        let near = grid.around(sm.p, WALL_BALL_SHARE * ray);
        ball_radius(sm.p, sm.n, near.into_iter().map(|k| &all[k]))
    };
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
        let fine = on_faces(&brep, &mesh, &field, (1.0, 99.0), &BTreeSet::from([68])).unwrap();
        assert!(fine.spacing < 0.51 * field.spacing);
        let faces: BTreeSet<usize> = fine.samples.iter().map(|sm| sm.face).collect();
        assert_eq!(faces, (38..=68).step_by(2).collect());
        // The points in reach give the wall that a look at every point gives.
        let all = crate::sample::samples(&mesh, fine.spacing);
        let points = |v: &[Sample]| v.iter().map(|sm| (sm.face, sm.p)).collect::<Vec<_>>();
        let lean = samples_lean(&mesh, fine.spacing, [0.0; 3]);
        assert_eq!(points(&lean), points(&all));
        let all = samples_lean(&mesh, fine.spacing, origin(&mesh));
        for i in (0..fine.samples.len()).step_by(97) {
            let (sm, ray) = (&fine.samples[i], fine.ray[i].map_or(0.0, |(t, _)| t));
            let ball = (2.0 * ball_radius(sm.p, sm.n, &all)).min(ray);
            let wall = fine.facing[i] <= crate::sample::WALL_OPPOSITE && ball >= 0.5 * ray;
            assert_eq!(
                fine.wall(i),
                (ray > 0.0 && wall).then_some(ray),
                "sample {i}"
            );
        }
    }

    #[test]
    fn near_groups_are_the_groups_of_cluster() {
        let (_, _, field) = cup();
        let points: Vec<V> = field.samples.iter().step_by(5).map(|sm| sm.p).collect();
        for reach in [2.0, 4.0, 5.0] {
            let every =
                crate::topo::cluster(points.len(), |a, b| dist(points[a], points[b]) <= reach);
            assert_eq!(near_groups(&points, reach), every, "{reach}");
        }
    }

    /// The step search without the sorted samples: every sample against every later one.
    fn steps_every(field: &Field, taper: f64, top: f64) -> Vec<Step> {
        let wall = |i: usize| field.wall(i).filter(|t| *t <= top);
        let n = field.samples.len();
        let mut out = Vec::new();
        for i in 0..n {
            let mut best: Option<Step> = None;
            for j in i + 1..n {
                let (Some(ti), Some(tj)) = (wall(i), wall(j)) else {
                    continue;
                };
                let (a, b) = (&field.samples[i], &field.samples[j]);
                let (change, d) = ((ti - tj).abs(), dist(a.p, b.p));
                if change > STEP_TOL_MM + 0.1 * ti.min(tj)
                    && dot(a.n, b.n) >= ONE_WALL
                    && d < taper * change
                    && best.is_none_or(|b| change / d.max(1e-9) > b.2 / b.3.max(1e-9))
                {
                    best = Some((i, j, change, d));
                }
            }
            out.extend(best);
        }
        out
    }

    #[test]
    fn the_sorted_samples_give_the_steps_of_a_full_search() {
        let (_, mesh, _) = cup();
        let field = Field::compute(&mesh, 3.0);
        for (taper, top) in [(3.0, 12.0), (3.0, 8.0), (40.0, 100.0)] {
            let every = steps_every(&field, taper, top);
            assert!(!every.is_empty());
            assert_eq!(steps(&field, taper, top), every, "{taper} {top}");
        }
    }

    #[test]
    fn no_step_or_fine_enough_samples_need_no_second_look() {
        let (brep, mesh, field) = cup();
        assert!(on_faces(&brep, &mesh, &field, (1.0, 99.0), &BTreeSet::new()).is_none());
        let wide = Field::compute(&mesh, 3.0);
        assert!(on_faces(&brep, &mesh, &wide, (3.0, 99.0), &BTreeSet::from([68])).is_none());
    }
}
