//! The steps in the wall for MOLD-WALL-UNIFORM, and finer samples on the faces where it finds a
//! step on a large part, to confirm the step or to remove it (CamCraftLabs#967). The rest of the
//! part keeps the normal samples.
//! Provenance: our own geometry, on the measures of `sample`.

use crate::repeat::same_faces;
use crate::sample::{Field, WALL_BALL_SHARE, ball_radius, dist, spacing_at};
use crate::spread::samples_spread;
use crate::topo::cluster_later;
use machinability::brep::Brep;
use machinability::geom::{Mesh, Sample, V, dot};
use std::collections::{BTreeMap, BTreeSet};

/// The finer samples are spaced as if the whole part had about this many (the fluted cup of
/// CamCraftLabs#966 needed them, docs/decisions/967-wall-uniform-repeat.md).
const FINE_SAMPLES: f64 = 24000.0;
/// Two wall measures differ when they differ by more than this (mm) plus a tenth of the
/// thinner one (our measuring tolerance, not a design limit).
const STEP_TOL_MM: f64 = 0.1;
/// The tolerance on the taper limit when a pair of samples counts as a step (CamCraftLabs#1060):
/// the read of a permitted taper can come out steeper than the true taper, by up to 1.4 % on the
/// audit series of the issue, so a pair counts only when its read slope is steeper than the limit
/// by more than this (docs/decisions/1060-wall-uniform-taper-tolerance.md).
const TAPER_TOL: f64 = 0.02;
/// The side of the cubes that sort the samples (speed only, no effect on a measure).
const CELL_MM: f64 = 5.0;
/// The step search takes the samples in blocks about this many spacings wide (speed only).
const BLOCK_SAMPLES: f64 = 4.0;
/// Two samples of one wall have normals within this cosine of each other (about 8 degrees).
const ONE_WALL: f64 = 0.99;
/// Unit vectors within ONE_WALL differ by at most sqrt(2 - 2 x 0.99) = 0.1415.
const NORMAL_REACH: f64 = 0.1415;

/// Points in cubes of side `side`, to find the ones near a place without a look at each point.
pub(crate) struct Grid {
    side: f64,
    cells: BTreeMap<(i64, i64, i64), Vec<usize>>,
}

impl Grid {
    pub(crate) fn new(points: impl Iterator<Item = (usize, V)>, side: f64) -> Grid {
        let mut cells: BTreeMap<_, Vec<usize>> = BTreeMap::new();
        for (i, p) in points {
            cells.entry(cell(p, side)).or_default().push(i);
        }
        Grid { side, cells }
    }

    /// The points in the cubes that a ball of radius `r` about `p` can touch, in no set order.
    pub(crate) fn around(&self, p: V, r: f64) -> Vec<usize> {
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

/// The least change (mm) that counts at a wall whose thinner side is `thin` mm.
pub(crate) fn tolerance(thin: f64) -> f64 {
    STEP_TOL_MM + 0.1 * thin
}

/// The steepest change of the wall (up to `top` mm thick) seen from each sample of `field`, where
/// it takes less than `taper` times the change, over the tolerance of the read (`TAPER_TOL`). Each
/// sample looks at the later ones; of equal steps, the first one counts.
pub(crate) fn steps(field: &Field, taper: f64, top: f64) -> Vec<Step> {
    let walls = (0..field.samples.len()).filter_map(|i| {
        let t = field.wall(i).filter(|t| *t <= top)?;
        let sm = &field.samples[i];
        Some(Wall {
            i,
            t,
            p: sm.p,
            n: sm.n,
        })
    });
    let walls: Vec<Wall> = walls.collect();
    // The samples by normal, and by place among those of like normal.
    let side = CELL_MM.max(BLOCK_SAMPLES * field.spacing);
    let mut blocks: BTreeMap<_, BTreeMap<_, Block>> = BTreeMap::new();
    for w in &walls {
        let group = blocks.entry(cell(w.n, NORMAL_REACH)).or_default();
        group.entry(cell(w.p, side)).or_default().add(*w);
    }
    let mut out = Vec::new();
    for w in &walls {
        let mut best: Option<Step> = None;
        let mut steepest = 0.0;
        let (x, y, z) = cell(w.n, NORMAL_REACH);
        let alike = blocks
            .range((x - 1, y - 1, z - 1)..=(x + 1, y + 1, z + 1))
            .filter(|(c, _)| (c.1 - y).abs() <= 1 && (c.2 - z).abs() <= 1);
        for block in alike.flat_map(|(_, group)| group.values()) {
            if !block.can_beat(w, taper, steepest) {
                continue;
            }
            for o in &block.walls {
                let change = (w.t - o.t).abs();
                if o.i <= w.i || change <= tolerance(w.t.min(o.t)) || dot(w.n, o.n) < ONE_WALL {
                    continue;
                }
                let d = dist(w.p, o.p);
                let steep = change / d.max(1e-9);
                let wins = steep > steepest || best.is_some_and(|b| steep == steepest && o.i < b.1);
                if d * (1.0 + TAPER_TOL) < taper * change && wins {
                    best = Some((w.i, o.i, change, d));
                    steepest = steep;
                }
            }
        }
        out.extend(best);
    }
    out
}

/// A sample that measures a wall: its number, the wall, the place and the normal.
#[derive(Clone, Copy)]
struct Wall {
    i: usize,
    t: f64,
    p: V,
    n: V,
}

/// Samples near to each other, with the box and the range of the wall that hold them all.
#[derive(Default)]
struct Block {
    walls: Vec<Wall>,
    lo: V,
    hi: V,
    thin: f64,
    thick: f64,
    last: usize,
}

impl Block {
    fn add(&mut self, w: Wall) {
        if self.walls.is_empty() {
            (self.lo, self.hi, self.thin, self.thick) = (w.p, w.p, w.t, w.t);
        }
        for k in 0..3 {
            self.lo[k] = self.lo[k].min(w.p[k]);
            self.hi[k] = self.hi[k].max(w.p[k]);
        }
        self.thin = self.thin.min(w.t);
        self.thick = self.thick.max(w.t);
        self.last = self.last.max(w.i);
        self.walls.push(w);
    }

    /// False when no sample of the block can make a step with `w` that is as steep as `steepest`
    /// and is nearer than `taper` times its change: the largest change in the block, at the
    /// nearest point of its box, is too small (speed only, with a hair for the rounding).
    fn can_beat(&self, w: &Wall, taper: f64, steepest: f64) -> bool {
        let most = (w.t - self.thin).max(self.thick - w.t);
        if self.last <= w.i || most <= STEP_TOL_MM {
            return false;
        }
        let mut far = 0.0;
        for k in 0..3 {
            let off = (self.lo[k] - w.p[k]).max(w.p[k] - self.hi[k]).max(0.0);
            far += off * off;
        }
        let most = most * (1.0 + 1e-9);
        far < (taper * most).powi(2) && far * steepest * steepest <= most * most
    }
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

/// The wall measures on samples of the faces that `keep` takes, about `s` mm apart. A ray over
/// `top` mm measures no wall. Of these measures only `Field::wall` is meant for use: a ball that is
/// wide enough for a wall can come out too wide.
fn look(mesh: &Mesh, s: f64, top: f64, keep: impl Fn(usize) -> bool) -> Field {
    let all = samples_spread(mesh, s);
    let kept = all.iter().filter(|sm| keep(sm.face)).copied().collect();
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
    Field::measure(mesh, kept, s, ball)
}

/// The measures on finer samples of the faces `stepped`, where a step is found, and of the faces
/// of the same kind and size: the normal samples can miss the step on some copies of a repeated
/// feature. None when there is no such face, or when samples `normal` mm apart are as fine as the
/// caller asked for (`asked`).
fn on_faces(
    brep: &Brep,
    mesh: &Mesh,
    (normal, asked, top): (f64, f64, f64),
    stepped: &BTreeSet<usize>,
) -> Option<Field> {
    let s = spacing_at(mesh, asked, FINE_SAMPLES);
    if stepped.is_empty() || s >= normal {
        return None;
    }
    let face_places = crate::faceids::places(brep);
    let shape = |id: usize| -> Vec<(&str, f64)> {
        crate::faceids::face(brep, &face_places, id)
            .map(|f| vec![(f.kind.as_str(), f.area)])
            .unwrap_or_default()
    };
    // `stepped` holds the ids of the samples; a face of the part is matched by its own shape and
    // kept by its id, which is what the samples carry (CamCraftLabs#1059).
    let like = |place: usize| {
        let face = &brep.faces[place];
        stepped
            .iter()
            .any(|&k| same_faces(vec![(face.kind.as_str(), face.area)], shape(k)))
    };
    let faces: BTreeSet<usize> = (0..brep.faces.len())
        .filter(|&place| like(place))
        .map(|place| brep.faces[place].id)
        .collect();
    Some(look(mesh, s, top, |face| faces.contains(&face)))
}

/// The steps of the part, with the measures that show them. The first look has samples `normal` mm
/// apart, as the other rules have, but its own ones, which stay on the part when it moves
/// (`samples_spread`). On a large part the second look, on finer samples, decides.
pub(crate) fn find(
    brep: &Brep,
    mesh: &Mesh,
    (normal, asked, top): (f64, f64, f64),
    taper: f64,
) -> (Field, Vec<Step>) {
    let first = look(mesh, normal, top, |_| true);
    let found = steps(&first, taper, top);
    let stepped: BTreeSet<usize> = found
        .iter()
        .flat_map(|&(i, j, _, _)| [first.samples[i].face, first.samples[j].face])
        .collect();
    match on_faces(brep, mesh, (normal, asked, top), &stepped) {
        Some(fine) => {
            let found = steps(&fine, taper, top);
            (fine, found)
        }
        None => (first, found),
    }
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
        let fine = on_faces(
            &brep,
            &mesh,
            (field.spacing, 1.0, 99.0),
            &BTreeSet::from([68]),
        )
        .unwrap();
        assert!(fine.spacing < 0.51 * field.spacing);
        let faces: BTreeSet<usize> = fine.samples.iter().map(|sm| sm.face).collect();
        assert_eq!(faces, (38..=68).step_by(2).collect());
        // The points in reach give the wall that a look at every point gives.
        let all = samples_spread(&mesh, fine.spacing);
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
                    && d * (1.0 + TAPER_TOL) < taper * change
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
        assert!(on_faces(&brep, &mesh, (field.spacing, 1.0, 99.0), &BTreeSet::new()).is_none());
        assert!(on_faces(&brep, &mesh, (3.0, 3.0, 99.0), &BTreeSet::from([68])).is_none());
    }
}
