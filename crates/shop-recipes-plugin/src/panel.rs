//! The docked panel: a button for each recipe, the status, and the recipe as rows, so that it can
//! be read beside the design with no page. Its declarations as plugin.json's `runtime.ui` holds
//! them come from the same constants as the component's `ui-provider.describe`.
//! Provenance: our own code against SolidCraft's panel declarations (docs/plugins.md, "Docked
//! panels", Apache-2.0), v0.67.0.

use crate::page;
use crate::text::t;
use crate::thing::{Recipe, Thing};
use crate::things;
use plugin_panel::{Cell, WIDTH, cell_row, wrap};
use serde_json::{Value, json};

/// The panel's id.
pub const PANEL: &str = "shop-recipes";
/// The panel's opening height, points.
pub const HEIGHT: f64 = 640.0;
/// The two tables' data names, each with the catalog key of its column.
pub const STATUS: (&str, &str) = ("status", "panel.col.status");
pub const RECIPE: (&str, &str) = ("recipe", "panel.col.recipe");

/// The buttons: (entry, label).
pub fn buttons() -> Vec<(&'static str, String)> {
    things::ALL.iter().map(|x| (x.id, t(x.button))).collect()
}

/// The panel's declarations as plugin.json's `runtime.ui`.
pub fn declarations() -> Value {
    let table = |(bind, label): (&str, &str)| {
        json!({"widget": {"table": {"bind": format!("/{bind}"), "row_id": "id",
            "columns": [{"key": "text", "label": t(label), "unit": null}],
            "select": "none", "on_select": null, "on_edit": null}}})
    };
    let toolbar: Vec<Value> = buttons()
        .into_iter()
        .map(|(entry, label)| json!({"label": label, "icon": null, "entry": entry}))
        .collect();
    json!({"ui_version": 1, "panels": [{
        "id": PANEL,
        "title": t("panel.title"),
        "zones": ["right", "bottom"],
        "default_height": HEIGHT,
        "layout": {"root": 0, "nodes": [
            {"widget": {"group": [1, 2, 3]}},
            {"widget": {"toolbar": toolbar}},
            table(STATUS),
            table(RECIPE),
        ]}
    }], "workspaces": []})
}

/// `texts` as the rows of a table, each broken to the panel's width.
fn rows(bind: &str, texts: &[String]) -> Vec<(String, Cell)> {
    texts
        .iter()
        .flat_map(|x| wrap(x, WIDTH))
        .enumerate()
        .flat_map(|(k, row)| cell_row(bind, k, &format!("{bind}{k}"), &row))
        .collect()
}

pub fn status_cells(status: &str) -> Vec<(String, Cell)> {
    rows(STATUS.0, &[status.to_string()])
}

/// The recipe in the page's order; the pictures are on the page only.
pub fn lines(thing: &Thing, r: &Recipe, checked: &[String]) -> Vec<String> {
    let mut out = vec![r.title.clone(), r.does.clone()];
    let part = |out: &mut Vec<String>, key: &str, items: Vec<String>| {
        if !items.is_empty() {
            out.push(format!("== {} ==", t(key)));
            out.extend(items);
        }
    };
    let pairs = |rows: &[(String, String)]| -> Vec<String> {
        rows.iter().map(|(a, b)| format!("{a}: {b}")).collect()
    };
    let bullets =
        |rows: &[String]| -> Vec<String> { rows.iter().map(|x| format!("- {x}")).collect() };
    part(&mut out, "page.danger", bullets(&r.dangers));
    out.push(r.made.clone());
    part(&mut out, "page.words", pairs(&r.words));
    part(&mut out, "page.sizes", pairs(&r.sizes));
    part(&mut out, "page.buy", bullets(&r.buy));
    part(&mut out, "page.tools", bullets(&r.tools));
    let steps = r.steps.iter().enumerate();
    part(
        &mut out,
        "page.steps",
        steps
            .map(|(k, s)| format!("{}. {} {}", k + 1, s.title, s.text))
            .collect(),
    );
    let mut ways: Vec<String> = r.ways.rows.iter().map(|w| w.join("; ")).collect();
    ways.push(r.ways.note.clone());
    part(&mut out, "page.ways", ways);
    part(&mut out, "page.checked", bullets(checked));
    part(&mut out, "page.limits", bullets(&r.limits));
    let named = page::sources(thing, &r.sources);
    part(
        &mut out,
        "page.sources",
        named.iter().map(|(a, b)| format!("- {a} {b}")).collect(),
    );
    out
}

/// The cells of the whole panel.
pub fn cells(thing: &Thing, r: &Recipe, checked: &[String], status: &str) -> Vec<(String, Cell)> {
    let mut out = status_cells(status);
    out.extend(rows(RECIPE.0, &lines(thing, r, checked)));
    out
}

/// True when `params` are a press in the panel (they carry the panel event).
pub fn is_panel_event(params: &Value) -> bool {
    params.get("panel").and_then(Value::as_str) == Some(PANEL)
}
