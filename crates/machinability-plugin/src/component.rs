//! The glue to SolidCraft's plugin contract (wit/plugin.wit, world `machinability`): the
//! entries `rate`, `show`, `settings`, `changed` and the Apply fix entries `fix`, `fix-row`,
//! `fix-like` and `fix-all` (CamCraftLabs#264), and the panel's declarations. Only the
//! WebAssembly build has it; everything it calls is tested natively in the other modules.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

wit_bindgen::generate!({ path: "wit", world: "machinability", generate_all });

use crate::options::{self, PANEL};
use crate::report::{self, Cell};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as WitValue};
use craft::plugin::ui::{Declarations, DockZone, Layout, Node, PanelSpec, UiEvent};
use craft::plugin::{commands, control, design_state, files, forms, log, ui, user_storage};
use serde_json::{Value, json};

mod widgets;
use widgets::{s, widget};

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

/// The design's token now (`null` without a design).
fn token() -> Result<Value, PluginError> {
    Ok(serde_json::from_str(&design_state::get_token()?).unwrap_or(Value::Null))
}

/// The design's shape now (rated.rs), from the read-only `inspect.measure`; `None` when
/// SolidCraft cannot measure it, which never counts as the rated shape.
fn shape() -> Option<Value> {
    run("inspect.measure", &json!({}))
        .ok()
        .and_then(|m| crate::rated::shape(&m))
}

/// Stores the rating the panel now shows, with the design's token and shape (rated.rs).
fn remember(token: &Value, status: &str) -> Result<(), PluginError> {
    let record = crate::rated::record(token, shape(), status);
    user_storage::set("rated", &record.to_string())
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
                say(log::Level::Warn, &why);
                Value::Null
            })
        })
        .collect();
    control::progress(0.3, "checking the part");
    let rated = crate::rate(&text, &s, &bodies, &model_faces).map_err(PluginError::Unsupported)?;
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &to_wit(rated.cells))?;
    ui::show_panel(PANEL, true)?;
    remember(&token()?, crate::rated::RATED)?;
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
    // The fix buttons act on the finding clicked last (CamCraftLabs#264).
    user_storage::set("row", &Value::String(row.into()).to_string())?;
    let reply = run("select.set", &args)?;
    Ok(json!({"selected": reply.get("selected").cloned().unwrap_or(Value::Null)}))
}

/// Which findings a fix entry takes.
enum FixFrom {
    /// The `fix` dialog or a tool call: `finding`, `like` or all.
    Params,
    /// A panel button on the finding clicked last: that one, or its group.
    Row { like: bool },
    /// The panel button for every sharp inside corner.
    All,
}

/// The finding number of the row the button's event names (else the row clicked last), while
/// the design still has the shape it was rated with (CamCraftLabs#310: a row click or a new
/// token alone never makes the rating stale). `None` when the shape is no longer the rated one.
fn clicked(params: &Value) -> Result<Option<usize>, PluginError> {
    let last = stored("row")?.and_then(|v| v.as_str().map(String::from));
    let row = crate::rated::row(params, last)
        .ok_or_else(|| invalid("row", "click a sharp corner in the panel's findings first"))?;
    let rated = stored("rated")?.unwrap_or(Value::Null);
    if !crate::rated::is_current(&rated, shape().as_ref()) {
        return Ok(None);
    }
    crate::fix::row_number(&row)
        .map(Some)
        .map_err(|e| invalid("row", e))
}

/// A fix that applies nothing: the panel says which corner stopped it and why, and the call
/// succeeds so that SolidCraft keeps the panel's status (a failed call drops its panel updates).
fn refuse(reply: Value, status: &str) -> Result<Value, PluginError> {
    ui::set_data(PANEL, &to_wit(report::status(status)))?;
    ui::show_panel(PANEL, true)?;
    say(log::Level::Warn, &format!("machinability: {status}"));
    Ok(reply)
}

/// A line in SolidCraft's plugin log, cut to the length SolidCraft takes.
fn say(level: log::Level, text: &str) {
    log::log(level, &crate::fix::clip(text, crate::fix::LOG_BYTES));
}

fn export(file: &str) -> Result<String, PluginError> {
    let path = format!("grant:{}/{file}", crate::WORK_GRANT);
    run("file.export_step", &json!({ "path": path }))?;
    Ok(step_text(files::read_file(crate::WORK_GRANT, file)?))
}

/// Apply fix (CamCraftLabs#264): rounds the chosen sharp inside corners with SolidCraft's own
/// `solid.fillet`, checks the changed design again and shows the new rating. Any error fails
/// the call, and SolidCraft then rolls the whole call back: the design stays as it was. A fix
/// that passes is one undo step.
fn fix(params: &Value, from: FixFrom) -> Result<Value, PluginError> {
    let saved = stored("settings")?.unwrap_or_else(|| json!({}));
    let s =
        options::settings(&options::merged(&saved, params)).map_err(|e| invalid("params", e))?;
    let pick = match from {
        FixFrom::Params => crate::fix::pick(params).map_err(|e| invalid("finding", e))?,
        FixFrom::Row { like } => match clicked(params)? {
            // The rating is of another shape: nothing is changed, and the panel says so.
            None => return refuse(crate::rated::stale_refusal(), crate::rated::STALE_ROW),
            Some(n) if like => machinability::fix::Pick::Like(n),
            Some(n) => machinability::fix::Pick::Numbers(vec![n]),
        },
        FixFrom::All => machinability::fix::Pick::All,
    };
    let radius = match from {
        FixFrom::Params => crate::fix::radius(params, &s).map_err(|e| invalid("radius", e))?,
        _ => machinability::fix::default_radius(&s),
    };
    let bodies = bodies()?;
    if bodies.len() != 1 {
        return Err(PluginError::Unsupported(format!(
            "the fix takes a design with one body; this one has {}",
            bodies.len()
        )));
    }
    control::progress(0.1, "exporting the design to STEP");
    let before = export(crate::STEP_FILE)?;
    control::progress(0.25, "finding the corners");
    let plan = crate::fix::plan(&before, &s, &pick, radius).map_err(PluginError::Unsupported)?;
    // All or none (CamCraftLabs#310): a corner whose walls are too narrow stops the whole fix
    // before anything is changed, and the panel names it.
    let blocked = crate::fix::room(&plan.brep, &plan.targets, plan.radius);
    if !blocked.is_empty() {
        let (reply, status) = crate::fix::refusal(&plan, &blocked, None);
        return refuse(reply, &status);
    }
    control::progress(0.4, "rounding the corners");
    // One `solid.fillet` for all the corners: when SolidCraft refuses it, it changes nothing.
    match run("solid.fillet", &plan.fillet) {
        Ok(_) => {}
        Err(PluginError::CommandFailed(f)) => {
            let (reply, status) = crate::fix::refusal(&plan, &[], Some(&f.reason));
            return refuse(reply, &status);
        }
        Err(e) => return Err(e),
    }
    control::progress(0.55, "checking the changed design");
    let after = export(crate::fix::FIXED_FILE)?;
    let outcome = crate::fix::check(&plan, &after, &s).map_err(PluginError::Unsupported)?;
    control::progress(0.75, "rating the changed design");
    let model_faces: Vec<Value> = bodies
        .iter()
        .map(|b| run("model.faces", &json!({ "body": b })).unwrap_or(Value::Null))
        .collect();
    let rated = crate::rate(&after, &s, &bodies, &model_faces).map_err(PluginError::Unsupported)?;
    let status = crate::fix::status(&outcome);
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &to_wit(rated.cells))?;
    ui::set_data(PANEL, &to_wit(report::status(&status)))?;
    ui::show_panel(PANEL, true)?;
    user_storage::remove("row")?;
    // The panel now shows the rating of the fixed design, so it is stored with the fixed
    // design's shape; the token SolidCraft gives the design when it commits this call is not
    // known yet, so none is stored and `changed` compares the shape (rated.rs).
    remember(&Value::Null, &status)?;
    let mut reply = crate::fix::reply(&outcome);
    reply["sharp_corners_left"] = crate::fix::sharp_left(&rated.reply).into();
    reply["rating"] = rated.reply;
    say(log::Level::Info, &format!("machinability: {status}"));
    Ok(reply)
}

fn settings() -> Result<Value, PluginError> {
    let values = stored("settings")?.unwrap_or_else(|| json!({}));
    forms::open("rate", &values.to_string())?;
    Ok(json!({"opened": "rate"}))
}

/// The `design.changed` listener (and the same check from the Plugins menu): when the design's
/// shape is not the rated one, the panel says so; a new token with the same shape (a row click,
/// a rating, an undo and redo) does not (rated.rs). A listener may not export or analyze (it is
/// read-only, with a small budget), so it does not rate again by itself; `inspect.measure` is a
/// read-only command.
fn changed(params: &Value) -> Result<Value, PluginError> {
    let Some(rated) = stored("rated")? else {
        return Ok(json!({"rated": false}));
    };
    let now = match options::event_design(params) {
        Some(d) => d,
        None => token()?,
    };
    let (reply, text) = crate::rated::freshness(&rated, &now, shape);
    if let Some(text) = text {
        ui::set_data(PANEL, &to_wit(report::status(&text)))?;
    }
    Ok(reply)
}

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let reply = match entry.as_str() {
            "rate" => rate(&p)?,
            "show" => show(&p)?,
            "settings" => settings()?,
            "changed" => changed(&p)?,
            "fix" => fix(&p, FixFrom::Params)?,
            "fix-row" => fix(&p, FixFrom::Row { like: false })?,
            "fix-like" => fix(&p, FixFrom::Row { like: true })?,
            "fix-all" => fix(&p, FixFrom::All)?,
            _ => return Err(invalid("entry", format!("no entry `{entry}`"))),
        };
        Ok(reply.to_string())
    }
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
