//! The glue to SolidCraft's plugin contract: the entries `check`, `show`, `settings`, the two
//! fixes (component/apply.rs) and **Make mold** (component/make.rs), and the panel's declarations. Only the WebAssembly build has it; everything it calls is tested
//! natively in the other modules. The WIT file is the machinability plugin's copy of
//! SolidCraft's (crates/machinability-plugin/wit), world `panel-plugin`.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

wit_bindgen::generate!({ path: "../machinability-plugin/wit", world: "panel-plugin", generate_all });

use crate::failure::{self, Failure};
use crate::options::{self, PANEL};
use crate::stale::{self, Last};
use crate::text::{t, tf};
use crate::{hinge, pick};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as WitValue};
use craft::plugin::{commands, control, design_state, files, forms, log, ui, user_storage};
use machinability_plugin::rated;
use plugin_panel::Cell;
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
    serde_json::from_str(&reply).map_err(|e| invalid(command, tf("error.reply", &[("reason", &e)])))
}

fn stored(key: &str) -> Result<Option<Value>, PluginError> {
    Ok(user_storage::get(key)?.and_then(|t| serde_json::from_str(&t).ok()))
}

fn bodies() -> Result<Vec<String>, PluginError> {
    let reply = run("inspect.measure", &json!({"names_only": true}))?;
    Ok(machinability_plugin::body_names(&reply))
}

/// The design's part bodies: the fixture bodies the Machinability plugin draws round a part
/// (CamCraftLabs#1085, `machinability::jaws::prefix`) are not the design's shape, so the check
/// and Make mold leave them out.
fn parts() -> Result<Vec<String>, PluginError> {
    Ok(bodies()?
        .into_iter()
        .filter(|b| !b.starts_with(machinability::jaws::prefix()))
        .collect())
}

// `fn to_wit`: the panel's cells as `ui.set-data` takes them (shared, CamCraftLabs#575).
plugin_panel::wit_data!();

/// The user-storage key of the status text that the last edit entry drew (a check, a click, a
/// fix, Make mold, Export report or a refusal; not the listener, which cannot write). It is the
/// panel's own status, not the check record's, which Make mold, Export report and a refusal do
/// not change. The listener's texts are not in it: `report::shown_over` adds them.
const SHOWN_KEY: &str = "status_shown";

/// Notes `text` as the status that the panel shows now.
fn note_shown(text: &str) -> Result<(), PluginError> {
    user_storage::set(SHOWN_KEY, &json!(text).to_string())
}

/// Clears the panel and draws `cells`, a check's, with its status (`set-data` cannot
/// take a row away).
fn draw(cells: Vec<(String, Cell)>) -> Result<(), PluginError> {
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &to_wit(cells))?;
    note_shown(t("status.checked"))?;
    ui::show_panel(PANEL, true)
}

/// Draws `text` over the panel's rows without a note (it writes nothing, so a read entry such as
/// the listener may call it): it replaces every row of the status that the panel can show now
/// (`report::shown_over`: the noted text and the listener's texts) and adds no empty row.
fn draw_status(text: &str) -> Result<(), PluginError> {
    let noted = stored(SHOWN_KEY)?.and_then(|v| v.as_str().map(String::from));
    let last_status = last_check()?.map(|l| l.status);
    let shown = crate::report::shown_over(noted.as_deref(), last_status.as_deref());
    ui::set_data(
        PANEL,
        &to_wit(crate::report::later_status_over(text, &shown)),
    )
}

/// A status over the panel's rows from an edit entry (a click, a refusal, Make mold, Export
/// report): [`draw_status`], then it notes `text`. Only an edit entry may call it: a read entry
/// cannot write user storage.
fn status(text: &str) -> Result<(), PluginError> {
    draw_status(text)?;
    note_shown(text)
}

/// The status after a fix, over the check just drawn on a cleared panel: no empty row.
fn status_after_fix(text: &str) -> Result<(), PluginError> {
    ui::set_data(PANEL, &to_wit(crate::report::status_after_fix(text)))?;
    note_shown(text)
}

/// A line in SolidCraft's plugin log, cut to the length SolidCraft takes.
fn say(level: log::Level, text: &str) {
    log::log(
        level,
        &machinability_plugin::fix::clip(text, machinability_plugin::fix::LOG_BYTES),
    );
}

fn token() -> Result<Value, PluginError> {
    Ok(serde_json::from_str(&design_state::get_token()?).unwrap_or(Value::Null))
}

/// The design's shape now (the machinability plugin's `rated::fingerprint`).
fn fingerprint() -> Option<String> {
    rated::fingerprint(&commands::run("inspect.measure", "{}").ok()?)
}

fn last_check() -> Result<Option<Last>, PluginError> {
    Ok(stored(stale::KEY)?.and_then(|v| Last::from_json(&v)))
}

/// Keeps `last` as the check the panel shows; none forgets the one before.
fn keep(last: Option<Last>) -> Result<(), PluginError> {
    match last {
        Some(l) => user_storage::set(stale::KEY, &l.to_json().to_string())?,
        None => {
            user_storage::remove(stale::KEY)?;
        }
    }
    Ok(())
}

/// STEP text is ASCII by the standard; a file that is not UTF-8 is read as ISO-8859-1.
fn step_text(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => e.into_bytes().iter().map(|&c| c as char).collect(),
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

/// A check started in the panel that failed: the panel says what went wrong and what to do,
/// and the call ends without error, because SolidCraft drops the panel updates of a call that
/// fails (the machinability plugin's rule, CamCraftLabs#315). No rows of an old check stay.
fn tell_panel(e: &PluginError) -> Result<Value, PluginError> {
    let plain = failure::plain(&to_failure(e));
    say(
        log::Level::Warn,
        &format!(
            "moldability: check failed: {} {}",
            plain.problem, plain.todo
        ),
    );
    draw(crate::report::failed_cells(&plain.problem, &plain.todo))?;
    note_shown(t("status.not_checked"))?;
    keep(None)?;
    Ok(json!({"checked": false, "error": plain.problem, "what_to_do": plain.todo}))
}

/// The dialog values of a run: the saved ones for a click in the panel, else the call's own.
fn values_for(params: &Value) -> Result<Value, PluginError> {
    Ok(if options::is_panel_event(params) {
        stored("settings")?.unwrap_or_else(|| json!({}))
    } else {
        options::dialog_values(params)
    })
}

/// The settings of a run (`values_for`).
fn settings_for(params: &Value) -> Result<mold::Settings, PluginError> {
    options::settings(&values_for(params)?).map_err(|e| invalid("params", e))
}

/// A call's parameters with a picked face or edge turned into its direction (pick.rs).
fn with_pick(params: &Value) -> Result<Value, PluginError> {
    let bad = |e| invalid("pull_pick", e);
    let Some(pick) = pick::wanted(params).map_err(bad)? else {
        return Ok(params.clone());
    };
    let (command, args) = pick.command();
    let direction = pick.direction(&run(command, &args)?).map_err(bad)?;
    Ok(pick::resolved(params, direction))
}

/// The marks of the living hinges of a run (hinge.rs): the saved ones for a click in the panel,
/// else those of the faces that the call picked.
fn hinge_marks(params: &Value) -> Result<Vec<Value>, PluginError> {
    if options::is_panel_event(params) {
        let saved = stored(hinge::KEY)?;
        return Ok(saved
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default());
    }
    let bad = |e| invalid("hinge_faces", e);
    let mut marks = Vec::new();
    let mut listed: Option<(String, Value)> = None;
    for pick in hinge::wanted(params).map_err(bad)? {
        let reply = match listed.take() {
            Some((body, reply)) if body == pick.body => reply,
            _ => {
                let (command, args) = pick.command();
                run(command, &args)?
            }
        };
        marks.push(hinge::mark(&pick, &reply).map_err(bad)?);
        listed = Some((pick.body, reply));
    }
    Ok(marks)
}

/// The design as STEP text, by way of the approved folder: the part bodies only when the design
/// holds fixture bodies (CamCraftLabs#1085), the whole design otherwise.
fn export() -> Result<String, PluginError> {
    let all = bodies()?;
    let parts = parts()?;
    let path = format!("grant:{}", crate::manifest::step_file());
    if parts.len() < all.len() {
        run("file.export", &json!({ "bodies": parts, "path": path }))?;
    } else {
        run("file.export_step", &json!({ "path": path }))?;
    }
    Ok(step_text(files::read_file(
        crate::WORK_GRANT,
        crate::STEP_FILE,
    )?))
}

/// The `model.faces` replies of `bodies`. Naming is best effort: a body SolidCraft cannot list
/// leaves its faces as `face <n>` and the check stands; the log says why.
fn model_faces(bodies: &[String]) -> Vec<Value> {
    bodies
        .iter()
        .take(crate::MAX_NAMED_BODIES)
        .map(|b| {
            run("model.faces", &json!({ "body": b })).unwrap_or_else(|e| {
                say(
                    log::Level::Warn,
                    &format!("moldability: model.faces of {b} failed ({e:?}); its faces are numbered, not named"),
                );
                Value::Null
            })
        })
        .collect()
}

/// Names the faces of `bodies` and checks the exported design.
fn checked(
    text: &str,
    s: &mold::Settings,
    marks: &[Value],
    bodies: &[String],
    memory: machinability_plugin::Memory,
) -> Result<crate::Checked, PluginError> {
    crate::check_within(text, s, marks, bodies, &model_faces(bodies), Some(memory))
        .map_err(PluginError::Unsupported)
}

fn check(params: &Value) -> Result<Value, PluginError> {
    Ok(run_check(params)?.reply)
}

/// **Export report** (CamCraftLabs#574): checks the design again, so the report is of the shape
/// that is open, and writes the shop report to the approved folder.
fn export_report(params: &Value) -> Result<Value, PluginError> {
    let checked = run_check(params)?;
    files::write_file(
        crate::WORK_GRANT,
        crate::REPORT_FILE,
        checked.report.as_bytes(),
    )?;
    status(t("status.exported"))?;
    let mut reply = checked.reply;
    reply["saved"] = json!(crate::REPORT_FILE);
    Ok(reply)
}

/// Checks the design with the settings of the call, draws the panel and keeps the check.
fn run_check(params: &Value) -> Result<crate::Checked, PluginError> {
    let params = &with_pick(params)?;
    let s = settings_for(params)?;
    let marks = hinge_marks(params)?;
    if let Some(save) = options::settings_to_save(params) {
        user_storage::set("settings", &save.to_string())?;
        user_storage::set(hinge::KEY, &json!(marks).to_string())?;
    }
    control::progress(0.05, t("progress.reading"));
    let bodies = parts()?;
    if bodies.is_empty() {
        return Err(PluginError::Unsupported(t("error.no_body").into()));
    }
    let (token, shape) = (token()?, fingerprint());
    control::progress(0.1, t("progress.exporting"));
    let text = export()?;
    control::progress(0.3, t("progress.checking"));
    let mut checked = checked(&text, &s, &marks, &bodies, limits::memory())?;
    drop(text);
    draw(std::mem::take(&mut checked.cells))?;
    keep(Last::new(&token, shape, t("status.checked")))?;
    Ok(checked)
}

fn show(params: &Value) -> Result<Value, PluginError> {
    let row = params
        .get("row")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("row", t("error.click_first")))?;
    // The "no problems" sentence names no faces: the click changes nothing.
    if crate::report::is_info_row(row) {
        return Ok(json!({ "selected": null, "info_row": row }));
    }
    // Rows of another shape may name other faces: nothing is selected.
    let last = last_check()?;
    let (now, shape) = (token()?, fingerprint());
    if last
        .as_ref()
        .is_some_and(|l| !l.is_of_shape(shape.as_deref()))
    {
        status(t("status.stale"))?;
        return Ok(json!({ "selected": null, "stale": true }));
    }
    let args = crate::select_params(row, &bodies()?).map_err(|e| invalid("row", e))?;
    let reply = run("select.set", &args)?;
    run("view.fit", &json!({}))?;
    status(t("status.clicked"))?;
    // The record follows the design the click was on (the same shape, perhaps reopened), so
    // that the listener keeps this status.
    if last.is_some() {
        keep(Last::new(&now, shape, t("status.clicked")))?;
    }
    Ok(json!({ "selected": reply.get("selected").cloned().unwrap_or(Value::Null) }))
}

/// The `design.changed` listener: the panel says when its check is out of date (stale.rs). It
/// is read-only with a small budget, so it does not check again by itself.
fn changed(params: &Value) -> Result<Value, PluginError> {
    let now = match machinability_plugin::options::event_design(params) {
        Some(d) => d,
        None => token()?,
    };
    let (reply, text) = stale::changed(last_check()?.as_ref(), &now, fingerprint);
    if let Some(text) = text {
        // No note: this entry is read-only. `shown_over` counts its texts instead.
        draw_status(&text)?;
    }
    Ok(reply)
}

fn settings() -> Result<Value, PluginError> {
    let values = stored("settings")?.unwrap_or_else(|| json!({}));
    forms::open("check", &values.to_string())?;
    Ok(json!({"opened": "check"}))
}

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let result = match entry.as_str() {
            "check" => check(&p),
            "check-part" => part::entry(&p),
            "export-report" => export_report(&p),
            "show" => show(&p),
            "settings" => settings(),
            "fix-draft" => apply::fix(&p, crate::fix::Kind::Draft),
            "fix-corners" => apply::fix(&p, crate::fix::Kind::Corners),
            "make-mold" => make::entry(&p),
            "changed" => changed(&p),
            _ => return Err(invalid("entry", tf("error.no_entry", &[("entry", &entry)]))),
        };
        let reply = match result {
            Ok(reply) => reply,
            // A check from the panel (also the one of Export report) ends with its reason in the
            // panel; a cancel stays a cancel.
            Err(e)
                if (entry == "check" || entry == "export-report")
                    && options::is_panel_event(&p)
                    && !matches!(e, PluginError::Cancelled) =>
            {
                tell_panel(&e)?
            }
            Err(e) => return Err(e),
        };
        Ok(crate::reply::for_entry(&entry, reply).to_string())
    }
}

mod apply;
mod limits;
mod make;
mod panel;
mod part;

export!(Plugin);
