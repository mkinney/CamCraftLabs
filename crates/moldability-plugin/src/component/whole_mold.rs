//! The host calls of `check-mold` (check_mold.rs): read-only, no file, no storage, no panel.
//! Provenance: our own code.

use super::craft::plugin::types::PluginError;
use super::{components, invalid, limits, parts, run, to_failure};
use crate::built::{Built, built};
use crate::check_mold::{found, missing, wanted};
use crate::check_part::at_most;
use crate::direct::{self, Listed};
use crate::failure;
use crate::in_place::{in_moved_component, owning};
use crate::mesh_size::chord;
use crate::text::{t, tf};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The reply of the look at a mold, and its findings.
type Looked = (Value, Vec<findings::Finding>);

fn checked(params: &Value) -> Result<Looked, PluginError> {
    let ask = wanted(params).map_err(|e| invalid("params", e))?;
    let names = ask.bodies();
    missing(&names, &parts()?).map_err(PluginError::Unsupported)?;
    at_most(names.len()).map_err(PluginError::Unsupported)?;
    // SolidCraft meshes a body only under its component's own name (CamCraftLabs#1382).
    let list = components()?;
    if let Some(copy) = names.iter().find(|name| owning(&list, name).is_none()) {
        return Err(PluginError::Unsupported(tf(
            "error.check_part.copy",
            &[("body", copy)],
        )));
    }
    let mut read = BTreeMap::new();
    let mut all = Vec::with_capacity(names.len());
    for name in &names {
        let faces = run("model.faces", &json!({ "body": name }))?;
        let chord = chord(&faces).map_err(PluginError::Unsupported)?;
        let edges = run("model.edges", &json!({ "body": name }))?;
        let mesh = run("model.mesh", &json!({"body": name, "tolerance": chord}))?;
        all.push((Listed { faces, edges, mesh }, chord));
    }
    // The bodies of a mold must stand where their meshes say, each beside the others.
    if in_moved_component(&all, || Ok(list.clone()))? {
        return Err(PluginError::Unsupported(t("error.direct.mesh").into()));
    }
    // A piece that is too large for the memory is refused here, as a part is (memory.rs).
    let (mut memory, plain) = (limits::memory(), mold::Settings::default());
    for (name, one) in names.iter().zip(all) {
        // A piece whose mesh comes in another order than its faces is read by its smooth patches
        // (whole.rs): the check asks of each face whether it lies on the master.
        let brep = direct::brep(std::slice::from_ref(&one))
            .or_else(|first| crate::whole::in_patches(&one.0).map_err(|_| first))
            .map_err(PluginError::Unsupported)?;
        crate::memory::check(&brep, &plain, Some(memory)).map_err(PluginError::Unsupported)?;
        // All pieces are held at once: what this one needs is not there for the next.
        let held = crate::memory::need(&brep, &plain).saturating_sub(crate::memory::FIXED_BYTES);
        memory.free = memory.free.saturating_sub(held);
        read.insert(name.clone(), brep);
    }
    found(&ask, &read).map_err(PluginError::Unsupported)
}

/// The pieces of a silicone mold that stands built among `bodies`, with its part; `bodies` is
/// then the part alone. None for another process, and for a design without silicone in it.
pub(super) fn built_of(
    process: &str,
    bodies: &mut Vec<String>,
) -> Result<Option<(Built, String)>, PluginError> {
    if !mold::silicone_check::is_silicone_check(process) {
        return Ok(None);
    }
    let Some(found) = built(bodies) else {
        return Ok(None);
    };
    let part = found.part().map_err(PluginError::Unsupported)?.clone();
    *bodies = vec![part.clone()];
    Ok(Some((found, part)))
}

/// Looks at the built mold before its part is checked: the reply, and `into` the findings with
/// the name of their body in front, which the check of the part takes into its own
/// (silicone_ask.rs). A look that could not be made leaves its reason there: the check is then
/// not whole (steps/open.rs).
pub(super) fn looked(
    built: Option<&(Built, String)>,
    into: &mut mold::silicone_ask::SiliconeAsk,
) -> Result<Option<Value>, PluginError> {
    let Some((found, part)) = built else {
        return Ok(None);
    };
    let (reply, mut list) = refusal(checked(&found.params(part)))?;
    for f in &mut list {
        // The panel and the shop report say what was found, so the body stands there.
        if let Some(body) = &f.location.file {
            f.what = format!("{body}: {}", f.what);
        }
    }
    into.built = list;
    if reply["checked"] == json!(false) {
        into.built_refused = reply["error"].as_str().map(String::from);
    }
    Ok(Some(reply))
}

/// Says what the look at the built mold found in the panel's details and in the reply.
pub(super) fn add(
    checked: &mut crate::Checked,
    built: Option<&(Built, String)>,
    reply: Option<Value>,
) {
    let (Some((found, part)), Some(reply)) = (built, reply) else {
        return;
    };
    let mut lines = vec![found.line(part)];
    lines.extend(crate::built::lines(&reply));
    let said = lines.iter().map(|l| crate::report::sentence(l));
    checked.panel.details.extend(said);
    checked.reply["mold"] = reply;
    checked.reply["mold_lines"] = json!(lines);
}

/// A look that could not be made is a reply too: only a cancel stays an error.
fn refusal(looked: Result<Looked, PluginError>) -> Result<Looked, PluginError> {
    match looked {
        Err(PluginError::Cancelled) => Err(PluginError::Cancelled),
        Err(e) => {
            let problem = failure::plain(&to_failure(&e)).problem;
            let todo = t("failure.mold.todo");
            let reply = json!({"schema": crate::reply::SCHEMA, "checked": false, "error": problem, "what_to_do": todo});
            Ok((reply, Vec::new()))
        }
        reply => reply,
    }
}

/// The reply of the look at a mold, or of one that could not be made.
pub fn entry(params: &Value) -> Result<Value, PluginError> {
    refusal(checked(params)).map(|(reply, _)| reply)
}
