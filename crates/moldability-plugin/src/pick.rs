//! A pull direction taken from a picked face or edge (CamCraftLabs#570): the dialog's `pull` =
//! `pick` with the reference in `pull_pick`. A flat face gives its outward normal
//! (`model.faces`, `plane_normal`), a straight edge its own direction (`model.edges`). The pick
//! is turned into typed `x,y,z` before the check, so what is saved outlives the pick.
//! Provenance: our own code; the selection reference and the two replies are SolidCraft's
//! documented plugin API and command schemas (Apache-2.0), v0.60.2.

use machinability::geom::{V, len, sub, unit};
use serde_json::{Value, json};

/// The `pull` value that takes the direction from `pull_pick`.
pub const PICK: &str = "pick";
/// The `pull` value that takes the direction from `pull_xyz`.
pub const XYZ: &str = "xyz";

const ONE: &str = "pull_pick: pick one flat face or straight edge";

/// The face or edge a call picked.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub face: bool,
    pub body: String,
    pub index: usize,
}

/// The pick `params` asks the pull from: `pull` is `pick`, or a script gave `pull_pick` without
/// `pull`. A pick beside another `pull` is refused, so it is never silently ignored.
pub fn wanted(params: &Value) -> Result<Option<Pick>, String> {
    let pull = params.get("pull").and_then(Value::as_str);
    let items = params.get("pull_pick").and_then(Value::as_array);
    let items = items.map(Vec::as_slice).unwrap_or_default();
    match pull {
        Some(PICK) => {}
        None if !items.is_empty() => {}
        Some(_) if !items.is_empty() => {
            return Err("pull_pick: set pull to `pick` (or leave pull out)".into());
        }
        _ => return Ok(None),
    }
    let [item] = items else {
        return Err(ONE.into());
    };
    Pick::read(item).map(Some).ok_or(ONE.into())
}

fn v3(v: Option<&Value>) -> Option<V> {
    match v?.as_array()?.as_slice() {
        [x, y, z] => Some([x.as_f64()?, y.as_f64()?, z.as_f64()?]),
        _ => None,
    }
}

/// An edge has no sense of its own: the pull goes the way with the positive Z, else Y, else X
/// component.
fn upward(d: V) -> V {
    let first = [d[2], d[1], d[0]].into_iter().find(|c| c.abs() > 1e-9);
    if first.is_some_and(|c| c < 0.0) {
        [-d[0], -d[1], -d[2]]
    } else {
        d
    }
}

impl Pick {
    /// SolidCraft's selection reference of a face or an edge; none for anything else.
    pub fn read(item: &Value) -> Option<Pick> {
        let face = match item.get("type")?.as_str()? {
            "face" => true,
            "edge" => false,
            _ => return None,
        };
        Some(Pick {
            face,
            body: item.get("body")?.as_str()?.to_string(),
            index: usize::try_from(item.get("index")?.as_u64()?).ok()?,
        })
    }

    /// The command that lists the picked body's faces or edges.
    pub fn command(&self) -> (&'static str, Value) {
        let name = if self.face {
            "model.faces"
        } else {
            "model.edges"
        };
        (name, json!({"body": self.body}))
    }

    /// The pull direction the pick gives, from the command's reply.
    pub fn direction(&self, reply: &Value) -> Result<V, String> {
        let (list, what) = if self.face {
            ("faces", "face")
        } else {
            ("edges", "edge")
        };
        let item = reply
            .get(list)
            .and_then(Value::as_array)
            .and_then(|a| {
                a.iter()
                    .find(|x| x.get("index").and_then(Value::as_u64) == Some(self.index as u64))
            })
            .ok_or_else(|| {
                format!(
                    "pull_pick: {} has no {what} {}; pick again",
                    self.body, self.index
                )
            })?;
        if self.face {
            return v3(item.get("plane_normal"))
                .filter(|n| len(*n) > 1e-9)
                .map(unit)
                .ok_or("pull_pick: the picked face is not flat; pick a flat face".into());
        }
        let curved = "pull_pick: the picked edge is not straight; pick a straight edge";
        let (start, end) = (v3(item.get("start")), v3(item.get("end")));
        let d = sub(end.ok_or(curved)?, start.ok_or(curved)?);
        let length = item.get("length").and_then(Value::as_f64).ok_or(curved)?;
        // A straight edge is as long as the line between its ends.
        if len(d) <= 1e-9 || len(d) < length * (1.0 - 1e-6) {
            return Err(curved.into());
        }
        Ok(upward(unit(d)))
    }
}

/// `params` with the pick replaced by its direction as typed `x,y,z`.
pub fn resolved(params: &Value, d: V) -> Value {
    let mut out = params.clone();
    if let Some(m) = out.as_object_mut() {
        m.remove("pull_pick");
        // `+ 0.0` turns -0 into 0.
        let text = d.map(|c| format!("{}", (c * 1e6).round() / 1e6 + 0.0));
        m.insert("pull".into(), json!(XYZ));
        m.insert("pull_xyz".into(), json!(text.join(",")));
    }
    out
}
