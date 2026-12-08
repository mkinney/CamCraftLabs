//! Indexed tilt-head 3+2 work: the tool axis that the rotary words of a
//! posted program set, and the rotation that takes the part into the tool
//! frame, where the 3-axis drop-cutter check runs unchanged. Source: our own
//! design; the rotary axes and their order come from the machine in the
//! CamCraft project, and the rotation is the standard rotation-matrix form
//! (Rodrigues) from any linear-algebra text.

use serde_json::Value;

use crate::case::Op;
use crate::findings;

// The rotation and vector maths live in the fold-in crate (CamCraftLabs#95).
pub use camcraft_clcheck::math::{Mat, Z, about, angle_between, apply, frame, key, unit};

/// One rotary axis of a tilt-head machine (the tool turns, the part stays).
#[derive(Debug, Clone, PartialEq)]
pub struct Rotary {
    /// The NC address letter (A, B, C).
    pub letter: char,
    /// Rotation axis in the machine frame, unit length.
    pub axis: [f64; 3],
}

/// Reads the rotary axes of the machine in a `.camproj`, in `chain_order`
/// (the first one turns the tool first). A machine whose rotary axes turn
/// the part (`turns_part`) is refused: that kinematics is not covered yet.
pub fn rotary_from_camproj(json: &str) -> Result<Vec<Rotary>, String> {
    let doc: Value = serde_json::from_str(json).map_err(|e| format!("camproj: {e}"))?;
    let axes = doc["machine"]["machine"]["axes"]
        .as_array()
        .ok_or("camproj: machine has no axes")?;
    let mut found: Vec<(i64, Rotary)> = Vec::new();
    for a in axes.iter().filter(|a| a["rotary"] == true) {
        let name = a["name"].as_str().unwrap_or("");
        let mut chars = name.chars();
        let (Some(letter), None) = (chars.next(), chars.next()) else {
            return Err(format!(
                "camproj: rotary axis name {name:?} is not a letter"
            ));
        };
        if a["turns_part"] == true {
            return Err(format!(
                "camproj: rotary axis {name} turns the part; only tool-turning (tilt-head) axes are supported"
            ));
        }
        let v = &a["axis"];
        let raw = [num(&v[0])?, num(&v[1])?, num(&v[2])?];
        let axis = unit(raw).ok_or_else(|| format!("camproj: axis {raw:?} has no direction"))?;
        let order = a["chain_order"].as_i64().unwrap_or(found.len() as i64);
        found.push((order, Rotary { letter, axis }));
    }
    found.sort_by_key(|f| f.0);
    Ok(found.into_iter().map(|f| f.1).collect())
}

fn num(v: &Value) -> Result<f64, String> {
    v.as_f64().ok_or_else(|| "camproj: bad rotary axis".into())
}

/// The tool axis (part frame) for rotary angles in degrees, one per rotary
/// axis in chain order. The chain runs from the machine frame to the tool:
/// the last axis is nearest the tool and turns it first, and each earlier
/// axis then turns everything below it (A about X over B about Y gives
/// Rx(A) Ry(B) Z; CamCraft's own CL axes of the indexed catalog case show
/// this order, not the other one).
pub fn tool_axis(rotary: &[Rotary], angles: &[f64]) -> [f64; 3] {
    let mut v = Z;
    for (r, deg) in rotary.iter().zip(angles).rev() {
        v = apply(&about(r.axis, deg.to_radians()), v);
    }
    v
}

/// Turns a point from a tool frame back into the part frame. The frame is a
/// rotation, so its transpose is its inverse.
pub fn to_part(frame: &Mat, p: [f64; 3]) -> [f64; 3] {
    let transpose = [
        [frame[0][0], frame[1][0], frame[2][0]],
        [frame[0][1], frame[1][1], frame[2][1]],
        [frame[0][2], frame[1][2], frame[2][2]],
    ];
    apply(&transpose, p)
}

/// Splits `moves` by tool axis (first appearance first) and turns each group
/// into its tool frame. Returns each group's frame matrix with its moves.
/// Arcs only occur with the axis +Z (the readers refuse the others).
pub fn groups(moves: &[crate::Move]) -> Vec<(Mat, Vec<crate::Move>)> {
    let mut out: Vec<([i64; 3], Mat, Vec<crate::Move>)> = Vec::new();
    for m in moves {
        let k = key(m.axis);
        let at = match out.iter().position(|g| g.0 == k) {
            Some(i) => i,
            None => {
                out.push((k, frame(m.axis), Vec::new()));
                out.len() - 1
            }
        };
        let mut r = m.clone();
        if k != key(Z) {
            r.from = apply(&out[at].1, m.from);
            r.to = apply(&out[at].1, m.to);
        }
        out[at].2.push(r);
    }
    out.into_iter().map(|g| (g.1, g.2)).collect()
}

/// A posted tool axis that differs from the CL axis of its operation.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisMismatch {
    /// The NC line of the block that turns the head to this axis.
    pub line: usize,
    pub op: usize,
    /// The end point of that block, in the part frame.
    pub at: [f64; 3],
    pub nc_axis: [f64; 3],
    pub cl_axis: [f64; 3],
    pub degrees: f64,
}

/// Compares the posted tool axes with CamCraft's CL axes: the first CL move
/// of an operation gives the operation's axis, and each different NC axis on
/// the feed moves of the operation is one mismatch of more than `tol_deg`.
/// (A rapid may have another axis: the head goes back to A0 between
/// operations.) The line is the first of the run of moves with that axis,
/// the block that turns the head, which holds the wrong index word.
pub fn axis_mismatches(nc: &[crate::Move], cl: &[crate::Move], tol_deg: f64) -> Vec<AxisMismatch> {
    let mut out: Vec<AxisMismatch> = Vec::new();
    for (i, m) in nc.iter().enumerate() {
        if m.kind != crate::MoveKind::Feed {
            continue;
        }
        let Some(c) = cl.iter().find(|c| c.op == m.op) else {
            continue;
        };
        let degrees = angle_between(m.axis, c.axis);
        let seen = out
            .iter()
            .any(|o| o.op == m.op && key(o.nc_axis) == key(m.axis));
        if degrees <= tol_deg || seen {
            continue;
        }
        let mut first = i;
        while first > 0 && nc[first - 1].op == m.op && key(nc[first - 1].axis) == key(m.axis) {
            first -= 1;
        }
        out.push(AxisMismatch {
            line: nc[first].line,
            op: m.op,
            at: nc[first].to,
            nc_axis: m.axis,
            cl_axis: c.axis,
            degrees,
        });
    }
    out
}

/// The OpenCAMLib argv and the first cutter index of each operation. The
/// script takes one cutter per grow level; the indices are relative to the
/// first cutter, after the script, frame and mesh arguments.
pub fn oracle_args(
    script: &str,
    mesh: &str,
    frame: &Mat,
    ops: &[Op],
    levels: u32,
) -> (Vec<String>, Vec<usize>) {
    let flat: Vec<String> = frame.iter().flatten().map(|v| format!("{v:.12}")).collect();
    let mut args = vec![
        script.to_string(),
        format!("--frame={}", flat.join(",")),
        mesh.to_string(),
    ];
    let mut first = Vec::with_capacity(ops.len());
    for o in ops {
        first.push(args.len() - 3);
        for g in findings::grow_levels(o.stock_to_leave, levels) {
            args.push(o.cutter_spec(g));
        }
    }
    (args, first)
}

#[cfg(test)]
#[path = "index_tests.rs"]
mod tests;
