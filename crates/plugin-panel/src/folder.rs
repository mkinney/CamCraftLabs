//! The full name of a file that a plugin writes to its approved folder (CamCraftLabs#1498). The plugin
//! knows the folder only by the name of its grant, but a command that writes a file there names it
//! by its full path in its reply (SolidCraft v0.75.0 `docs/plugins.md`, "Commands and permissions").
//! Provenance: our own code against SolidCraft's plugin contract (Apache-2.0), v0.75.0.

use serde_json::Value;

/// The user-storage key of the folder.
pub const KEY: &str = "work_folder";

/// The folder, with the separator at its end, of the file that the reply of `file.export_step` names.
pub fn of(reply: &Value) -> Option<&str> {
    let path = reply.get("path")?.as_str()?;
    let end = path.rfind(['/', '\\'])?;
    path.get(..=end)
}

/// `file` with its `folder`; the bare name while the folder is not known.
pub fn full(folder: Option<&str>, file: &str) -> String {
    format!("{}{file}", folder.unwrap_or_default())
}

/// `file` with its `folder` after it in brackets, the file name first so that it stays in sight when the
/// folder is long (CamCraftLabs#1512), and no word of one language between them; the bare name while the folder is not known.
pub fn named(folder: Option<&str>, file: &str) -> String {
    match folder {
        Some(folder) => format!("{file} ({folder})"),
        None => file.to_string(),
    }
}
