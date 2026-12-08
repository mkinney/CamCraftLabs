//! Reads the tool, the holder and the machine spindle body out of a CamCraft
//! `.camproj` project file (JSON) for the multi-axis check (CamCraftLabs#23,
//! #95): the shapes come from the project, not from the case file. The tool
//! entity's own `holder_d`/`holder_len` are the physical holder bands CamCraft's
//! verification stacks on the flute and the shank (a zero means no holder; the
//! `holder: "none"` of a project only omits a holder-library entity). The
//! spindle body is the machine's `spindle_d` by `spindle_len`. Source: our own
//! design; the field names are CamCraft's own project format.

use serde_json::Value;

use crate::error::Error;

use super::shapes::{CutterKind, ToolSpec};

/// The stock a project states, in mm, before it is fitted to the model.
#[derive(Debug, Clone, PartialEq)]
pub enum Stock {
    /// A box of these dimensions, placed at the model's lowest corner.
    Box { dx: f64, dy: f64, dz: f64 },
    /// A cylinder of this diameter and height, on the stated axis.
    Cylinder { diameter: f64, height: f64 },
}

/// The tool entity `name` of the project, as a [`ToolSpec`]. A kind the check
/// does not model is refused by name.
pub fn tool(json: &str, name: &str) -> Result<ToolSpec, Error> {
    let doc = parse(json)?;
    let ents = doc["entities"]
        .as_array()
        .ok_or_else(|| Error::Project("camproj: no entities array".into()))?;
    let Some(e) = ents
        .iter()
        .find(|e| e["kind"] == "tool" && e["name"].as_str() == Some(name))
    else {
        return Err(Error::Project(format!(
            "camproj: no tool entity named {name:?}"
        )));
    };
    let t = &e["tool"];
    let kind: CutterKind = serde_json::from_value(t["kind"].clone())
        .map_err(|e| Error::Project(format!("camproj: tool {name}: unknown cutter kind: {e}")))?;
    let num = |k: &str| {
        t[k].as_f64()
            .ok_or_else(|| Error::Project(format!("camproj: tool {name}: {k} is not a number")))
    };
    Ok(ToolSpec {
        kind,
        diameter: num("diameter")?,
        corner_r: t["corner_r"].as_f64().unwrap_or(0.0),
        flute_len: num("flute_len")?,
        shank_d: num("shank_d")?,
        shank_len: num("shank_len")?,
        holder_d: t["holder_d"].as_f64().unwrap_or(0.0),
        holder_len: t["holder_len"].as_f64().unwrap_or(0.0),
    })
}

/// The machine spindle body of the project, `(diameter, length)` in mm, when
/// the machine states both; `None` when it states neither (the body is then
/// not a collision shape).
pub fn spindle(json: &str) -> Result<Option<(f64, f64)>, Error> {
    let doc = parse(json)?;
    let m = &doc["machine"]["machine"];
    let d = m["spindle_d"].as_f64();
    let l = m["spindle_len"].as_f64();
    match (d, l) {
        (None, None) => Ok(None),
        (Some(d), Some(l)) if d > 0.0 && l > 0.0 => Ok(Some((d, l))),
        (Some(_), Some(_)) => Err(Error::Project(
            "camproj: machine spindle_d and spindle_len must be positive".into(),
        )),
        (Some(_), None) => Err(Error::Project(
            "camproj: machine states spindle_d without spindle_len".into(),
        )),
        (None, Some(_)) => Err(Error::Project(
            "camproj: machine states spindle_len without spindle_d".into(),
        )),
    }
}

/// The stock entity of the project, when it states one.
pub fn stock(json: &str) -> Result<Option<Stock>, Error> {
    let doc = parse(json)?;
    let ents = doc["entities"]
        .as_array()
        .ok_or_else(|| Error::Project("camproj: no entities array".into()))?;
    for e in ents {
        if e["kind"] != "stock" {
            continue;
        }
        let s = &e["stock"];
        if let Some(b) = s.get("box") {
            let num = |k: &str| {
                b[k].as_f64()
                    .ok_or_else(|| Error::Project(format!("camproj: stock {k} is not a number")))
            };
            return Ok(Some(Stock::Box {
                dx: num("dx")?,
                dy: num("dy")?,
                dz: num("dz")?,
            }));
        }
        if let Some(c) = s.get("cylinder") {
            let num = |k: &str| {
                c[k].as_f64()
                    .ok_or_else(|| Error::Project(format!("camproj: stock {k} is not a number")))
            };
            return Ok(Some(Stock::Cylinder {
                diameter: num("diameter")?,
                height: num("height")?,
            }));
        }
        return Err(Error::Project(
            "camproj: stock entity is neither a box nor a cylinder".into(),
        ));
    }
    Ok(None)
}

fn parse(json: &str) -> Result<Value, Error> {
    serde_json::from_str(json).map_err(|e| Error::Project(format!("camproj: {e}")))
}

#[cfg(test)]
#[path = "project_tests.rs"]
mod tests;
