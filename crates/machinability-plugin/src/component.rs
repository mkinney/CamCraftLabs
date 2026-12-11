//! The glue to SolidCraft's plugin contract (wit/plugin.wit, world `machinability`): the
//! entries `rate`, `show`, `settings`, `changed` and the Apply fix entries `fix`, `fix-row`,
//! `fix-like` and `fix-all` (CamCraftLabs#264), and the panel's declarations. Only the
//! WebAssembly build has it; everything it calls is tested natively in the other modules.
//! The panel's declarations are in `component/panel.rs`, the Apply fix entries in
//! `component/apply.rs`.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

wit_bindgen::generate!({ path: "wit", world: "machinability", generate_all });

use crate::failure::{self, Failure};
use crate::options::{self, PANEL};
use crate::report::{self, Cell};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as WitValue};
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

/// Stores what the fix buttons do on each row of the rating the panel now shows
/// (CamCraftLabs#312), for the status line of a row click.
fn remember_hints(h: &crate::fixmore::Hints) -> Result<(), PluginError> {
    user_storage::set("hints", &json!(h).to_string())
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

/// The memory this run may still take: the manifest's limit less what it has grown to.
fn memory() -> crate::Memory {
    let used = core::arch::wasm32::memory_size(0) * 65536;
    let limit = (crate::manifest::MEMORY_MIB as usize) << 20;
    crate::Memory {
        free: limit.saturating_sub(used),
        limit,
    }
}

fn to_failure(e: &PluginError) -> Failure {
    match e {
        PluginError::PermissionDenied(r) => Failure::PermissionDenied(r.clone()),
        PluginError::CommandFailed(c) => Failure::CommandFailed {
            command: c.command.clone(),
            reason: c.reason.clone(),
        },
        PluginError::LimitExceeded(r) => Failure::LimitExceeded(r.clone()),
        PluginError::InvalidManifest(f) | PluginError::InvalidInput(f) => Failure::InvalidInput {
            field: f.field.clone(),
            reason: f.reason.clone(),
        },
        PluginError::Trap(r) => Failure::Trap(r.clone()),
        PluginError::Cancelled => Failure::Cancelled,
        PluginError::Unsupported(r) => Failure::Unsupported(r.clone()),
    }
}

/// A run started in the panel that failed with the design unchanged (CamCraftLabs#315): the
/// panel says what went wrong and what to do, and the call ends without error, because
/// SolidCraft drops the panel updates of a call that fails. A failed rating leaves no rows of
/// the old one; a failed fix leaves the rating, which still holds, with the reason as status.
fn tell_panel(entry: &str, e: &PluginError) -> Result<Value, PluginError> {
    let plain = failure::plain(&to_failure(e));
    log::log(
        log::Level::Warn,
        &format!(
            "machinability: {entry} failed: {} {}",
            plain.problem, plain.todo
        ),
    );
    let key = if entry == "rate" {
        ui::clear_data(PANEL)?;
        ui::set_data(PANEL, &to_wit(failure::rate_cells(&plain)))?;
        // The listener must not mark the empty panel as an out-of-date rating.
        user_storage::remove("rated")?;
        "rated"
    } else {
        ui::set_data(PANEL, &to_wit(report::status(&failure::fix_status(&plain))))?;
        "applied"
    };
    ui::show_panel(PANEL, true)?;
    Ok(json!({key: false, "error": plain.problem, "what_to_do": plain.todo}))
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
    let rated = crate::rate_within(&text, &s, &bodies, &model_faces, Some(memory()))
        .map_err(PluginError::Unsupported)?;
    drop(text);
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &to_wit(rated.cells))?;
    ui::show_panel(PANEL, true)?;
    remember(&token()?, crate::rated::RATED)?;
    remember_hints(&rated.hints)?;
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
    // The status line says which Apply fix applies to this row and what it would do, or the
    // rule's suggested changes when no fix is automatic (CamCraftLabs#312), while the panel
    // still shows the rating of this shape.
    let hint = match crate::fix::row_number(row) {
        Ok(n)
            if crate::rated::is_current(
                &stored("rated")?.unwrap_or(Value::Null),
                shape().as_ref(),
            ) =>
        {
            stored("hints")?.and_then(|h| crate::fixmore::Hints::get(&h, n))
        }
        _ => None,
    };
    if let Some(text) = &hint {
        ui::set_data(PANEL, &to_wit(report::status(text)))?;
    }
    Ok(json!({"selected": reply.get("selected").cloned().unwrap_or(Value::Null), "hint": hint}))
}

/// A line in SolidCraft's plugin log, cut to the length SolidCraft takes.
fn say(level: log::Level, text: &str) {
    log::log(level, &crate::fix::clip(text, crate::fix::LOG_BYTES));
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
        let result = match entry.as_str() {
            "rate" => rate(&p).map_err(FixFailed::from),
            "show" => show(&p).map_err(FixFailed::from),
            "settings" => settings().map_err(FixFailed::from),
            "changed" => changed(&p).map_err(FixFailed::from),
            "fix" => fix(&p, FixFrom::Params),
            "fix-row" => fix(&p, FixFrom::Row { like: false }),
            "fix-like" => fix(&p, FixFrom::Row { like: true }),
            "fix-all" => fix(&p, FixFrom::All),
            crate::fixmore::TOOL_ENTRY => apply_more::fix_more(&p, None),
            other => match crate::fixmore::action_of_entry(other) {
                Some(action) => apply_more::fix_more(&p, Some(action)),
                None => return Err(invalid("entry", format!("no entry `{entry}`"))),
            },
        };
        // A rating changes no shape, and a fix only from its fillet on. A run from the panel
        // that fails before any change, and is not cancelled, ends with its reason in the
        // panel (CamCraftLabs#315); every other failure fails the call as before.
        let shown = options::is_panel_event(&p)
            && (entry == "rate" || entry.starts_with("fix"))
            && !matches!(
                &result,
                Err(FixFailed {
                    err: PluginError::Cancelled,
                    ..
                })
            );
        let reply = match result {
            Ok(reply) => reply,
            Err(f) if shown && (entry == "rate" || !f.changed) => tell_panel(&entry, &f.err)?,
            Err(f) => return Err(f.err),
        };
        Ok(reply.to_string())
    }
}

mod apply;
mod apply_more;
mod panel;
use apply::{FixFailed, FixFrom, fix};

export!(Plugin);
