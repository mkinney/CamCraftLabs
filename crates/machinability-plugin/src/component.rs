//! The glue to SolidCraft's plugin contract (wit/plugin.wit, world `machinability`): the
//! entries `rate`, `show`, `show-all`, `settings`, `changed`, `log-save`, the Apply fix entries
//! `fix`, `fix-row`, `fix-like`, `fix-all` (CamCraftLabs#264, #309), `fix-finding` and
//! `fix-<action>` (CamCraftLabs#312), `set-intent`, `intent` (#395), `intent-edit` (#396) and
//! `tap-confirm` (`tapped.rs`, #616), and the panel's declarations; wasm only, all it calls is
//! tested natively. In `component/`:
//! the panel (`panel.rs`), the fixes (`apply.rs`, `apply_more.rs`), list and log clicks
//! (`clicks.rs`), the requirement (`requirement.rs`, #398), the machining intent (`intent.rs`,
//! #395, #396), memory (`limits.rs`), the note after an update (`update.rs`, #462).
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

wit_bindgen::generate!({ path: "wit", world: "machinability", generate_all });

use crate::failure::{self, Failure};
use crate::list::Saved;
use crate::options::{self, PANEL};
use crate::runlog::logged;
use crate::text::{t, tf};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as WitValue};
use craft::plugin::{clock, commands, control, design_state, files, forms, log, ui, user_storage};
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
    Ok(crate::body_names(&reply))
}

/// The design's token now (`null` without a design).
fn token() -> Result<Value, PluginError> {
    Ok(serde_json::from_str(&design_state::get_token()?).unwrap_or(Value::Null))
}

/// The fingerprint of the design's shape now (rated.rs), from the read-only `inspect.measure`;
/// `None` when SolidCraft cannot measure it, which never counts as the rated shape. The reply
/// is read as text, not as a JSON tree: the listener calls this on its small fuel budget
/// (listen.rs).
fn fingerprint() -> Option<String> {
    commands::run("inspect.measure", "{}")
        .ok()
        .and_then(|m| crate::rated::fingerprint(&m))
}

/// Stores the rating the panel now shows as the rating of the design `token` names, with its
/// shape's fingerprint (rated.rs; one rating per open design, CamCraftLabs#309).
fn remember(token: &Value, status: &str) -> Result<(), PluginError> {
    store_rating(token, crate::rated::record(token, fingerprint(), status))
}

/// The panel of the design `token` names, as the work folder keeps it (list.rs): `Ok(None)` when
/// the design has none (no file, or an emptied one), `Err` with a sentence for the status line
/// when the file is there but does not read (saved.rs; other read errors fail the whole run).
fn load(token: &Value) -> Result<Option<Saved>, String> {
    use crate::saved::{self, Read};
    let Some(id) = crate::rated::design_id(token) else {
        return Ok(None);
    };
    let read = match files::read_file(crate::WORK_GRANT, &crate::list::model_file(&id)) {
        Ok(bytes) => Read::Bytes(bytes),
        Err(PluginError::InvalidInput(f)) if saved::is_missing(&f.field, &f.reason) => {
            Read::Missing
        }
        Err(e) => Read::Failed(failure::plain(&to_failure(&e)).problem),
    };
    saved::panel(read)
}

/// Empties the work-folder panels of the designs whose ratings `before` kept and `after` drops
/// (rated.rs `dropped`; SolidCraft 0.60.2 gives a plugin no file delete). Best effort: a file
/// that cannot be written stays, and the log says so.
fn forget_panels(before: Option<&Value>, after: &Value) {
    for id in crate::rated::dropped(before, after) {
        if let Err(e) = files::write_file(crate::WORK_GRANT, &crate::list::model_file(&id), b"") {
            say(
                log::Level::Warn,
                &format!("machinability: could not empty an old panel file ({e:?})"),
            );
        }
    }
}

/// Stores the ratings with `record` for the design `token` names, and empties the panels of the
/// designs it no longer keeps.
fn store_rating(token: &Value, record: Value) -> Result<(), PluginError> {
    let before = stored("ratings")?;
    let all = crate::rated::with_rating(before.as_ref(), token, record);
    user_storage::set("ratings", &all.to_string())?;
    let shown = stored("shown")?;
    keep_listener(Some(&all), shown.as_ref().and_then(Value::as_str))?;
    forget_panels(before.as_ref(), &all);
    Ok(())
}

/// Stores the listener's small record next to the ratings and the shown design it is made of
/// (listen.rs, CamCraftLabs#384); every call that stores either one calls this.
fn keep_listener(ratings: Option<&Value>, shown: Option<&str>) -> Result<(), PluginError> {
    let record = crate::listen::record(ratings, shown);
    let text = serde_json::to_string(&record).map_err(|e| invalid("listener", e))?;
    user_storage::set(crate::listen::KEY, &text)
}

/// Keeps the panel of the design `token` names in the work folder, for the next click.
fn keep(token: &Value, saved: &Saved) -> Result<(), PluginError> {
    let Some(id) = crate::rated::design_id(token) else {
        return Ok(());
    };
    let text = serde_json::to_vec(saved).map_err(|e| invalid("panel", e))?;
    files::write_file(crate::WORK_GRANT, &crate::list::model_file(&id), &text)
}

/// Clears the panel and draws `saved` and the log again (`set-data` cannot take a row away).
fn draw(saved: &Saved) -> Result<(), PluginError> {
    ui::clear_data(PANEL)?;
    let mut cells = crate::report::screen(saved);
    cells.extend(crate::runlog::rows(&log_lines()?));
    ui::set_data(PANEL, &to_wit(cells))?;
    ui::show_panel(PANEL, true)
}

fn status(text: &str) -> Result<(), PluginError> {
    ui::set_data(PANEL, &to_wit(crate::panel::status(text)))
}

fn log_lines() -> Result<Vec<String>, PluginError> {
    Ok(crate::runlog::lines(stored("log")?.as_ref()))
}

// `fn to_wit`: the panel's cells as `ui.set-data` takes them (shared, CamCraftLabs#575).
plugin_panel::wit_data!();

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
    say(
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
        let now = token()?;
        store_rating(&now, Value::Null)?;
        shown(&now)?;
        "rated"
    } else {
        status(&failure::fix_status(&plain))?;
        "applied"
    };
    ui::show_panel(PANEL, true)?;
    Ok(json!({key: false, "error": plain.problem, "what_to_do": plain.todo}))
}

/// `updated`: the status says to restart SolidCraft to finish the plugin's update (update.rs).
fn rate(params: &Value, updated: bool) -> Result<Value, PluginError> {
    rate_run(params, updated).map(|(reply, _)| reply)
}

/// Rates the design, draws the panel and keeps the rating; gives the reply and the shop report.
fn rate_run(params: &Value, updated: bool) -> Result<(Value, String), PluginError> {
    let values = if options::is_panel_event(params) {
        stored("settings")?.unwrap_or_else(|| json!({}))
    } else {
        options::dialog_values(params)
    };
    let (s, used, design) = intent::settings(&values)?; // the design's intent first (#395)
    let requirement = requirement::for_rating(params)?; // CamCraftLabs#398, kept in the design
    if let Some(save) = options::settings_to_save(params) {
        user_storage::set("settings", &save.to_string())?;
    }
    control::progress(0.05, t("progress.reading"));
    // The part bodies only: the fixture bodies the plugin draws (the jaws, CamCraftLabs#1085)
    // are not the design's shape, so the rating, the mass and the setup plan leave them out.
    let all = bodies()?;
    let bodies: Vec<String> = all
        .iter()
        .filter(|b| !b.starts_with(machinability::jaws::prefix()))
        .cloned()
        .collect();
    if bodies.is_empty() {
        return Err(PluginError::Unsupported(t("error.no_body").into()));
    }
    control::progress(0.1, t("progress.exporting"));
    let path = format!("grant:{}", crate::manifest::step_file());
    if all.len() > bodies.len() {
        run("file.export", &json!({ "bodies": bodies, "path": path }))?;
    } else {
        run("file.export_step", &json!({ "path": path }))?;
    }
    let text = crate::step_from_bytes(files::read_file(crate::WORK_GRANT, crate::STEP_FILE)?);
    control::progress(0.2, t("progress.naming"));
    // Naming is best effort: a body SolidCraft cannot list keeps `face <n>`; the log says why.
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
    control::progress(0.3, t("progress.checking"));
    let mut rated = crate::rate_within(&text, &s, &bodies, &model_faces, Some(memory()))
        .map_err(PluginError::Unsupported)?;
    // The intent's row goes under the score, above the requirement's (#396).
    crate::requirement::add(&mut rated, requirement.as_deref());
    crate::intent::add(&mut rated, used, design.as_ref());
    drop(text);
    let report = std::mem::take(&mut rated.report);
    let now = token()?;
    tapped::keep(&now, &rated.analysis)?; // what Confirm threads confirms (#616)
    let mut saved = Saved {
        model: rated.model,
        view: Default::default(),
        chosen: None,
        status: t("status.rated").into(),
    };
    keep(&now, &saved)?;
    let mut reply = rated.reply;
    if updated {
        // Only drawn: the kept panel and the listener have the plain status.
        saved.status = t("status.updated").into();
        reply[crate::update::REPLY_KEY] = t("status.updated").into();
    }
    draw(&saved)?;
    shown(&now)?;
    remember(&now, t("status.rated"))?;
    user_storage::remove("row")?;
    let used = usage();
    // For bug reports (CamCraftLabs#309): in SolidCraft's Messages with Debug; always in Log.
    if options::verbose(&values) {
        log::log(
            log::Level::Info,
            &format!("machinability: {} faces, usage {used}", reply["faces"]),
        );
    }
    reply["usage"] = used;
    Ok((reply, report))
}

/// A line in SolidCraft's plugin log, cut to the length SolidCraft takes.
fn say(level: log::Level, text: &str) {
    log::log(level, &crate::fix::clip(text, crate::fix::LOG_BYTES));
}

fn settings() -> Result<Value, PluginError> {
    let values = requirement::dialog(stored("settings")?.unwrap_or_else(|| json!({})))?;
    forms::open("rate", &values.to_string())?;
    Ok(json!({"opened": "rate"}))
}

/// The `design.changed` listener (and the same check from the Plugins menu): when the design's
/// shape is not the rated one, the panel says so; a new token with the same shape (a row click,
/// a rating, an undo and redo) does not (rated.rs). Another open design shows its own rating,
/// or says it has none (CamCraftLabs#309). A listener may not export or analyze (it is
/// read-only, with a small budget), so it does not rate again by itself; `inspect.measure` is a
/// read-only command. It reads only its own small record (listen.rs, CamCraftLabs#384): the
/// whole `ratings` would cost too much of its fixed fuel.
fn changed(params: &Value) -> Result<Value, PluginError> {
    let now = match options::event_design(params) {
        Some(d) => d,
        None => token()?,
    };
    let text = user_storage::get(crate::listen::KEY)?;
    let state = crate::listen::read_or_log(text.as_deref(), |why| say(log::Level::Warn, why));
    let (reply, text) = crate::listen::check(&state, &now, fingerprint);
    if let Some(text) = text {
        status(&text)?;
    }
    Ok(reply)
}

/// Notes which design the panel now shows, for the listener (listen.rs).
fn shown(token: &Value) -> Result<(), PluginError> {
    let id = crate::rated::design_id(token);
    match &id {
        Some(id) => user_storage::set("shown", &json!(id).to_string())?,
        None => {
            user_storage::remove("shown")?;
        }
    }
    keep_listener(stored("ratings")?.as_ref(), id.as_deref())
}

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let started = clock::now();
        let updated = logged(&entry) && update::due();
        let result = match entry.as_str() {
            "rate" => rate(&p, updated).map_err(FixFailed::from),
            "show" => clicks::show(&p).map_err(FixFailed::from),
            crate::jaws::ENTRY => show_jaws::show(&p).map_err(FixFailed::from),
            "show-all" => clicks::show_all().map_err(FixFailed::from),
            "log-save" => clicks::log_save().map_err(FixFailed::from),
            "report-save" => clicks::report_save(&p).map_err(FixFailed::from),
            "settings" => settings().map_err(FixFailed::from),
            "changed" => changed(&p).map_err(FixFailed::from),
            "set-intent" => intent::set(&p).map_err(FixFailed::from),
            "intent" => intent::get().map_err(FixFailed::from),
            crate::intent::EDIT_ENTRY => intent::edit().map_err(FixFailed::from),
            crate::tapped::ENTRY => tapped::confirm(&p).map_err(FixFailed::from),
            "fix" => fix(&p, FixFrom::Params),
            "fix-row" => fix(&p, FixFrom::Row { like: false }),
            "fix-like" => fix(&p, FixFrom::Row { like: true }),
            "fix-all" => fix(&p, FixFrom::All),
            crate::fixmore::TOOL_ENTRY => apply_more::fix_more(&p, None),
            other => match crate::fixmore::action_of_entry(other) {
                Some(action) => apply_more::fix_more(&p, Some(action)),
                None => return Err(invalid("entry", tf("error.no_entry", &[("entry", &entry)]))),
            },
        };
        // A rating changes no shape, and a fix only from its fillet on. A run from the panel
        // that fails before any change, and is not cancelled, ends with its reason in the
        // panel (CamCraftLabs#315); every other failure fails the call as before. Export report
        // rates first, so its failure is a rating's (clicks::rating_of).
        let rating = clicks::rating_of(&entry);
        // Show jaws (CamCraftLabs#1085) is a panel button like the fixes: a press that fails
        // ends without error and the panel says why (CamCraftLabs#315).
        let shown = options::is_panel_event(&p)
            && (logged(rating) || rating == crate::jaws::ENTRY)
            && !matches!(
                &result,
                Err(FixFailed {
                    err: PluginError::Cancelled,
                    ..
                })
            );
        let reply = match result {
            Ok(reply) => reply,
            Err(f) if shown && (rating == "rate" || !f.changed) => tell_panel(rating, &f.err)?,
            Err(f) => return Err(f.err),
        };
        // The run log is best effort: by now a fix has changed the design, and a failed call
        // would drop the panel and may take the fix back (review of PR #352).
        if logged(&entry)
            && let Some(why) =
                crate::runlog::best_effort(&entry, clicks::log_run(&entry, started, &reply))
        {
            say(log::Level::Warn, &why);
        }
        Ok(reply.to_string())
    }
}

mod apply;
mod apply_more;
mod clicks;
mod intent;
mod limits;
mod panel;
mod requirement;
mod show_jaws;
mod tapped;
mod update;
use apply::{FixFailed, FixFrom, fix};
use limits::{memory, usage};

export!(Plugin);
