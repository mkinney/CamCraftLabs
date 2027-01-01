//! The part of the open design, without the fixture bodies that the Machinability plugin draws round
//! it (CamCraftLabs#1085, `machinability::jaws`): the check and Make mold leave them out. Also whether
//! the place of the part is known, for the commands that change it (frame.rs, CamCraftLabs#1382).
//! Provenance: our own code.

use super::craft::plugin::files;
use super::craft::plugin::types::PluginError;
use super::quiet::user_storage;
use super::{bodies, run, step_text, stored};
use crate::frame::{Place, export_in_place, of_body};
use crate::in_place::own_and_copies;
use crate::text::t;
use machinability::jaws;
use plugin_panel::{export, folder};
use serde_json::{Value, json};
use std::cell::RefCell;

thread_local! {
    /// The work folder, as the export of this run named it.
    static FOLDER: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The bodies of the part, each copy of a component too.
pub(super) fn parts() -> Result<Vec<String>, PluginError> {
    Ok(jaws::parts(&bodies()?))
}

/// The components, their placements and the names of their own bodies.
pub(super) fn components() -> Result<Value, PluginError> {
    run("component.list", &json!({"compact": true, "bodies": true}))
}

/// The bodies that a check reads, and the copies that it leaves out: a copy is the same part again
/// and read as one part with the first it would hide it from the pull (CamCraftLabs#1382).
pub(super) fn to_check() -> Result<(Vec<String>, Vec<String>), PluginError> {
    let all = parts()?;
    // One body is no copy of another one: SolidCraft is not asked.
    if all.len() < 2 {
        return Ok((all, Vec::new()));
    }
    Ok(own_and_copies(&components()?, all))
}

/// The `select.set` parameters for a finding's `row`; the inner error says why it selects nothing.
/// Each entry that goes from a finding to its body goes through here.
pub(super) fn selection(row: &str) -> Result<Result<Value, String>, PluginError> {
    Ok(crate::select_params(row, &parts()?))
}

/// `bodies` as STEP text, by way of the approved folder. The bodies are named, always, and the file is
/// flat ([`export_in_place`]): each one is where it stands in the design, also a part in a moved or
/// turned component. Otherwise it writes the components of a design as an assembly, with each part in its
/// component's own coordinates, and the check read a moved part at its old place
/// (CamCraftLabs#1382). The fixture bodies and the copies are left out by the same list.
pub(super) fn export(bodies: &[String]) -> Result<String, PluginError> {
    let path = format!("grant:{}", crate::manifest::step_file());
    // Another run may write its part to the same file (CamCraftLabs#1631).
    let params = export::stamped(export_in_place(bodies, &path));
    let own = export::own(
        || run("file.export_step", &params),
        || files::read_file(crate::WORK_GRANT, crate::STEP_FILE),
        export::spin,
    )?;
    let Some((reply, bytes)) = own else {
        return Err(PluginError::Unsupported(t("error.folder_busy").into()));
    };
    if let Some(folder) = folder::of(&reply) {
        user_storage::set(folder::KEY, &json!(folder).to_string())?;
        // The call of a program keeps nothing, and its reply names its files too.
        FOLDER.set(Some(folder.to_string()));
    }
    Ok(step_text(bytes))
}

/// `file` of the work folder by its full path, as the last export named the folder.
pub(super) fn full_name(file: &str) -> Result<String, PluginError> {
    let kept = stored(folder::KEY)?.and_then(|v| v.as_str().map(String::from));
    let folder = FOLDER.with_borrow(Option::clone).or(kept);
    Ok(folder::named(folder.as_deref(), file))
}

/// Why nothing can be changed on the part `body`: the list does not say where it is. SolidCraft takes
/// the points of a command where the part stands in the design, as the check gives them.
pub(super) fn no_place(body: &str) -> Result<Option<&'static str>, PluginError> {
    let unknown = of_body(&components()?, body) == Place::Unknown;
    Ok(unknown.then(|| t("fix.place")))
}

/// **Export report** (CamCraftLabs#574): checks the design again, so the report is of the shape
/// that is open, and writes the shop report as one web page to the approved folder (page.rs).
pub(super) fn export_report(params: &Value) -> Result<Value, PluginError> {
    let checked = super::run_check(params)?;
    let page = crate::page::html(&checked);
    files::write_file(crate::WORK_GRANT, crate::REPORT_FILE, page.as_bytes())?;
    let name = full_name(crate::REPORT_FILE)?;
    super::status(&crate::text::tf("status.exported", &[("file", &name)]))?;
    let mut reply = checked.reply;
    reply["saved"] = json!(crate::REPORT_FILE);
    Ok(reply)
}
