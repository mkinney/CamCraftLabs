//! A fix changes the part's body alone (CamCraftLabs#1250). A design may hold fixture bodies that
//! touch the part: the jaws of Show jaws, or a base plate of the user. A `solid.cylinder` without
//! `targets` cuts or joins every body it meets, and a `solid.fillet`, `solid.offset_face` or
//! `solid.draft` without `body` looks its points up on every body. So each command of a fix names
//! the part's body.
//! Provenance: our own code against SolidCraft's commands (Apache-2.0), v0.60.2, which takes
//! `body` on all three; `solid.draft` is the Moldability plugin's fix (CamCraftLabs#1305).

use serde_json::{Value, json};

/// The parameters of a fix's `command`, limited to `body`. A `timeline.*` command and
/// `solid.convert_blend` name the feature they change, so they stay as they are.
pub fn on_body(command: &str, params: &Value, body: &str) -> Value {
    let mut out = params.clone();
    match command {
        "solid.cylinder" => out["targets"] = json!([body]),
        "solid.fillet" | "solid.offset_face" | "solid.draft" => out["body"] = body.into(),
        _ => {}
    }
    out
}
