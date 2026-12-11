//! The glue to SolidCraft's plugin contract (wit/plugin.wit, world `machinability`): the
//! entries `rate`, `show`, `settings`, `changed` and the Apply fix entries `fix`, `fix-row`,
//! `fix-like` and `fix-all` (CamCraftLabs#264), and the panel's declarations. Only the
//! WebAssembly build has it; everything it calls is tested natively in the other modules.
//! The panel's declarations are in `component/panel.rs`.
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
                log::log(log::Level::Warn, &why);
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

/// The finding number of the row clicked last, while the design is still the rated one.
fn clicked() -> Result<usize, PluginError> {
    let row = stored("row")?
        .and_then(|v| v.as_str().map(String::from))
        .ok_or_else(|| invalid("row", "click a sharp corner in the panel's findings first"))?;
    let rated = stored("rated")?;
    let now: Value = serde_json::from_str(&design_state::get_token()?).unwrap_or(Value::Null);
    if rated.as_ref() != Some(&now) {
        return Err(invalid(
            "row",
            "the design has changed since it was rated; press Rate again and click the corner",
        ));
    }
    crate::fix::row_number(&row).map_err(|e| invalid("row", e))
}

fn export(file: &str) -> Result<String, PluginError> {
    let path = format!("grant:{}/{file}", crate::WORK_GRANT);
    run("file.export_step", &json!({ "path": path }))?;
    Ok(step_text(files::read_file(crate::WORK_GRANT, file)?))
}

/// A fix that failed, and whether the fillet may already have changed the design: then the
/// call must fail, so that SolidCraft takes the whole call back (CamCraftLabs#315).
struct FixFailed {
    err: PluginError,
    changed: bool,
}

impl From<PluginError> for FixFailed {
    fn from(err: PluginError) -> Self {
        FixFailed { err, changed: true }
    }
}

/// Everything a fix decides before it changes the design.
struct Prepared {
    s: machinability::Settings,
    bodies: Vec<String>,
    token: Value,
    plan: crate::fix::Plan,
}

fn prepare(params: &Value, from: &FixFrom) -> Result<Prepared, PluginError> {
    let saved = stored("settings")?.unwrap_or_else(|| json!({}));
    let s =
        options::settings(&options::merged(&saved, params)).map_err(|e| invalid("params", e))?;
    let pick = match from {
        FixFrom::Params => crate::fix::pick(params).map_err(|e| invalid("finding", e))?,
        FixFrom::Row { like: false } => machinability::fix::Pick::Numbers(vec![clicked()?]),
        FixFrom::Row { like: true } => machinability::fix::Pick::Like(clicked()?),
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
    let token: Value = serde_json::from_str(&design_state::get_token()?).unwrap_or(Value::Null);
    control::progress(0.1, "exporting the design to STEP");
    let before = export(crate::STEP_FILE)?;
    control::progress(0.25, "finding the corners");
    let plan = crate::fix::plan(&before, &s, &pick, radius).map_err(PluginError::Unsupported)?;
    Ok(Prepared {
        s,
        bodies,
        token,
        plan,
    })
}

/// Apply fix (CamCraftLabs#264): rounds the chosen sharp inside corners with SolidCraft's own
/// `solid.fillet`, checks the changed design again and shows the new rating. Any error once the
/// fillet ran fails the call, and SolidCraft then rolls the whole call back: the design stays
/// as it was. A fix that passes is one undo step.
fn fix(params: &Value, from: FixFrom) -> Result<Value, FixFailed> {
    let Prepared {
        s,
        bodies,
        token,
        plan,
    } = prepare(params, &from).map_err(|err| FixFailed {
        err,
        changed: false,
    })?;
    control::progress(0.4, "rounding the corners");
    run("solid.fillet", &plan.fillet)?;
    control::progress(0.55, "checking the changed design");
    let after = export(crate::fix::FIXED_FILE)?;
    let outcome = crate::fix::check(&plan, &after, &s).map_err(PluginError::Unsupported)?;
    control::progress(0.75, "rating the changed design");
    let model_faces: Vec<Value> = bodies
        .iter()
        .map(|b| run("model.faces", &json!({ "body": b })).unwrap_or(Value::Null))
        .collect();
    let rated = crate::rate_within(&after, &s, &bodies, &model_faces, Some(memory()))
        .map_err(PluginError::Unsupported)?;
    let status = crate::fix::status(&outcome);
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &to_wit(rated.cells))?;
    ui::set_data(PANEL, &to_wit(report::status(&status)))?;
    ui::show_panel(PANEL, true)?;
    user_storage::remove("row")?;
    // The design gets its new token only when SolidCraft commits this call, so the rating is
    // stored against the token before the fix (see `changed`).
    let marker = json!({"after_fix": token, "status": status});
    user_storage::set("rated", &marker.to_string())?;
    let mut reply = crate::fix::reply(&outcome);
    reply["rating"] = rated.reply;
    log::log(log::Level::Info, &format!("machinability: {status}"));
    Ok(reply)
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
    let (reply, text) = crate::fix::freshness(&rated, &now);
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
            _ => return Err(invalid("entry", format!("no entry `{entry}`"))),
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

mod panel;

export!(Plugin);
