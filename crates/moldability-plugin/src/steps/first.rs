//! The tab Fix before the first check: the settings that **Check part** takes then, as the user chose
//! them (CamCraftLabs#1515), or the defaults of options.rs when no setting is stored. The
//! `design.changed` listener draws it on its small fixed fuel, so a saved material or process is one
//! lookup in the names that build.rs made (choices.rs `row_name`): no list, and no data file.
//! Provenance: our own wording.

use super::unchecked;
use crate::choices::row_name;
use crate::pick::XYZ;
use crate::text::{t, tf};
use serde_json::Value;

/// The answer and the tab Fix of a panel that never had a check, with the stored dialog `values`.
pub fn first(values: Option<&Value>) -> ([String; 2], Vec<(bool, String)>) {
    let saved = |key: &str| {
        let text = values.and_then(|v| v.get(key)).and_then(Value::as_str);
        text.map(str::trim).filter(|x| !x.is_empty())
    };
    let lines = [
        (false, t("step.start").to_string()),
        (true, material(saved("material"))),
        (true, process(saved("process"))),
        (true, pull(saved("pull"), saved("pull_xyz"))),
        (false, t("step.start.settings").to_string()),
    ];
    (unchecked(), lines.to_vec())
}

/// The material line: the saved material by its name; the way of making stands on the next line.
fn material(saved: Option<&str>) -> String {
    match saved {
        None | Some(mold::material::DEFAULT) => t("step.start.material").into(),
        Some(id) => row_name("materials", id).unwrap_or(id).into(),
    }
}

/// The way of making line, with the names of the dialog (choices.rs `process_title`).
fn process(saved: Option<&str>) -> String {
    match saved {
        None | Some("injection") => t("step.start.process").into(),
        Some(mold::rotational::PROCESS) => t("choice.process.rotational").into(),
        Some(mold::rubber::PROCESS) => t("choice.process.rubber").into(),
        Some(id) => row_name("processes", id).unwrap_or(id).into(),
    }
}

/// The pull line: an axis by its title, a free direction (typed, or from a picked face or edge, which
/// pick.rs saves as typed) by its x,y,z.
fn pull(saved: Option<&str>, typed: Option<&str>) -> String {
    let given = |direction: &str| tf("step.start.pull.given", &[("direction", &direction)]);
    match (saved, typed) {
        (Some(XYZ) | None, Some(xyz)) => given(xyz),
        (None | Some("+z"), _) => t("step.start.pull").into(),
        (Some(id), _) => {
            let axis = crate::options::PULLS.iter().find(|(axis, _)| *axis == id);
            given(axis.map_or(id, |(_, title)| t(title)))
        }
    }
}
