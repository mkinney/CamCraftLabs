//! Where a step's places are, in plain words (CamCraftLabs#1386): "2 pockets, 1 slot 6 mm wide",
//! "3 holes of 3-8 mm", never a face number. The tab All has the faces and the points.
//! Provenance: our own code; plane geometry on the machinability crate's corner walls.

use crate::panel::mm;
use crate::steps::Step;
use crate::text::{t, tn};
use machinability::Analysis;
use machinability::brep::Brep;
use machinability::cornerwall::{across, edge_at};

/// A recess is called a slot when it is open at an end, or at least this many times longer than
/// wide (our own word limit; no check uses it).
const SLOT: f64 = 3.0;

/// Sharp corners that share walls.
struct Recess {
    corners: usize,
    /// The narrowest and the widest wall between two of them, mm.
    walls: Option<(f64, f64)>,
}

/// `3` or `3-8`.
fn range(all: &[f64]) -> String {
    let low = mm(all.iter().copied().fold(f64::INFINITY, f64::min));
    let high = mm(all.iter().copied().fold(0.0, f64::max));
    if low == high {
        low
    } else {
        format!("{low}-{high}")
    }
}

/// Steps whose place is `blue` say `all` instead: **Show jaws** cleared the selection, so nothing
/// is blue on the part (CamCraftLabs#1546).
pub fn unblue(steps: &mut [Step], blue: &str, all: &str) {
    for step in steps {
        if step.place == blue {
            step.place = all.to_string();
        }
    }
}

/// The place of the findings `numbers` (from 0); `shown` says that their faces can be selected.
pub fn place(brep: &Brep, a: &Analysis, numbers: &[usize], shown: bool) -> String {
    let marks: Vec<_> = numbers.iter().filter_map(|&n| a.marks.get(n)).collect();
    let edges: Vec<usize> = marks
        .iter()
        .filter(|m| m.rule_id == crate::list::FIXABLE)
        .filter_map(|m| edge_at(brep, &m.faces, m.at))
        .collect();
    if !edges.is_empty() && edges.len() == marks.len() {
        return recesses(&grouped(brep, &edges));
    }
    let holes: Vec<f64> = marks
        .iter()
        .filter(|m| m.rule_id.starts_with("MACH-HOLE"))
        .filter_map(|m| brep.faces.get(*m.faces.first()?)?.radius)
        .map(|r| 2.0 * r)
        .collect();
    if !holes.is_empty() && holes.len() == marks.len() {
        let ids = ("step.place.hole.one", "step.place.hole.other");
        return tn(ids, holes.len(), &[("d", &range(&holes))]);
    }
    let whole = marks.iter().all(|m| m.faces.is_empty());
    let id = match (whole, shown) {
        (true, _) => "step.place.part",
        (_, true) => "step.place.blue",
        _ => "step.place.all",
    };
    t(id).into()
}

/// The corners in groups that share walls: the corners of one pocket or slot.
fn grouped(brep: &Brep, edges: &[usize]) -> Vec<Recess> {
    let mut left: Vec<usize> = edges.to_vec();
    let mut out = Vec::new();
    while let Some(start) = left.pop() {
        let (mut open, mut corners) = (vec![start], 0);
        let mut walls: Option<(f64, f64)> = None;
        while let Some(i) = open.pop() {
            corners += 1;
            let Some(e) = brep.edges.get(i) else {
                continue;
            };
            for w in e.faces.iter().filter_map(|&f| across(brep, e, f)) {
                let Some((_, far)) = w.far.filter(|(_, far)| edges.contains(far)) else {
                    continue;
                };
                let (low, high) = walls.unwrap_or((w.width, w.width));
                walls = Some((low.min(w.width), high.max(w.width)));
                if let Some(k) = left.iter().position(|x| *x == far) {
                    open.push(left.swap_remove(k));
                }
            }
        }
        out.push(Recess { corners, walls });
    }
    out
}

fn recesses(all: &[Recess]) -> String {
    let (mut pockets, mut single, mut slots) = (0, 0, Vec::new());
    for r in all {
        match r.walls {
            None => single += r.corners,
            Some((low, high)) if r.corners == 2 || high >= SLOT * low => slots.push(low),
            Some(_) => pockets += 1,
        }
    }
    let mut parts = Vec::new();
    if pockets > 0 {
        let ids = ("step.place.pocket.one", "step.place.pocket.other");
        parts.push(tn(ids, pockets, &[]));
    }
    if !slots.is_empty() {
        let ids = ("step.place.slot.one", "step.place.slot.other");
        parts.push(tn(ids, slots.len(), &[("width", &range(&slots))]));
    }
    if single > 0 {
        let ids = ("step.place.corner.one", "step.place.corner.other");
        parts.push(tn(ids, single, &[]));
    }
    parts.join(", ")
}
