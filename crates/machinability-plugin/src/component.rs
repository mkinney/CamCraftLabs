//! The glue to SolidCraft's plugin contract (wit/plugin.wit, world `machinability`): the
//! entries `rate`, `show`, `settings` and `changed`, and the panel's declarations. Only the
//! WebAssembly build has it; everything it calls is tested natively in the other modules.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

wit_bindgen::generate!({ path: "wit", world: "machinability", generate_all });

use crate::options::{self, PANEL};
use crate::report::{self, Cell};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as WitValue};
use craft::plugin::ui::{
    ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode, TableSpec,
    UiEvent, Widget,
};
use craft::plugin::{commands, control, design_state, files, forms, log, ui, user_storage};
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

fn stored(key: &str) -> Result<Option<Value>, PluginError> {
    Ok(user_storage::get(key)?.and_then(|t| serde_json::from_str(&t).ok()))
}

fn bodies() -> Result<Vec<String>, PluginError> {
    let reply = run("inspect.measure", &json!({"names_only": true}))?;
    Ok(crate::body_names(&reply))
}

fn to_wit(cells: Vec<(String, Cell)>) -> Vec<Datum> {
    cells
        .into_iter()
        .map(|(path, c)| Datum {
            path,
            value: match c {
                Cell::Text(t) => WitValue::Text(t),
                Cell::Number(x) => WitValue::Number(x),
                Cell::Integer(n) => WitValue::Integer(n),
            },
        })
        .collect()
}

/// STEP text is ASCII by the standard; a file that is not UTF-8 is read as ISO-8859-1.
fn step_text(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => e.into_bytes().iter().map(|&c| c as char).collect(),
    }
}

/// Memory this run grew to, for the limits in the guide. (Fuel is SolidCraft's to report: its
/// `craft:host/limits` is not linked for a panel plugin in 0.60.2.)
fn usage() -> Value {
    let pages = core::arch::wasm32::memory_size(0) as u64;
    json!({"memory_bytes": pages * 65536, "memory_limit_bytes": crate::manifest::MEMORY_MIB << 20})
}

fn rate(params: &Value) -> Result<Value, PluginError> {
    let values = if options::is_panel_event(params) {
        stored("settings")?.unwrap_or_else(|| json!({}))
    } else {
        options::dialog_values(params)
    };
    let s = options::settings(&values).map_err(|e| invalid("params", e))?;
    if let Some(save) = options::settings_to_save(params) {
        user_storage::set("settings", &save.to_string())?;
    }
    control::progress(0.05, "reading the bodies");
    let bodies = bodies()?;
    if bodies.is_empty() {
        return Err(PluginError::Unsupported(
            "the design has no body to rate".into(),
        ));
    }
    control::progress(0.1, "exporting the design to STEP");
    let path = format!("grant:{}", crate::manifest::step_file());
    run("file.export_step", &json!({ "path": path }))?;
    let text = step_text(files::read_file(crate::WORK_GRANT, crate::STEP_FILE)?);
    control::progress(0.2, "naming the faces");
    // Naming is best effort: a body SolidCraft cannot list leaves its faces as `face <n>` and
    // the rating stands; the log says why.
    let model_faces: Vec<Value> = bodies
        .iter()
        .take(crate::MAX_NAMED_BODIES)
        .map(|b| {
            run("model.faces", &json!({ "body": b })).unwrap_or_else(|e| {
                let why = format!("machinability: model.faces of {b} failed ({e:?}); its faces are numbered, not named");
                log::log(log::Level::Warn, &why);
                Value::Null
            })
        })
        .collect();
    control::progress(0.3, "checking the part");
    let rated = crate::rate(&text, &s, &bodies, &model_faces).map_err(PluginError::Unsupported)?;
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &to_wit(rated.cells))?;
    ui::show_panel(PANEL, true)?;
    let token = design_state::get_token()?;
    user_storage::set("rated", &token)?;
    let mut reply = rated.reply;
    let used = usage();
    log::log(
        log::Level::Info,
        &format!("machinability: {} faces, usage {used}", reply["faces"]),
    );
    reply["usage"] = used;
    Ok(reply)
}

fn show(params: &Value) -> Result<Value, PluginError> {
    let row = params
        .get("row")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("row", "click a finding in the panel first"))?;
    let args = crate::select_params(row, &bodies()?).map_err(|e| invalid("row", e))?;
    let reply = run("select.set", &args)?;
    Ok(json!({"selected": reply.get("selected").cloned().unwrap_or(Value::Null)}))
}

fn settings() -> Result<Value, PluginError> {
    let values = stored("settings")?.unwrap_or_else(|| json!({}));
    forms::open("rate", &values.to_string())?;
    Ok(json!({"opened": "rate"}))
}

/// The `design.changed` listener (and the same check from the Plugins menu): when the design is
/// not the one that was rated, the panel says so. A listener may not export or analyze (it is
/// read-only, with a small budget), so it does not rate again by itself.
fn changed(params: &Value) -> Result<Value, PluginError> {
    let Some(rated) = stored("rated")? else {
        return Ok(json!({"rated": false}));
    };
    let now = match options::event_design(params) {
        Some(d) => d,
        None => serde_json::from_str(&design_state::get_token()?).unwrap_or(Value::Null),
    };
    let stale = now != rated;
    if stale {
        let text = "The design has changed since this rating: press Rate again.";
        ui::set_data(PANEL, &to_wit(report::status(text)))?;
    }
    Ok(json!({"rated": true, "stale": stale}))
}

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let reply = match entry.as_str() {
            "rate" => rate(&p)?,
            "show" => show(&p)?,
            "settings" => settings()?,
            "changed" => changed(&p)?,
            _ => return Err(invalid("entry", format!("no entry `{entry}`"))),
        };
        Ok(reply.to_string())
    }
}

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .into()
}

fn opt(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(String::from)
}

fn widget(w: &Value) -> Widget {
    if let Some(children) = w.get("group").and_then(Value::as_array) {
        return Widget::Group(
            children
                .iter()
                .filter_map(|c| c.as_u64())
                .map(|c| c as u32)
                .collect(),
        );
    }
    if let Some(buttons) = w.get("toolbar").and_then(Value::as_array) {
        return Widget::Toolbar(
            buttons
                .iter()
                .map(|b| ButtonSpec {
                    label: s(b, "label"),
                    icon: opt(b, "icon"),
                    entry: s(b, "entry"),
                })
                .collect(),
        );
    }
    if let Some(t) = w.get("table") {
        let columns = t
            .get("columns")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        return Widget::Table(TableSpec {
            bind: s(t, "bind"),
            row_id: s(t, "row_id"),
            columns: columns
                .iter()
                .map(|c| Column {
                    key: s(c, "key"),
                    label: s(c, "label"),
                    unit: opt(c, "unit"),
                })
                .collect(),
            select: match t.get("select").and_then(Value::as_str) {
                Some("single") => SelectionMode::Single,
                Some("multi") => SelectionMode::Multi,
                _ => SelectionMode::None,
            },
            on_select: opt(t, "on_select"),
            on_edit: opt(t, "on_edit"),
        });
    }
    Widget::Text(s(w, "text"))
}

impl exports::craft::plugin::ui_provider::Guest for Plugin {
    /// The same panel as `runtime.ui` in plugin.json, from the one definition in report.rs.
    fn describe() -> Declarations {
        let d = report::panel_declarations();
        let panels = d["panels"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|p| PanelSpec {
                id: s(p, "id"),
                title: s(p, "title"),
                zones: vec![DockZone::Right, DockZone::Bottom],
                layout: Layout {
                    root: 0,
                    nodes: p["layout"]["nodes"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .iter()
                        .map(|n| Node {
                            widget: widget(&n["widget"]),
                        })
                        .collect(),
                },
            })
            .collect();
        Declarations {
            ui_version: 1,
            panels,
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
