//! Tool access: which surface points each direction can reach, faces no tool reaches
//! (undercuts) and the fewest directions that reach everything (setups).
//! Provenance: ray casting on the tessellation (our own method); geometry, not a published rule.

use crate::approach::Touched;
use crate::brep::Brep;
use crate::drill_room::{Drilled, Seen, Way};
use crate::geom::{Mesh, Sample, V, add, dot, scale};
use crate::raygrid::RayGrid;
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::{Settings, label};
use crate::stand::Stand;
use crate::text::{f0, face_near, tr};
use findings::Severity;
use std::sync::Arc;

/// Smallest normal component along the tool axis that counts as facing the tool; a facet that
/// is within about 1 degree of the axis counts as a wall (tessellated curved walls tilt a little).
const FACING: f64 = 0.02;
/// How far off the surface a ray starts, mm.
const NEAR: f64 = 1e-3;
/// A face with this share of its area reached is no undercut. A share exactly at the bound is
/// within it, also when the rounding of a turn puts it a rounding error below (CamCraftLabs#1212).
const REACHED: f64 = 0.98;

/// The sample points of a part, and which of them lie on each face.
pub struct Samples {
    all: Vec<Sample>,
    /// The indexes of the samples, face by face and in their order; the ones of face `f` start at
    /// `starts[f]`. A check asks for the samples of each face many times, so they are not searched for.
    order: Vec<u32>,
    starts: Vec<usize>,
}

impl Samples {
    pub fn new(all: Vec<Sample>) -> Samples {
        let faces = all.iter().map(|s| s.face + 1).max().unwrap_or(0);
        let mut starts = vec![0usize; faces + 1];
        for s in &all {
            starts[s.face + 1] += 1;
        }
        for f in 0..faces {
            starts[f + 1] += starts[f];
        }
        let mut next = starts.clone();
        let mut order = vec![0u32; all.len()];
        for (i, s) in all.iter().enumerate() {
            order[next[s.face]] = i as u32;
            next[s.face] += 1;
        }
        Samples { all, order, starts }
    }

    /// The indexes of the samples of a face, in their order.
    pub fn of_face(&self, face: usize) -> &[u32] {
        match (self.starts.get(face), self.starts.get(face + 1)) {
            (Some(&a), Some(&b)) => self.order.get(a..b).unwrap_or(&[]),
            _ => &[],
        }
    }
}

impl std::ops::Deref for Samples {
    type Target = [Sample];
    fn deref(&self) -> &[Sample] {
        &self.all
    }
}

/// What a tool from each of `directions` touches of a part. A check from some of them takes it from here
/// (CamCraftLabs#1642), so that the sides of a part are looked along once.
pub struct Touch {
    samples: Arc<Samples>,
    touch: Vec<u32>,
    directions: Vec<V>,
    faces: Touched,
    /// For each direction, the walls of [`Access::unjudged`] from there.
    unjudged: Vec<Vec<usize>>,
}

pub struct Access {
    pub samples: Arc<Samples>,
    /// One bit for each direction: this sample can be cut from it (not only touched edge-on,
    /// CamCraftLabs#336). The setups and the undercuts use it.
    pub mask: Vec<u32>,
    /// One bit for each direction: a tool from it touches this sample, edge-on included. Wall
    /// heights use it: the tool's flank along a wall measures the wall.
    pub touch: Vec<u32>,
    /// The walls of holes where the mesh does not tell whether a drill comes down: a rim that is too
    /// coarse, or a round edge over it within the error of the mesh (CamCraftLabs#1617). They are no
    /// undercuts, but holes that were not judged.
    pub unjudged: Vec<usize>,
}

/// The reach of each direction over the surface `mesh` of the part `brep`.
pub fn compute(brep: &Brep, mesh: &Mesh, s: &Settings) -> Access {
    let Touch {
        samples,
        touch,
        faces,
        unjudged,
        ..
    } = touches(brep, mesh, s);
    let all: Vec<usize> = (0..s.directions.len()).collect();
    Access::new(samples, touch, (&faces, &unjudged), &all)
}

/// What the directions of `s` touch.
pub fn touches(brep: &Brep, mesh: &Mesh, s: &Settings) -> Touch {
    let drilled = Drilled::new(brep, mesh, s.tool_min_radius);
    let rounds = crate::exact_round::Rounds::new(brep);
    let samples = Samples::new(rounds.straighten(crate::geom::sample_surface(mesh, s.spacing)));
    let mut mask = vec![0u32; samples.len()];
    let mut unjudged = vec![Vec::new(); s.directions.len()];
    // One direction's grid at a time: each bit of the mask needs only its own direction, and
    // holding the grids of all 6 (or 13) directions at once cost memory (CamCraftLabs#315).
    for (k, d) in s.directions.iter().enumerate() {
        let grid = RayGrid::new(mesh, *d);
        let mut seen = Seen::new();
        for (sm, m) in samples.iter().zip(mask.iter_mut()) {
            // The wall of a hole that is smaller than the smallest tool is a drill's: the point
            // beside it would lie in the opposite wall (CamCraftLabs#1617). Its axis says that it
            // is upright, so the lean of a facet does not count.
            if let Some(way) = drilled.reaches(sm, *d, (mesh, &grid), &mut seen) {
                *m |= u32::from(way == Way::Free) << k;
                let open = &mut unjudged[k];
                if way == Way::Unknown && !open.contains(&sm.face) {
                    open.push(sm.face);
                }
                continue;
            }
            let nd = dot(sm.n, *d);
            if nd < -FACING {
                continue;
            }
            // A wall (the direction runs along it) needs room for the smallest tool beside it.
            let wall = nd <= FACING;
            let off = |far: f64| add(sm.p, scale(sm.n, far));
            let room = !wall || !grid.blocked(off(s.tool_min_radius));
            // On a round, what only the chords of a round put in the way does not stop the tool. Its
            // steep end needs the free way too, not only the room beside it: that room can lie past
            // a lip or a thin cap (CamCraftLabs#1638).
            let free = if rounds.knows(sm.face) {
                room && rounds.free(sm, *d, NEAR, |from| grid.hits(from))
            } else {
                room && (wall || !grid.blocked(off(NEAR)))
            };
            if free {
                *m |= 1 << k;
            }
        }
    }
    Touch {
        faces: Touched::new(&samples, &mask, &s.directions),
        samples: Arc::new(samples),
        touch: mask,
        directions: s.directions.clone(),
        unjudged,
    }
}

impl Touch {
    /// The access from `directions`, the same as [`compute`] gives; none when one of them was not
    /// looked along.
    pub fn from(&self, directions: &[V]) -> Option<Access> {
        let at = |d: &V| self.directions.iter().position(|x| x == d);
        let bits: Vec<usize> = directions.iter().map(at).collect::<Option<_>>()?;
        let own = |m: &u32| {
            let bit = |(k, from): (usize, &usize)| (m >> from & 1) << k;
            bits.iter().enumerate().map(bit).sum()
        };
        let touch = self.touch.iter().map(own).collect();
        let sides = (&self.faces, &self.unjudged[..]);
        Some(Access::new(self.samples.clone(), touch, sides, &bits))
    }
}

impl Access {
    /// `own` are the indexes of the directions in `faces` and `unjudged`.
    fn new(
        samples: Arc<Samples>,
        touch: Vec<u32>,
        (faces, unjudged): (&Touched, &[Vec<usize>]),
        own: &[usize],
    ) -> Access {
        // Not edge-on: floors from their own side, rounded faces not where the tool grazes them
        // (CamCraftLabs#336).
        let mut mask = touch.clone();
        faces.clear(&samples, &mut mask, own);
        let open = own.iter().filter_map(|k| unjudged.get(*k)).flatten();
        let mut unjudged: Vec<usize> = open.copied().collect();
        unjudged.sort_unstable();
        unjudged.dedup();
        Access {
            samples,
            mask,
            touch,
            unjudged,
        }
    }

    /// Share of a face's area (0 to 1) that direction `k` reaches.
    pub fn face_reach(&self, face: usize, k: usize) -> f64 {
        let (mut total, mut got) = (0.0, 0.0);
        for &i in self.samples.of_face(face) {
            let i = i as usize;
            total += self.samples[i].w;
            if self.mask[i] >> k & 1 == 1 {
                got += self.samples[i].w;
            }
        }
        if total > 0.0 { got / total } else { 0.0 }
    }

    /// [`Access::face_reach`] of the first `faces` faces for the direction `k`, in one pass.
    pub fn faces_reach(&self, faces: usize, k: usize) -> Vec<f64> {
        let mut sums = vec![(0.0, 0.0); faces];
        for (sm, m) in self.samples.iter().zip(&self.mask) {
            if let Some((total, got)) = sums.get_mut(sm.face) {
                *total += sm.w;
                if m >> k & 1 == 1 {
                    *got += sm.w;
                }
            }
        }
        let share = |(total, got)| if total > 0.0 { got / total } else { 0.0 };
        sums.into_iter().map(share).collect()
    }

    /// Samples of the faces that need a tool (all, or without the stock block faces).
    fn needs_tool(&self, brep: &Brep, s: &Settings) -> Vec<bool> {
        let stock: Vec<bool> = Stand::new(brep, &s.directions)
            .stock_faces()
            .into_iter()
            .map(|stock| stock && !s.machine_stock_faces)
            .collect();
        self.samples
            .iter()
            .map(|sm| !stock.get(sm.face).copied().unwrap_or(false))
            .collect()
    }

    /// The fewest directions that reach every reachable sample, as direction indices. With a machine travel,
    /// directions that the part fits come first, also when more of them are needed (CamCraftLabs#1642).
    pub fn setups(&self, brep: &Brep, s: &Settings) -> Vec<usize> {
        let need = self.needs_tool(brep, s);
        let mut masks: Vec<u32> = (0..self.samples.len())
            .filter(|&i| need[i] && self.mask[i] != 0)
            .map(|i| self.mask[i])
            .collect();
        masks.sort_unstable();
        masks.dedup();
        let n = s.directions.len();
        let over = crate::stock::too_large(brep, s, &s.directions);
        let too_large = (0..n).filter(|&k| over.contains(&s.directions[k]));
        let too_large = too_large.fold(0u32, |all, k| all | 1 << k);
        let cost = |set: u32| ((set & too_large).count_ones(), set.count_ones());
        let mut best: Option<u32> = None;
        for set in 1u32..(1u32 << n) {
            let better = best.is_none_or(|b| cost(set) < cost(b));
            if better && masks.iter().all(|m| m & set != 0) {
                best = Some(set);
            }
        }
        match best {
            Some(set) => (0..n).filter(|k| set >> k & 1 == 1).collect(),
            None => Vec::new(),
        }
    }
}

/// One finding for each face that a tool cannot reach over part of its area.
pub fn undercuts(rules: &Rules, brep: &Brep, acc: &Access, s: &Settings) -> Vec<Hit> {
    let need = acc.needs_tool(brep, s);
    let nf = brep.faces.len();
    let (mut total, mut reached) = (vec![0.0; nf], vec![0.0; nf]);
    let mut by_dir = vec![vec![0.0; s.directions.len()]; nf];
    for (i, sm) in acc.samples.iter().enumerate() {
        if !need[i] || sm.face >= nf {
            continue;
        }
        total[sm.face] += sm.w;
        if acc.mask[i] != 0 {
            reached[sm.face] += sm.w;
        }
        for (k, v) in by_dir[sm.face].iter_mut().enumerate() {
            if acc.mask[i] >> k & 1 == 1 {
                *v += sm.w;
            }
        }
    }
    let mut out = Vec::new();
    for f in &brep.faces {
        if total[f.id] < 1.0 || acc.unjudged.contains(&f.id) {
            continue;
        }
        let frac = reached[f.id] / total[f.id];
        if frac >= REACHED - 1e-9 {
            continue;
        }
        let dirs: Vec<String> = by_dir[f.id]
            .iter()
            .enumerate()
            .filter(|(_, a)| **a / total[f.id] >= 0.1)
            .map(|(k, _)| label(s.directions[k]))
            .collect();
        let reach = if dirs.is_empty() {
            tr!("undercut.none")
        } else {
            tr!("undercut.part", directions = dirs.join(", "))
        };
        let at = brep.centre(f);
        let sev = if frac < 0.02 {
            Severity::WillFail
        } else {
            Severity::Costly
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "MACH-UNDERCUT",
                severity: Some(sev),
                what: tr!(
                    "undercut.what",
                    kind = f.kind,
                    face = f.id,
                    area = f0(f.area),
                    percent = f0((1.0 - frac) * 100.0)
                ),
                detail: face_near(f.id, &p3(at)),
                measure: Some((
                    tr!("undercut.measure", percent = f0((1.0 - frac) * 100.0)),
                    "0%".into(),
                )),
                extra: reach,
                faces: vec![f.id],
                at,
            },
        ));
    }
    out
}

/// The setups finding (none for a single setup) and the directions used; `extra` is the plan
/// (the faces and the hold of each setup) and any overhang advice (CamCraftLabs#336).
pub fn setups_hit(
    rules: &Rules,
    brep: &Brep,
    set: &[usize],
    s: &Settings,
    extra: String,
) -> Option<Hit> {
    if set.len() < 2 {
        return None;
    }
    let names: Vec<String> = set.iter().map(|&k| label(s.directions[k])).collect();
    let (lo, hi) = brep.bbox();
    let at = scale(add(lo, hi), 0.5);
    let sev = if set.len() >= 3 {
        Severity::Costly
    } else {
        Severity::Note
    };
    Some(hit(
        rules,
        HitSpec {
            rule: "MACH-SETUPS",
            severity: Some(sev),
            what: tr!("setups.what", setups = crate::settings::setups_text(&names)),
            detail: tr!("place.whole", at = p3(at)),
            measure: Some((tr!("setups.measure", n = set.len()), tr!("setups.limit"))),
            extra,
            faces: Vec::new(),
            at,
        },
    ))
}
