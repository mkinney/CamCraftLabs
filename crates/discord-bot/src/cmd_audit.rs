//! `/audit <file>`: project review of an attached `.camproj`, from the `camcraft-audit` crate
//! (CamCraftLabs#19). It runs on a worker after the bot answered "working". The project text
//! is read in memory and dropped; nothing is written to disk. Our own code.

use camcraft_audit::audit_project::audit;

use crate::attach::{Fetch, Located, download};
use crate::reply::{Reply, file_answer};

/// Largest project accepted, in bytes: the limit of the audit tool's own file reader.
pub const MAX_BYTES: usize = camcraft_audit::files::MAX_BYTES as usize;

/// The checks that need no download: the file kind.
pub fn check(at: &Located) -> Result<(), Reply> {
    if at.name.to_ascii_lowercase().ends_with(".camproj") {
        Ok(())
    } else {
        Err(Reply::new(
            "I audit CamCraft project files only: attach a `.camproj` file.",
        ))
    }
}

pub fn run(fetcher: &dyn Fetch, at: &Located) -> Reply {
    let bytes = match download(fetcher, at, MAX_BYTES) {
        Ok(b) => b,
        Err(r) => return r,
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Reply::new("The file is not text. A `.camproj` file is JSON text.");
    };
    let result = audit(&text, &at.name, None);
    drop(text);
    let found = match result {
        Ok(f) => f,
        Err(e) => {
            return Reply::new(format!(
                "I could not audit `{}`: {}. The file was not kept.",
                at.name,
                e.lines().next().unwrap_or("no message")
            ));
        }
    };
    let total = found.len();
    let head = if total == 0 {
        format!(
            "`{}`: no findings from the project checks. That is not a proof that the project is safe.\n",
            at.name
        )
    } else {
        format!("`{}`: {total} finding(s), most serious first.\n", at.name)
    };
    Reply::new(file_answer(&head, &found))
}
