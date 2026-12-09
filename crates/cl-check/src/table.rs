//! The posted/CL tool-axis comparison for a part-turning 4th axis (a rotary
//! table, CamCraftLabs#129). Source: our own design; the kinematics are those
//! of `index::part_point` (CamCraft's `tool_rh` sense, proved against the
//! posted wrapped program in CamCraftLabs#23), and the angle about an axis is
//! the usual signed angle between two projections from any vector text.
//!
//! A table program turns the axis inside its cutting moves, so one CL axis
//! per operation (the tilt-head rule) does not hold. Each CL feed move is
//! paired, in order, with the posted feed block that reaches the same tip
//! with the same axis. A posted feed block without such a partner is then
//! checked one of two ways: when a CL move in the same gap ends at the same
//! machine position (program X Y Z), that block is its posted form and the
//! two axes must agree; otherwise it is a block that the post added between
//! two CL moves, and its axis must lie on the turn between its neighbours.

use crate::index::{AxisMismatch, Rotary, Z, angle_between, key, part_point};
use crate::sample::dist;
use crate::{Move, MoveKind};

/// A posted and a CL tip closer than this (mm) are the same point. The NC
/// words have 3 decimals; the same bound proved the table sign (#23).
pub const MATCH_MM: f64 = 0.005;

fn is_feed(m: &Move) -> bool {
    matches!(m.kind, MoveKind::Feed | MoveKind::Simultaneous)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The angle (degrees) about the axis `u` that turns +Z onto `axis`, both
/// projected onto the plane normal to `u`.
fn angle_about(u: [f64; 3], axis: [f64; 3]) -> f64 {
    let off = |v: [f64; 3]| {
        let d = dot(v, u);
        [v[0] - d * u[0], v[1] - d * u[1], v[2] - d * u[2]]
    };
    let (z, a) = (off(Z), off(axis));
    let cross = [
        z[1] * a[2] - z[2] * a[1],
        z[2] * a[0] - z[0] * a[2],
        z[0] * a[1] - z[1] * a[0],
    ];
    dot(u, cross).atan2(dot(z, a)).to_degrees()
}

/// The machine position (program X Y Z) of a part-frame tip whose tool axis
/// is `axis`: the tip turned back about the part-turning axis.
pub fn machine_point(rotary: &[Rotary], tip: [f64; 3], axis: [f64; 3]) -> [f64; 3] {
    let back: Vec<f64> = rotary
        .iter()
        .map(|r| {
            if r.turns_part {
                -angle_about(r.axis, axis)
            } else {
                0.0
            }
        })
        .collect();
    part_point(rotary, &back, tip)
}

/// Posted feed blocks whose tool axis differs from CamCraft's CL axis by
/// more than `tol_deg`, one mismatch per run of blocks that start from the
/// same rotary word (the line is the block that holds it). The second value
/// names the CL feed moves that no posted block reaches: a missing block
/// that the axis rule cannot judge, returned as an error.
pub fn axis_mismatches(
    rotary: &[Rotary],
    nc: &[Move],
    cl: &[Move],
    tol_deg: f64,
) -> (Vec<AxisMismatch>, Option<String>) {
    let ops = nc.iter().chain(cl).map(|m| m.op + 1).max().unwrap_or(0);
    let mut out: Vec<AxisMismatch> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    for op in 0..ops {
        let n: Vec<usize> = (0..nc.len())
            .filter(|&i| nc[i].op == op && is_feed(&nc[i]))
            .collect();
        let c: Vec<&Move> = cl.iter().filter(|m| m.op == op && is_feed(m)).collect();
        let partner = pair(nc, &n, &c, tol_deg);
        let mut used: Vec<bool> = vec![false; c.len()];
        for p in partner.iter().flatten() {
            used[*p] = true;
        }
        for j in 0..n.len() {
            if partner[j].is_some() {
                continue;
            }
            let prev = (0..j).rev().find_map(|k| partner[k]);
            let next = (j + 1..n.len()).find_map(|k| partner[k]);
            let m = &nc[n[j]];
            let xyz = machine_point(rotary, m.to, m.axis);
            let gap = prev.map_or(0, |p| p + 1)..next.unwrap_or(c.len());
            let same_place = gap.clone().find(|&ci| {
                !used[ci] && dist(machine_point(rotary, c[ci].to, c[ci].axis), xyz) <= MATCH_MM
            });
            let (cl_axis, degrees) = if let Some(ci) = same_place {
                used[ci] = true;
                (c[ci].axis, angle_between(m.axis, c[ci].axis))
            } else {
                match (prev.map(|p| c[p].axis), next.map(|p| c[p].axis)) {
                    (Some(a), Some(b)) => {
                        let off = angle_between(m.axis, a) + angle_between(m.axis, b)
                            - angle_between(a, b);
                        let near = if angle_between(m.axis, a) <= angle_between(m.axis, b) {
                            a
                        } else {
                            b
                        };
                        (near, off / 2.0)
                    }
                    (Some(a), None) | (None, Some(a)) => (a, angle_between(m.axis, a)),
                    (None, None) => continue,
                }
            };
            if degrees > tol_deg {
                push(&mut out, nc, n[j], cl_axis, degrees);
            }
        }
        if let Some(ci) = used.iter().position(|u| !u) {
            missing.push(format!(
                "{} CL feed moves of operation {op} have no posted block with their pose (first: CL move {})",
                used.iter().filter(|u| !**u).count(),
                c[ci].line
            ));
        }
    }
    let error = (!missing.is_empty()).then(|| format!("axis: {}", missing.join("; ")));
    (out, error)
}

/// Pairs each CL feed move, in order, with the first posted feed block (of
/// `n`, after the last pair) that has its tip and axis. The post adds blocks
/// between CL moves (over 20 on an end face of the wrapped case), so the
/// search is not bounded; a CL move without a partner does not move the
/// search on, so one bad block cannot unpair the rest of the operation.
fn pair(nc: &[Move], n: &[usize], c: &[&Move], tol_deg: f64) -> Vec<Option<usize>> {
    let mut partner: Vec<Option<usize>> = vec![None; n.len()];
    let mut next = 0;
    for (ci, cm) in c.iter().enumerate() {
        let hit = (next..n.len()).find(|&j| {
            let m = &nc[n[j]];
            dist(m.to, cm.to) <= MATCH_MM && angle_between(m.axis, cm.axis) <= tol_deg
        });
        if let Some(j) = hit {
            partner[j] = Some(ci);
            next = j + 1;
        }
    }
    partner
}

/// Adds the mismatch of the NC move `i`. Its line is the first move of the
/// run before it with the same operation and axis (the block that holds the
/// rotary word); a mismatch of the same run is merged into one.
fn push(out: &mut Vec<AxisMismatch>, nc: &[Move], i: usize, cl_axis: [f64; 3], degrees: f64) {
    let m = &nc[i];
    let mut first = i;
    while first > 0 && nc[first - 1].op == m.op && key(nc[first - 1].axis) == key(m.axis) {
        first -= 1;
    }
    if let Some(o) = out
        .iter_mut()
        .find(|o| o.op == m.op && o.line == nc[first].line)
    {
        o.count += 1;
        o.degrees = o.degrees.max(degrees);
        return;
    }
    let at = nc[first..=i]
        .iter()
        .map(|k| k.to)
        .find(|p| p.iter().all(|v| v.is_finite()))
        .unwrap_or(m.to);
    out.push(AxisMismatch {
        line: nc[first].line,
        op: m.op,
        at,
        nc_axis: m.axis,
        cl_axis,
        degrees,
        count: 1,
    });
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
