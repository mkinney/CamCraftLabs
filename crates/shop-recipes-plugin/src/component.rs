//! The glue to SolidCraft's plugin contract. Every entry is a recipe, and all run the same way:
//! plan, draw, check the drawn bodies, write the page, show the panel. When a command or a check
//! fails the run fails, and SolidCraft takes the whole run back. Only the WebAssembly build has
//! this file; everything it calls is tested natively in the other modules. The WIT file is the
//! machinability plugin's copy of SolidCraft's (crates/machinability-plugin/wit), world
//! `panel-plugin`.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), commands as of v0.67.0.

wit_bindgen::generate!({ path: "../machinability-plugin/wit", world: "panel-plugin", generate_all });

use crate::length::{Unit, number};
use crate::manifest::{CHECK_COMMAND, PAGE_GRANT};
use crate::panel::{self, PANEL};
use crate::text::{t, tf};
use crate::thing::{Motion, Plan, Thing};
use crate::{check, page, things};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as WitValue};
use craft::plugin::ui::{
    ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode, TableSpec,
    UiEvent, Widget,
};
use craft::plugin::{commands, files, forms, ui};
use serde_json::{Value, json};

struct Plugin;

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

fn run(command: &str, args: &Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| invalid(command, format!("reply: {e}")))
}

// `fn to_wit`: the panel's cells as `ui.set-data` takes them (shared, CamCraftLabs#575).
plugin_panel::wit_data!();

/// Turns the drawn design through `m` and measures each pair at each place, or just beside it where
/// SolidCraft cannot. The page names the places that were measured. Leaves the design at rest.
/// Gives the lines that the page prints, with the lengths in `unit`.
fn turn(m: &Motion, unit: Unit) -> Result<Vec<String>, PluginError> {
    let set = |v: f64| {
        let expression = format!("{} {}", number(v, 4), m.unit);
        run(
            "parameters.change",
            &json!({"name": m.parameter, "expression": expression}),
        )
    };
    let mut smallest = vec![f64::INFINITY; m.pairs.len()];
    let end = m.values.iter().copied().fold(0.0, f64::max);
    let mut places: Vec<f64> = Vec::new();
    for v in &m.values {
        set(*v)?;
        for (pair, least) in m.pairs.iter().zip(&mut smallest) {
            let call = check::clearance_call(pair);
            let (mut reply, mut place) = (run(CHECK_COMMAND, &call)?, *v);
            if !check::measured(&reply) {
                for near in check::beside(*v, end) {
                    set(near)?;
                    (reply, place) = (run(CHECK_COMMAND, &call)?, near);
                    if check::measured(&reply) {
                        break;
                    }
                }
                set(*v)?;
            }
            places.push(place);
            let at = format!("{} {}", number(place, 1), m.unit);
            let gap = check::clearance(&reply, pair, &at).map_err(|e| invalid(m.parameter, e))?;
            *least = least.min(gap);
        }
    }
    set(m.rest)?;
    places.sort_by(f64::total_cmp);
    places.dedup();
    let places: Vec<String> = places.iter().map(|v| number(*v, 1)).collect();
    let words = [("places", &*places.join(", ")), ("unit", m.unit)];
    let mut lines = vec![tf("check.turned", &words)];
    lines.extend(m.pairs.iter().zip(&smallest).map(|(pair, least)| {
        let words = [("a", pair.a), ("b", pair.b), ("gap", &*unit.show(*least))];
        tf("check.gap", &words)
    }));
    Ok(lines)
}

/// Draws the plan and checks what was drawn. Gives the lines that the page prints.
fn draw(plan: &Plan) -> Result<Vec<String>, PluginError> {
    for (command, args) in &plan.script {
        run(command, args)?;
    }
    let measured = run("inspect.measure", &json!({}))?;
    check::volumes(&measured, &plan.volumes).map_err(|e| invalid("volume", e))?;
    let n = plan.volumes.len().to_string();
    let mut checked = vec![tf("check.volumes", &[("n", &n)])];
    if let Some(m) = &plan.motion {
        checked.extend(turn(m, plan.unit)?);
    }
    Ok(checked)
}

/// Writes the page. Without the folder's approval SolidCraft ends the run and takes the drawing
/// back, whatever the plugin makes of the refusal (v0.68.0).
fn save(thing: &Thing, html: &str) -> Result<String, PluginError> {
    let name = format!("{}-recipe.html", thing.id);
    files::write_file(PAGE_GRANT, &name, html.as_bytes())?;
    Ok(name)
}

fn make(thing: &Thing, params: &Value) -> Result<Value, PluginError> {
    let list = run("parameters.list", &json!({"filter": "user"}))?;
    if check::has_prefix(&list, thing.prefix) {
        return Err(invalid(
            thing.id,
            tf("error.already_there", &[("prefix", thing.prefix)]),
        ));
    }
    let plan = (thing.plan)(params).map_err(|r| invalid(r.field, r.reason))?;
    let checked = draw(&plan)?;
    let saved = save(thing, &page::html(thing, &plan.recipe, &checked))?;
    let mut status = tf("status.saved", &[("file", &saved)]);
    let unknown = thing.unknown(params).join(", ");
    if !unknown.is_empty() {
        let words = tf("status.unknown", &[("names", &unknown)]);
        status = format!("{words} {status}");
    }
    ui::clear_data(PANEL)?;
    let cells = panel::cells(thing, &plan.recipe, &checked, &status);
    ui::set_data(PANEL, &to_wit(cells))?;
    ui::show_panel(PANEL, true)?;
    let bodies: Vec<Value> = plan
        .volumes
        .iter()
        .map(|(name, v)| json!({"name": name, "volume_mm3": v}))
        .collect();
    Ok(
        json!({"thing": thing.id, "page": saved, "status": status, "checked": checked,
              "bodies": bodies, "recipe": panel::lines(thing, &plan.recipe, &checked)}),
    )
}

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let thing = things::find(&entry).ok_or_else(|| invalid("entry", &entry))?;
        // A press in the panel has no sizes: it opens the form.
        if panel::is_panel_event(&p) {
            forms::open(thing.id, "{}")?;
            return Ok(json!({"opened": thing.id}).to_string());
        }
        make(thing, &p).map(|v| v.to_string())
    }
}

fn table((bind, label): (&str, &str)) -> Widget {
    Widget::Table(TableSpec {
        bind: format!("/{bind}"),
        row_id: "id".into(),
        columns: vec![Column {
            key: "text".into(),
            label: t(label),
            unit: None,
        }],
        select: SelectionMode::None,
        on_select: None,
        on_edit: None,
    })
}

impl exports::craft::plugin::ui_provider::Guest for Plugin {
    /// The same panel as `runtime.ui` in plugin.json (panel::declarations).
    fn describe() -> Declarations {
        let toolbar = panel::buttons()
            .into_iter()
            .map(|(entry, label)| ButtonSpec {
                label,
                icon: None,
                entry: entry.into(),
            })
            .collect();
        let nodes = vec![
            Widget::Group(vec![1, 2, 3]),
            Widget::Toolbar(toolbar),
            table(panel::STATUS),
            table(panel::RECIPE),
        ];
        Declarations {
            ui_version: 1,
            panels: vec![PanelSpec {
                id: PANEL.into(),
                title: t("panel.title"),
                zones: vec![DockZone::Right, DockZone::Bottom],
                layout: Layout {
                    root: 0,
                    nodes: nodes.into_iter().map(|widget| Node { widget }).collect(),
                },
            }],
            workspaces: Vec::new(),
        }
    }

    fn on_event(_event: UiEvent) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_enter(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_exit(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }
}

export!(Plugin);
