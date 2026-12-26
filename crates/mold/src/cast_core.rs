//! CAST-CORE-FLOAT (CamCraftLabs#1406): the sand cores that a sand casting needs, the weight that
//! the metal lifts each one with, and whether a core is held at one end only.
//!
//! A core is found on voxels: the empty cells that have metal on both sides in two of three
//! directions (the pull and two square to it) are inside the part, and a connected space of them
//! is a core when most of it has metal above and below, so that neither half of the mold reaches
//! it. Its openings are where it leaves the part: there the sand of the mold can hold it.
//! Provenance: our own geometry. The lift is the metal that the core displaces less the core
//! itself (Archimedes; Machinery's Handbook, 31st ed., p. 1500), and one print is not enough for
//! a core with a free end (Wikipedia, Core (manufacturing), Chaplets); links in the rule's file.

use crate::cast::Feeder;
use crate::cast_feed::{LB_IN3_PER_G_CM3, density_lb_in3};
use crate::catalog::{f0, f1, faces_near, sentences, t, tr};
use crate::data::Row;
use crate::fit::MM_PER_IN;
use crate::hit::{Hit, HitSpec, hit};
use crate::rules::Rules;
use crate::section::square_to;
use crate::topo::{cluster, middle};
use crate::voxels::Grid;
use findings::Severity;
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeSet;

pub const RULE: &str = "CAST-CORE-FLOAT";
/// The smallest voxel, in mm.
const VOXEL_MM: f64 = 0.5;
/// The share of a space that must have metal above and below (our own choice): less is a pocket
/// that a half of the mold fills, with a small undercut in it.
const TRAPPED: f64 = 0.5;
/// An opening smaller than this share of the core's largest one holds nothing (our own choice).
const OPENING: f64 = 0.1;
const IN3_PER_FT3: f64 = 1728.0;
const G_PER_LB: f64 = 453.592_37;

/// A space of the part that needs a core.
#[derive(Debug, Clone)]
pub struct Core {
    pub volume_mm3: f64,
    /// The middle of each opening and its area in mm2.
    pub openings: Vec<(V, f64)>,
    pub at: V,
    /// The point furthest from the first opening.
    pub far: V,
    pub faces: Vec<usize>,
}

impl Core {
    /// True when a core with one opening reaches further in than that opening is wide. A
    /// shallower one sits in its print like a lid (our own choice).
    fn is_long(&self) -> bool {
        self.openings
            .first()
            .is_none_or(|(_, area)| self.volume_mm3 / area > area.sqrt())
    }
}

/// The six neighbours of a voxel.
const SIDES: [[i64; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

struct Space<'a> {
    mesh: &'a Mesh,
    grid: Grid,
}

impl Space<'_> {
    /// The middle of a voxel, a little off it, so that no ray runs along a face of the part.
    fn point(&self, id: usize) -> V {
        let h = self.grid.h;
        add(
            self.grid.centre(id),
            [0.000_731 * h, 0.000_457 * h, 0.000_613 * h],
        )
    }

    /// Metal on both sides of `p` along `axis`.
    fn between(&self, p: V, axis: V) -> bool {
        self.mesh.blocked(p, axis) && self.mesh.blocked(p, scale(axis, -1.0))
    }

    /// The next voxel on that side: None when a wall of the part is in between, Some(None) when
    /// it is off the grid.
    fn next(&self, id: usize, side: [i64; 3]) -> Option<Option<usize>> {
        let d = side.map(|x| x as f64);
        let skin = self.mesh.hit(self.point(id), d);
        if skin.is_some_and(|(t, _)| t <= self.grid.h) {
            return None;
        }
        let (c, n) = (self.grid.coords(id), self.grid.n);
        let mut m = [0usize; 3];
        for k in 0..3 {
            let v = c[k] as i64 + side[k];
            if v < 0 || v >= n[k] as i64 {
                return Some(None);
            }
            m[k] = v as usize;
        }
        Some(Some((m[0] * n[1] + m[1]) * n[2] + m[2]))
    }

    /// The faces of the part next to a voxel.
    fn skin(&self, id: usize) -> impl Iterator<Item = usize> {
        SIDES.iter().filter_map(move |s| {
            let (t, k) = self.mesh.hit(self.point(id), s.map(|x| x as f64))?;
            (t <= self.grid.h).then(|| self.mesh.tris.get(k).map(|t| t.face))?
        })
    }
}

/// The spaces of the part that need a core, along the unit vector `pull`.
pub fn cores(mesh: &Mesh, pull: V) -> Vec<Core> {
    let grid = Grid::build(mesh, Grid::size_for(mesh, VOXEL_MM));
    let s = Space { mesh, grid };
    let empty: Vec<usize> = (0..s.grid.len()).filter(|&i| !s.grid.inside[i]).collect();
    let mut trapped = vec![false; s.grid.len()];
    for &i in &empty {
        trapped[i] = s.between(s.point(i), pull);
    }
    // Most parts have no such place, and cost no more than this.
    if !trapped.iter().any(|x| *x) {
        return Vec::new();
    }
    let k = (0..3)
        .min_by(|a, b| pull[*a].abs().total_cmp(&pull[*b].abs()))
        .unwrap_or(0);
    let mut e = [0.0; 3];
    e[k] = 1.0;
    let u = unit(cross(pull, e));
    let v = cross(pull, u);
    let mut open = vec![false; s.grid.len()];
    for &i in &empty {
        let p = s.point(i);
        let (a, b) = (s.between(p, u), s.between(p, v));
        open[i] = if trapped[i] { a || b } else { a && b };
    }
    let mut out = Vec::new();
    for &start in &empty {
        if !open[start] {
            continue;
        }
        open[start] = false;
        let (mut cells, mut at) = (vec![start], 0);
        while let Some(&id) = cells.get(at) {
            at += 1;
            for side in SIDES {
                if let Some(Some(j)) = s.next(id, side)
                    && open[j]
                {
                    open[j] = false;
                    cells.push(j);
                }
            }
        }
        let n = cells.iter().filter(|&&i| trapped[i]).count();
        if n as f64 > TRAPPED * cells.len() as f64 {
            out.push(core(&s, &cells));
        }
    }
    out
}

/// The core that fills `cells`.
fn core(s: &Space, cells: &[usize]) -> Core {
    let own: BTreeSet<usize> = cells.iter().copied().collect();
    let mut ways: Vec<(usize, [i64; 3])> = Vec::new();
    for &id in cells {
        for side in SIDES {
            if let Some(next) = s.next(id, side)
                && next.is_none_or(|j| !own.contains(&j) && !s.grid.inside[j])
            {
                ways.push((id, side));
            }
        }
    }
    // Two places are one opening when they are neighbours and do not look opposite ways.
    let one = |a: usize, b: usize| {
        let ((i, p), (j, q)) = (ways[a], ways[b]);
        let (c, d) = (s.grid.coords(i), s.grid.coords(j));
        (0..3).all(|k| c[k].abs_diff(d[k]) <= 1) && (0..3).map(|k| p[k] * q[k]).sum::<i64>() >= 0
    };
    let mut openings: Vec<(V, f64)> = cluster(ways.len(), one)
        .into_iter()
        .map(|g| {
            let points: Vec<V> = g.iter().map(|&k| s.grid.centre(ways[k].0)).collect();
            (middle(&points), g.len() as f64 * s.grid.h * s.grid.h)
        })
        .collect();
    openings.sort_by(|a, b| b.1.total_cmp(&a.1));
    let least = openings.first().map_or(0.0, |o| OPENING * o.1);
    openings.retain(|o| o.1 >= least);
    let points: Vec<V> = cells.iter().map(|&i| s.grid.centre(i)).collect();
    let at = middle(&points);
    let from = openings.first().map_or(at, |o| o.0);
    let far = points
        .iter()
        .copied()
        .max_by(|a, b| len(sub(*a, from)).total_cmp(&len(sub(*b, from))))
        .unwrap_or(at);
    let faces: BTreeSet<usize> = cells.iter().flat_map(|&i| s.skin(i)).collect();
    Core {
        volume_mm3: cells.len() as f64 * s.grid.h.powi(3),
        openings,
        at,
        far,
        faces: faces.into_iter().collect(),
    }
}

/// CAST-CORE-FLOAT: costly for a long core with a free end or with no opening, else a note.
/// `feeders` are the places for a feeder on the part.
pub fn check(
    rules: &Rules,
    mesh: &Mesh,
    row: &Row,
    feeders: &[Feeder],
    pull: V,
) -> Result<Vec<Hit>, String> {
    // Every metal of the sand process has a density; without one there is no lift to give.
    let Some((metal, _)) = density_lb_in3(row) else {
        return Ok(Vec::new());
    };
    let sand = rules.limit(RULE, "sand_lb_ft3")? / IN3_PER_FT3;
    let least = rules.limit(RULE, "least_lift_g")?;
    let mut out = Vec::new();
    for c in cores(mesh, pull) {
        let lift = c.volume_mm3 / MM_PER_IN.powi(3) * (metal - sand) * G_PER_LB;
        if lift < least {
            continue;
        }
        let free = c.openings.len() < 2;
        let costly = free && c.is_long();
        let held = match c.openings.len() {
            0 => t("cast_core.held.none").to_string(),
            1 => t("cast_core.held.one").to_string(),
            n => tr!("cast_core.held.both", n = n),
        };
        let below = c.openings.len() == 1
            && feeders.iter().any(|f| {
                !f.faces.is_empty()
                    && dot(sub(f.at, c.far), pull) > 0.0
                    && square_to(sub(f.at, c.far), pull) <= f.section
            });
        let weights = tr!(
            "cast_core.why",
            metal = f1(metal / LB_IN3_PER_G_CM3),
            sand = f1(sand / LB_IN3_PER_G_CM3)
        );
        let feeder = if below { t("cast_core.feeder") } else { "" };
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: (!costly).then_some(Severity::Note),
                what: tr!(
                    "cast_core.what",
                    cm3 = f0(c.volume_mm3 / 1000.0),
                    lift = f0(lift),
                    held = held
                ),
                detail: faces_near(&c.faces, c.at),
                measure: costly.then(|| {
                    (
                        tr!("cast_core.measure", lift = f0(lift)),
                        t("cast_core.limit").to_string(),
                    )
                }),
                extra: sentences(&[weights, feeder.to_string()]),
                first_fix: None,
                faces: c.faces,
                at: c.at,
            },
        ));
    }
    Ok(out)
}
