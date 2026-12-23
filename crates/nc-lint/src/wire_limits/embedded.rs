//! The machine files built into the binary by `build.rs` (CamCraftLabs#1086). Provenance: the
//! files of `machines/wire-edm/`.

use super::WireMachine;

include!(concat!(env!("OUT_DIR"), "/wire_machines.rs"));

/// The machine with this id (the file name without `.toml`).
pub fn builtin(id: &str) -> Result<WireMachine, String> {
    match FILES.iter().find(|(i, _)| *i == id) {
        Some((_, text)) => WireMachine::from_toml(text).map_err(|e| format!("{id}: {e}")),
        None => Err(format!(
            "unknown machine `{id}`; one of: {}",
            FILES.iter().map(|f| f.0).collect::<Vec<_>>().join(", ")
        )),
    }
}

/// Every machine with its id, sorted by id.
pub fn builtin_all() -> Result<Vec<(&'static str, WireMachine)>, String> {
    let read = |(id, _): &(&'static str, &str)| builtin(id).map(|m| (*id, m));
    FILES.iter().map(read).collect()
}

/// Whether a machine of `machines/wire-edm/` has this control: a wire EDM rule set.
pub fn is_wire_control(control: &str) -> bool {
    builtin_all().is_ok_and(|all| {
        all.iter()
            .any(|(_, m)| m.control.as_deref() == Some(control))
    })
}
