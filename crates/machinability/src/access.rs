//! Tool access: which surface points each direction can reach, faces no tool reaches
//! (undercuts) and the fewest directions that reach everything (setups).
//! Provenance: ray casting on the tessellation (our own method); geometry, not a published rule.

use crate::brep::Brep;
use crate::geom::{Mesh, Sample, add, dot, scale};
use crate::raygrid::RayGrid;
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::{Settings, label};
use findings::Severity;

/// Smallest normal component along the tool axis that counts as facing the tool; a facet that
/// is within about 1 degree of the axis counts as a wall (tessellated curved walls tilt a little).
const FACING: f64 = 0.02;

pub struct Access {
    pub samples: Vec<Sample>,
    /// One bit for each direction: this sample can be cut from it (not only touched edge-on,
    /// CamCraftLabs#336). The setups and the undercuts use it.
    pub mask: Vec<u32>,
    /// One bit for each direction: a tool from it touches this sample, edge-on included. Wall
    /// heights use it: the tool's flank along a wall measures the wall.
    pub touch: Vec<u32>,
}

pub fn compute(mesh: &Mesh, s: &Settings) -> Access {
    let samples = crate::geom::sample_surface(mesh, s.spacing);
    let mut mask = vec![0u32; samples.len()];
    // One direction's grid at a time: each bit of the mask needs only its own direction, and
    // holding the grids of all 6 (or 13) directions at once cost memory (CamCraftLabs#315).
    for (k, d) in s.directions.iter().enumerate() {
        let grid = RayGrid::new(mesh, *d);
        for (sm, m) in samples.iter().zip(mask.iter_mut()) {
            let nd = dot(sm.n, *d);
            if nd < -FACING {
                continue;
            }
            // A wall (the direction runs along it) needs room for the smallest tool beside it.
            let off = if nd > FACING { 1e-3 } else { s.tool_min_radius };
            if !grid.blocked(add(sm.p, scale(sm.n, off))) {
                *m |= 1 << k;
            }
        }
    }
    // Not edge-on: floors from their own side, rounded faces not where the tool grazes them
    // (CamCraftLabs#336).
    let touch = mask.clone();
    crate::approach::apply(&samples, &mut mask, &s.directions);
    Access {
        samples,
        mask,
        touch,
    }
}

impl Access {
    /// Share of a face's area (0 to 1) that direction `k` reaches.
    pub fn face_reach(&self, face: usize, k: usize) -> f64 {
        let (mut total, mut got) = (0.0, 0.0);
        for (sm, m) in self.samples.iter().zip(&self.mask) {
            if sm.face == face {
                total += sm.w;
                if m >> k & 1 == 1 {
                    got += sm.w;
                }
            }
        }
        if total > 0.0 { got / total } else { 0.0 }
    }

    /// Samples of the faces that need a tool (all, or without the stock block faces).
    fn needs_tool(&self, brep: &Brep, s: &Settings) -> Vec<bool> {
        let stock: Vec<bool> = brep
            .faces
            .iter()
            .map(|f| !s.machine_stock_faces && brep.is_stock_face(f))
            .collect();
        self.samples
            .iter()
            .map(|sm| !stock.get(sm.face).copied().unwrap_or(false))
            .collect()
    }

    /// The fewest directions that reach every reachable sample, as direction indices.
    pub fn setups(&self, brep: &Brep, s: &Settings) -> Vec<usize> {
        let need = self.needs_tool(brep, s);
        let mut masks: Vec<u32> = (0..self.samples.len())
            .filter(|&i| need[i] && self.mask[i] != 0)
            .map(|i| self.mask[i])
            .collect();
        masks.sort_unstable();
        masks.dedup();
        let n = s.directions.len();
        let mut best: Option<u32> = None;
        for set in 1u32..(1u32 << n) {
            let better = best.is_none_or(|b| set.count_ones() < b.count_ones());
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
        if total[f.id] < 1.0 {
            continue;
        }
        let frac = reached[f.id] / total[f.id];
        if frac >= 0.98 {
            continue;
        }
        let dirs: Vec<String> = by_dir[f.id]
            .iter()
            .enumerate()
            .filter(|(_, a)| **a / total[f.id] >= 0.1)
            .map(|(k, _)| label(s.directions[k]))
            .collect();
        let reach = if dirs.is_empty() {
            "No allowed direction reaches it.".to_string()
        } else {
            format!("Only {} reach part of it.", dirs.join(", "))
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
                what: format!(
                    "{} face {} ({:.0} mm2) is {:.0}% unreachable",
                    f.kind,
                    f.id,
                    f.area,
                    (1.0 - frac) * 100.0
                ),
                detail: format!("face {} near {}", f.id, p3(at)),
                measure: Some((
                    format!("{:.0}% of the area unreachable", (1.0 - frac) * 100.0),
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
            what: format!("the part needs {}", crate::settings::setups_text(&names)),
            detail: format!("whole part, centre {}", p3(at)),
            measure: Some((format!("{} setups", set.len()), "1 setup".into())),
            extra,
            faces: Vec::new(),
            at,
        },
    ))
}
