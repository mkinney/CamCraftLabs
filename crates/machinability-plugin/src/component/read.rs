//! Reads the part of the open design: SolidCraft exports it to the approved folder as STEP, and it is
//! put into its component's own axes (placed.rs, CamCraftLabs#1446). The bodies that Show jaws drew
//! are left out (CamCraftLabs#1250), so the rating, the mass and the setup plan never count them, and
//! a copy is the same part again: a part that is placed twice is read once.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{files, user_storage};
use super::{run, stored};
use crate::copies::own_and_copies;
use crate::frame::export_in_place;
use crate::placed::{Export, Part, export};
use crate::text::t;
use plugin_panel::folder;
use serde_json::{Value, json};

/// The part of the design by way of `file` in the work folder: `all` is every body of the design and
/// `parts` the part's bodies (`machinability::jaws::parts`). The inner error says why the file does
/// not read.
pub(super) fn part(
    file: &str,
    all: &[String],
    parts: &[String],
) -> Result<Result<Part, String>, PluginError> {
    let list: Value = run("component.list", &json!({"compact": true, "bodies": true}))?;
    let own = match parts {
        // One body is no copy of another one.
        [_] => parts.to_vec(),
        _ => own_and_copies(&list, parts.to_vec()).0,
    };
    let how = export(&list, &own, parts.len() < all.len());
    let path = format!("grant:{}/{file}", crate::WORK_GRANT);
    let params = match how {
        Export::Whole => json!({ "path": path }),
        Export::Named => export_in_place(&own, &path),
    };
    let reply = run("file.export_step", &params)?;
    if let Some(folder) = folder::of(&reply) {
        user_storage::set(folder::KEY, &json!(folder).to_string())?;
    }
    let text = crate::step_from_bytes(files::read_file(crate::WORK_GRANT, file)?);
    let brep = match crate::read(&text) {
        Ok(brep) => brep,
        Err(why) => return Ok(Err(why)),
    };
    drop(text);
    Ok(Ok(match how {
        Export::Whole => Part::whole(brep, &list, &own),
        Export::Named => Part::named(brep, &list, &own, || run("inspect.measure", &json!({})))?,
    }))
}

/// `file` of the work folder by its full path, as the last export named the folder.
pub(super) fn full_name(file: &str) -> Result<String, PluginError> {
    let kept = stored(folder::KEY)?;
    let kept = kept.as_ref().and_then(Value::as_str);
    Ok(folder::named(kept, file))
}

/// [`part`] for a fix: it needs the place that SolidCraft's commands work on.
pub(super) fn to_fix(file: &str, all: &[String], parts: &[String]) -> Result<Part, PluginError> {
    let part = part(file, all, parts)?.and_then(Part::all_read);
    let part = part.map_err(PluginError::Unsupported)?;
    if part.known {
        Ok(part)
    } else {
        Err(PluginError::Unsupported(t("fix.place").into()))
    }
}

/// The part that a fix changed.
pub(super) fn fixed(all: &[String], parts: &[String]) -> Result<Part, PluginError> {
    let after = part(crate::fix::FIXED_FILE, all, parts)?;
    after
        .and_then(Part::all_read)
        .map_err(|e| PluginError::Unsupported(crate::text::tf("fix.unreadable", &[("reason", &e)])))
}
