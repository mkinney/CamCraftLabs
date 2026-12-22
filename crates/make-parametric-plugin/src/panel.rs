//! The docked panel: a toolbar (Scan, Apply, Rename, Tidy history, Apply tidy), a status line,
//! the table of groups (Use, Name, Value, Used by) and the table of Tidy history's preview (Step,
//! Change; CamCraftLabs#989). A click on a group's row ticks or unticks it; a double-click
//! opens Rename for it. Its declarations
//! as plugin.json's `runtime.ui` holds them come from the same constants as the component's
//! `ui-provider.describe` (component/describe.rs), so the two cannot drift.
//! Provenance: our own code against SolidCraft's panel declarations (docs/plugins.md, "Docked
//! panels", Apache-2.0), v0.67.0.

use crate::group::Group;
use crate::text::{t, tf};
use plugin_panel::Cell;
use serde_json::{Value, json};

/// The panel's id.
pub const PANEL: &str = "make-parametric";
/// The panel's opening height, points.
pub const HEIGHT: f64 = 320.0;
/// The status table's data path.
pub const STATUS: &str = "/status";
/// The groups table's data path.
pub const GROUPS: &str = "/groups";
/// The toolbar: (entry, label key).
pub const BUTTONS: [(&str, &str); 5] = [
    ("scan", "panel.button.scan"),
    ("apply", "panel.button.apply"),
    ("rename", "panel.button.rename"),
    ("tidy", "panel.button.tidy"),
    ("tidy-apply", "panel.button.tidy_apply"),
];
/// The data path of Tidy history's table.
pub const TIDY: &str = "/tidy";
/// Tidy history's table columns: (key, label key).
pub const TIDY_COLUMNS: [(&str, &str); 2] =
    [("step", "panel.col.step"), ("change", "panel.col.change")];
/// The groups table's columns: (key, label key).
pub const COLUMNS: [(&str, &str); 4] = [
    ("use", "panel.col.use"),
    ("name", "panel.col.name"),
    ("value", "panel.col.value"),
    ("used_by", "panel.col.used_by"),
];
/// The status table's one column: (key, label key).
pub const STATUS_COLUMN: (&str, &str) = ("text", "panel.col.status");
/// The entry a click on a group's row runs.
pub const ON_SELECT: &str = "tick";
/// The entry a double-click on a group's row runs (SolidCraft's table `on_edit`).
pub const ON_EDIT: &str = "rename";
/// How many owners the Used by cell names before "…".
pub const OWNERS_SHOWN: usize = 4;

/// The panel's declarations as plugin.json's `runtime.ui`.
pub fn declarations() -> Value {
    let column = |(key, label): (&str, &str)| json!({"key": key, "label": t(label), "unit": null});
    json!({"ui_version": 1, "panels": [{
        "id": PANEL,
        "title": t("panel.title"),
        "zones": ["right", "bottom"],
        "default_height": HEIGHT,
        "layout": {"root": 0, "nodes": [
            {"widget": {"group": [1, 2, 3, 4]}},
            {"widget": {"toolbar": BUTTONS.iter().map(|(entry, label)|
                json!({"label": t(label), "icon": null, "entry": entry})).collect::<Vec<_>>()}},
            {"widget": {"table": {"bind": STATUS, "row_id": "id",
                "columns": [column(STATUS_COLUMN)],
                "select": "none", "on_select": null, "on_edit": null}}},
            {"widget": {"table": {"bind": GROUPS, "row_id": "id",
                "columns": COLUMNS.iter().map(|c| column(*c)).collect::<Vec<_>>(),
                "select": "single", "on_select": ON_SELECT, "on_edit": ON_EDIT}}},
            {"widget": {"table": {"bind": TIDY, "row_id": "id",
                "columns": TIDY_COLUMNS.iter().map(|c| column(*c)).collect::<Vec<_>>(),
                "select": "none", "on_select": null, "on_edit": null}}},
        ]}
    }], "workspaces": []})
}

/// The Used by cell: how many features and sketches, and the first few by name.
pub fn used_by(g: &Group) -> String {
    let owners = g.owners();
    let mut shown: Vec<&str> = owners.iter().take(OWNERS_SHOWN).copied().collect();
    if owners.len() > OWNERS_SHOWN {
        shown.push("…");
    }
    tf(
        "panel.used_by",
        &[
            ("n", &owners.len().to_string()),
            ("owners", &shown.join(", ")),
        ],
    )
}

/// The cells of the groups table and the status line (the panel is cleared first: `set-data`
/// cannot take a row away).
pub fn cells(groups: &[Group], status: &str) -> Vec<(String, Cell)> {
    let mut out = status_cells(status);
    for (k, g) in groups.iter().enumerate() {
        let tick = if g.ticked {
            t("panel.ticked")
        } else {
            t("panel.unticked")
        };
        for (key, value) in [
            ("id", g.id.clone()),
            ("use", tick),
            ("name", g.name.clone()),
            ("value", g.display.clone()),
            ("used_by", used_by(g)),
        ] {
            out.push((format!("{GROUPS}/{k}/{key}"), Cell::Text(value)));
        }
    }
    out
}

/// The status line's cells.
pub fn status_cells(status: &str) -> Vec<(String, Cell)> {
    vec![
        (format!("{STATUS}/0/id"), Cell::Text("status".into())),
        (format!("{STATUS}/0/text"), Cell::Text(status.to_string())),
    ]
}

/// The cells of Tidy history's table, one row per (step, change), and the status line. The
/// panel is cleared first, so the groups table stays empty until the next Scan.
pub fn tidy_cells(rows: &[(String, String)], status: &str) -> Vec<(String, Cell)> {
    let mut out = status_cells(status);
    for (k, (step, change)) in rows.iter().enumerate() {
        let id = format!("t{k}");
        for (key, value) in [("id", &id), ("step", step), ("change", change)] {
            out.push((format!("{TIDY}/{k}/{key}"), Cell::Text(value.clone())));
        }
    }
    out
}

/// The status after a scan of `groups`.
pub fn scanned(groups: &[Group]) -> String {
    if groups.is_empty() {
        return t("status.nothing");
    }
    let inputs: usize = groups.iter().map(|g| g.members.len()).sum();
    let ticked = groups.iter().filter(|g| g.ticked).count();
    tf(
        "status.scanned",
        &[
            ("groups", &groups.len().to_string()),
            ("inputs", &inputs.to_string()),
            ("ticked", &ticked.to_string()),
        ],
    )
}

/// True when `params` are a click in the panel (they carry the panel event).
pub fn is_panel_event(params: &Value) -> bool {
    params.get("panel").and_then(Value::as_str) == Some(PANEL)
}

/// The row a panel event names: the clicked or last picked group's id.
pub fn event_row(params: &Value) -> Option<String> {
    params
        .get("row")
        .and_then(Value::as_str)
        .filter(|r| !r.is_empty())
        .map(String::from)
}
