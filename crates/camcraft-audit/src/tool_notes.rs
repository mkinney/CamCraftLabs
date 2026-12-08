//! A note, not a refusal: a tool that one operation uses and the project also
//! defines a smaller unused tool of the same kind. Provenance: our own advice
//! on the project's own tool list; whether the smaller tool can really do the
//! cut is geometry the project file does not carry, so the note says so.

use std::collections::{BTreeMap, BTreeSet};

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{Spec, build, is_cutter, number};

/// The note for every tool used exactly once when an unused smaller tool of
/// the same kind exists.
pub fn check(
    label: &str,
    tools: &BTreeMap<&str, &Value>,
    used: &BTreeMap<&str, usize>,
) -> Vec<Finding> {
    let unused: BTreeSet<&str> = tools
        .iter()
        .filter(|(name, tool)| used.get(*name).copied().unwrap_or(0) == 0 && is_cutter(tool))
        .map(|(name, _)| *name)
        .collect();
    let mut out = Vec::new();
    for (name, tool) in tools {
        if used.get(*name).copied().unwrap_or(0) != 1 || !is_cutter(tool) {
            continue;
        }
        let (Some(diameter), Some(kind)) = (
            number(tool, "diameter").filter(|x| *x > 0.0),
            tool["kind"].as_str(),
        ) else {
            continue;
        };
        let Some(smaller) = unused.iter().find_map(|other| {
            let tool = tools[other];
            let d = number(tool, "diameter")?;
            (tool["kind"].as_str() == Some(kind) && d > 0.0 && d < diameter).then_some((*other, d))
        }) else {
            continue;
        };
        out.push(build(label, Spec {
            rule: "PRJ-TOOL-07",
            severity: Severity::Note,
            what: format!("tool `{name}` is used once and the project also defines unused `{}` at {}", smaller.0, smaller.1),
            detail: format!("tool {name}"),
            why: "A smaller tool of the same kind can sometimes finish a one-off cut, leaving the larger tool for the roughing or the rest of the project; whether it can here depends on the geometry the project file does not carry.".into(),
            values: Some((format!("used once: {name} (diameter {diameter})"), format!("unused smaller: {} (diameter {})", smaller.0, smaller.1))),
            fixes: vec![("Check whether the smaller tool can make this one cut, and use it if it can.", "A smaller tool is slower and less stiff; if the geometry needs the larger one, keep this note as it is.")],
        }));
    }
    out
}
