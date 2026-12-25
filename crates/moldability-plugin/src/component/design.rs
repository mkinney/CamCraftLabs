//! The part of the open design, without the fixture bodies that the Machinability plugin draws round
//! it (CamCraftLabs#1085, `machinability::jaws`): the check and Make mold leave them out.
//! Provenance: our own code.

use super::craft::plugin::files;
use super::craft::plugin::types::PluginError;
use super::{bodies, run, step_text};
use machinability::jaws;
use serde_json::json;

/// The bodies of the part.
pub(super) fn parts() -> Result<Vec<String>, PluginError> {
    Ok(jaws::parts(&bodies()?))
}

/// The part as STEP text, by way of the approved folder: the part bodies only when the design holds
/// fixture bodies, the whole design otherwise.
pub(super) fn export() -> Result<String, PluginError> {
    let all = bodies()?;
    let parts = jaws::parts(&all);
    let path = format!("grant:{}", crate::manifest::step_file());
    if parts.len() < all.len() {
        run("file.export", &json!({ "bodies": parts, "path": path }))?;
    } else {
        run("file.export_step", &json!({ "path": path }))?;
    }
    Ok(step_text(files::read_file(
        crate::WORK_GRANT,
        crate::STEP_FILE,
    )?))
}
