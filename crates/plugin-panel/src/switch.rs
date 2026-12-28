//! The buttons that are grey while they cannot do anything: each is bound to a flag of the panel's
//! data, and a flag that is not there is off (SolidCraft v0.75.0 `docs/plugins.md`, `enabled`). A
//! plugin says which entries work now; its panel says in words why another one does not.
//! Provenance: our own code against SolidCraft's panel widgets (Apache-2.0), v0.75.0.

use crate::{Cell, Widget};

/// The path of the flag of the button `entry`.
pub fn path(entry: &str) -> String {
    // No `format!`: SolidCraft calls `describe` before the listener too, on its fixed fuel.
    let mut out = String::with_capacity(4 + entry.len());
    out.push_str("/on/");
    out.push_str(entry);
    out
}

/// The entries of the buttons of `layout` that can be grey.
pub fn switched(layout: &'static [Widget]) -> impl Iterator<Item = &'static str> {
    layout
        .iter()
        .flat_map(|w| match w {
            Widget::Switched(buttons) => *buttons,
            _ => &[],
        })
        .map(|(entry, _)| *entry)
}

/// The cells that turn the buttons `entries` on, or off.
pub fn cells<S: AsRef<str>>(entries: impl IntoIterator<Item = S>, on: bool) -> Vec<(String, Cell)> {
    let cell = |entry: S| (path(entry.as_ref()), Cell::Flag(on));
    entries.into_iter().map(cell).collect()
}
