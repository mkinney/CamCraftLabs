//! Machine kinematics for the multi-axis check (CamCraftLabs#23): the rotary
//! axes of a CamCraft machine definition (`.mch`, JSON) and the tool pose
//! (tip and axis in the part frame) that a block's axis words give. Source:
//! our own design from CamCraft's published `.mch` grammar
//! (`assets/machines/AGENTS.md`) and the standard rotation-matrix form from
//! any linear-algebra text. A rotary with a `head` part below it turns the
//! tool, any other turns the work; the sign is CamCraft's `tool_rh`
//! convention (a + angle turns the tool right-handed about `axis` relative
//! to the part), the ISO 841 default.

use serde_json::Value;

use crate::index::{self, Mat, Z};

/// Which side of the machine a rotary axis moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Head,
    Table,
}

/// One rotary axis, with the pivot that turns the work (table side only).
#[derive(Debug, Clone, PartialEq)]
pub struct RotaryAxis {
    pub letter: char,
    /// Unit rotation axis (sense: `tool_rh`).
    pub axis: [f64; 3],
    pub side: Side,
    /// A point on the axis in machine coordinates, mm.
    pub pivot: [f64; 3],
}

/// The usual names of the three layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// No rotary axis: 3-axis work.
    ThreeAxis,
    HeadHead,
    HeadTable,
    TableTable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kinematics {
    /// Rotary axes in tree order, nearest the machine base first.
    pub rotary: Vec<RotaryAxis>,
    /// Tool centre point control: X Y Z are part-frame tip positions.
    pub rtcp: bool,
}

/// A tool pose in the part frame: tip position and unit axis (towards the spindle).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub tip: [f64; 3],
    pub axis: [f64; 3],
}

impl Kinematics {
    /// Reads the machine from the text of a `.mch` file.
    pub fn from_mch(json: &str) -> Result<Kinematics, String> {
        let doc: Value = serde_json::from_str(json).map_err(|e| format!("machine: {e}"))?;
        let parts = doc["kinematics"]["default"]["parts"]
            .as_array()
            .ok_or("machine: no kinematics.default.parts")?;
        let scale = match doc["kinematics"]["default"]["units"]["length"].as_str() {
            None | Some("mm") => 1.0,
            Some("inch" | "inches") => 25.4,
            Some(u) => return Err(format!("machine: unknown length unit {u:?}")),
        };
        let mut rotary = Vec::new();
        for p in parts {
            walk(p, &mut rotary, scale, [0.0; 3])?;
        }
        let rotary: Vec<RotaryAxis> = rotary.into_iter().map(|r| r.0).collect();
        // CamCraft infers tool centre point control from a leaning tilt-head
        // axis when `controller.rtcp` is absent. For a work-turning rotary
        // alone the frame of the program words depends on the control, so
        // the file must say which (a guess would give false findings).
        let head_leans = rotary
            .iter()
            .any(|r| r.side == Side::Head && r.axis[2].abs() < 0.99);
        let rtcp = match doc["controller"]["rtcp"].as_bool() {
            Some(b) => b,
            None if head_leans => true,
            None if rotary.iter().any(|r| r.side == Side::Table) => {
                return Err("machine: a work-turning rotary needs controller.rtcp stated (true: X Y Z are part-frame tip positions; false: machine positions, the work turns about its pivot)".into());
            }
            None => false,
        };
        let k = Kinematics { rotary, rtcp };
        if !k.rtcp && k.rotary.iter().any(|r| r.side == Side::Head) {
            return Err(
                "machine: a head-side rotary without tool centre point control is not supported (set controller.rtcp true)"
                    .into(),
            );
        }
        Ok(k)
    }

    pub fn layout(&self) -> Layout {
        let head = self.rotary.iter().filter(|r| r.side == Side::Head).count();
        let table = self.rotary.len() - head;
        match (head, table) {
            (0, 0) => Layout::ThreeAxis,
            (_, 0) => Layout::HeadHead,
            (0, _) => Layout::TableTable,
            _ => Layout::HeadTable,
        }
    }

    /// The tool axis in the part frame. Head-side rotaries turn the tool,
    /// the one nearest the tool first; table-side rotaries then turn the
    /// machine frame into the part frame, the one nearest the base first,
    /// so that for a chain A over B on the head the axis is Rx(A) Ry(B) Z
    /// (verified against CamCraft's own CL axes, CamCraftLabs#22) and for a
    /// table chain A over C it is Rc(C) Ra(A) Z.
    pub fn tool_axis(&self, angles: &[f64]) -> [f64; 3] {
        let mut v = Z;
        let turn = |r: &RotaryAxis, deg: f64, v: [f64; 3]| {
            index::apply(&index::about(r.axis, deg.to_radians()), v)
        };
        let pairs = || self.rotary.iter().zip(angles);
        for (r, a) in pairs().rev().filter(|(r, _)| r.side == Side::Head) {
            v = turn(r, *a, v);
        }
        for (r, a) in pairs().filter(|(r, _)| r.side == Side::Table) {
            v = turn(r, *a, v);
        }
        v
    }

    /// The pose for the program position `xyz` (mm) and rotary angles
    /// (degrees, tree order). With tool centre point control `xyz` is the
    /// tip in the part frame. Without it the work turns about the table
    /// pivots, so the part-frame tip is the program point turned back.
    pub fn pose(&self, xyz: [f64; 3], angles: &[f64]) -> Pose {
        let axis = self.tool_axis(angles);
        if self.rtcp {
            return Pose { tip: xyz, axis };
        }
        let mut p = xyz;
        for (r, a) in self
            .rotary
            .iter()
            .zip(angles)
            .filter(|(r, _)| r.side == Side::Table)
        {
            let m: Mat = index::about(r.axis, a.to_radians());
            let d = [p[0] - r.pivot[0], p[1] - r.pivot[1], p[2] - r.pivot[2]];
            let t = index::apply(&m, d);
            p = [t[0] + r.pivot[0], t[1] + r.pivot[1], t[2] + r.pivot[2]];
        }
        Pose { tip: p, axis }
    }
}

/// Depth-first walk of the part tree. Returns whether a `head` hangs below
/// `part` (the rotaries found on the way are pushed in tree order).
fn walk(
    part: &Value,
    out: &mut Vec<(RotaryAxis, usize)>,
    scale: f64,
    parent_pivot: [f64; 3],
) -> Result<bool, String> {
    let kind = part["type"].as_str().unwrap_or("");
    let first = out.len();
    let mut pivot = parent_pivot;
    if kind == "rotary" {
        let name = part["name"].as_str().or(part["id"].as_str()).unwrap_or("");
        let mut ch = name.chars();
        let (Some(letter), None) = (ch.next(), ch.next()) else {
            return Err(format!(
                "machine: rotary axis name {name:?} is not one letter"
            ));
        };
        let v = &part["axis"];
        let raw = [num(&v[0])?, num(&v[1])?, num(&v[2])?];
        let axis = index::unit(raw).map_err(|e| format!("machine: rotary {name}: {e}"))?;
        if let Some(p) = vec3(&part["pivot"], scale)? {
            pivot = p;
        } else if let Some(o) = vec3(&part["offset"], scale)? {
            pivot = [pivot[0] + o[0], pivot[1] + o[1], pivot[2] + o[2]];
        }
        out.push((
            RotaryAxis {
                letter,
                axis,
                side: Side::Table,
                pivot,
            },
            first,
        ));
    }
    let mut head_below = kind == "head";
    if let Some(children) = part["parts"].as_array() {
        for c in children {
            head_below |= walk(c, out, scale, pivot)?;
        }
    }
    if kind == "rotary" && head_below {
        out[first].0.side = Side::Head;
    }
    Ok(head_below)
}

fn num(v: &Value) -> Result<f64, String> {
    v.as_f64()
        .ok_or_else(|| "machine: bad rotary axis vector".into())
}

fn vec3(v: &Value, scale: f64) -> Result<Option<[f64; 3]>, String> {
    if v.is_null() {
        return Ok(None);
    }
    let bad = || "machine: bad pivot or offset vector".to_string();
    let a = v.as_array().filter(|a| a.len() == 3).ok_or_else(bad)?;
    let n = |i: usize| a[i].as_f64().map(|x| x * scale).ok_or_else(bad);
    Ok(Some([n(0)?, n(1)?, n(2)?]))
}

#[cfg(test)]
#[path = "kin_tests.rs"]
pub(crate) mod tests;
