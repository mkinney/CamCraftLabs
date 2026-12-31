//! The glue to SolidCraft's plugin contract (wit/plugin.wit, world `machinability`): the
//! entries `rate`, `show`, `show-all`, `settings`, `changed`, `log-save`, the Apply fix entries
//! `fix`, `fix-row`, `fix-like`, `fix-all` (CamCraftLabs#264, #309), `fix-finding` and
//! `fix-<action>` (CamCraftLabs#312), `set-intent`, `intent` (#395), `intent-edit` (#396) and
//! `tap-confirm` (`tapped.rs`, #616), and the panel's declarations; wasm only, all it calls is
//! tested natively. In `component/`:
//! the panel (`panel.rs`), the fixes (`apply.rs`, `apply_more.rs`, `relieve.rs`), list and log clicks
//! (`clicks.rs`), the tab Fix (`step.rs`, #1386), a failed run (`tell.rs`), the Make it page (`make_it.rs`, #1295), the requirement (`requirement.rs`, #398), the machining intent (`intent.rs`,
//! #395, #396), memory (`limits.rs`), the note after an update (`update.rs`, #462).
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

wit_bindgen::generate!({ path: "wit", world: "machinability", generate_all });

use crate::failure;
use crate::jaws_line::JawsLine;
use crate::list::Saved;
use crate::options::{self, PANEL};
use crate::runlog::logged;
use crate::steps::{BACK, NEXT, OTHER, WHY};
use crate::text::{t, tf};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as WitValue};
use craft::plugin::{
    clock, commands, control, design_state, files, log, ui_v2 as ui, user_storage,
};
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

/// The design's shape now (rated.rs), from the read-only `inspect.measure`; `None` when SolidCraft
/// cannot measure it, which never counts as the rated shape. The reply is read as text, not as a
/// JSON tree: the listener calls this on its small fuel budget (listen.rs).
fn shape() -> Option<crate::rated::Shape> {
    crate::rated::shape(&commands::run("inspect.measure", "{}").ok()?)
}

fn fingerprint() -> Option<String> {
    shape().map(|s| s.fingerprint)
}

/// Whether a press arrives on a design the panel's record does not show (CamCraftLabs#1597): the
/// record names a design, and the press is on another one. The panel then shows the "not checked"
/// state of the press's design, and the press changes nothing and says "Press Check part first".
/// One rule for every press that acts on the check, not a list of buttons. **Check part**,
/// **Make it**, **Show jaws** and the reads are not such presses: they check the design first or
/// change no finding.
pub(super) fn press_on_another_design(params: &Value) -> Result<bool, PluginError> {
    if !options::is_panel_event(params) {
        return Ok(false);
    }
    let text = user_storage::get(crate::listen::KEY)?;
    let state = crate::listen::read_or_log(text.as_deref(), |why| say(log::Level::Warn, why));
    let Some(shown) = state.shown.as_deref() else {
        return Ok(false);
    };
    Ok(Some(shown) != crate::rated::design_id(&token()?).as_deref())
}

/// Whether a press in the panel arrives while the design has no current check at all
/// (CamCraftLabs#1597): the one rule of [`crate::listen::current`], for the entries that act on
/// the check's findings without checking the design again themselves.
pub(super) fn press_without_check(params: &Value) -> Result<bool, PluginError> {
    if !options::is_panel_event(params) {
        return Ok(false);
    }
    let text = user_storage::get(crate::listen::KEY)?;
    let state = crate::listen::read_or_log(text.as_deref(), |why| say(log::Level::Warn, why));
    Ok(!crate::listen::current(&state, &token()?, shape))
}

/// The plugin's data in the design now (rated.rs `data`), as text for the listener's budget;
/// `None` when SolidCraft cannot give it, which never counts as the data of the rating.
fn data() -> Option<String> {
    let reply = commands::run("storage.get", "{}").ok()?;
    crate::rated::data(&reply)
}

/// Stores the rating the panel now shows as the rating of the design `token` names, with its
/// shape's fingerprint (rated.rs; one rating per open design, CamCraftLabs#309), the answer on
/// top and the design's data that it used.
fn remember(token: &Value, saved: &Saved, status: &str) -> Result<(), PluginError> {
    let record = crate::rated::record(token, fingerprint(), status);
    let top = crate::steps::top(&saved.model);
    store_rating(token, crate::rated::with_top(record, top, data()))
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

/// Clears the panel (`set-data` cannot take a row away), draws `cells` and keeps their say lines for
/// the listener: every press draws here, so the kept lines are those that show (CamCraftLabs#1498).
fn redraw(cells: Vec<(String, crate::report::Cell)>) -> Result<(), PluginError> {
    let kept = lists::keep(&cells)?;
    let (said, step) = (crate::listen::say_of(&kept), crate::listen::step_of(&kept));
    ui::clear_data(PANEL)?;
    language::note_drawn()?;
    ui::set_data(PANEL, &to_wit(cells))?;
    user_storage::set(crate::listen::SAY, &said)?;
    user_storage::set(crate::listen::STEP, &step)
}

/// Draws `saved` and the log.
fn draw(saved: &Saved) -> Result<(), PluginError> {
    let mut cells = crate::report::screen(saved);
    cells.extend(crate::runlog::rows(&log_lines()?));
    redraw(cells)?;
    // The buttons that are on, for the listener.
    let on = json!(crate::on::record(saved)).to_string();
    user_storage::set(crate::on::KEY, &on)?;
    ui::show_panel(PANEL, true)
}

/// Says `text` in the status: the kept panel is drawn again with it, so no row of a longer status before
/// it stays. A panel that no check has drawn says what to do first.
fn status(text: &str) -> Result<(), PluginError> {
    let now = token()?;
    match load(&now) {
        Ok(Some(mut saved)) => {
            saved.status = text.into();
            draw_kept(&now, &saved).map(|_| ())
        }
        _ => first_said(&now, text, None),
    }
}

/// Says `text` on the design `now` names, which has no rating, and keeps it with the shape that it is
/// about (unrated.rs); `jaws` when it is their line.
fn first_said(now: &Value, text: &str, jaws: Option<&JawsLine>) -> Result<(), PluginError> {
    first(text)?;
    let said = crate::unrated::said(now, text, shape().as_ref(), jaws);
    user_storage::set(crate::unrated::SAID, &said.to_string())?;
    shown(now)
}

/// Draws the panel of a design that has no rating. The saved log stands in the Log tab as after a
/// run (CamCraftLabs#1505): a restart does not empty it.
fn first(text: &str) -> Result<(), PluginError> {
    redraw(crate::report::first_with_log(text, &log_lines()?))
}

fn log_lines() -> Result<Vec<String>, PluginError> {
    Ok(crate::runlog::lines(stored("log")?.as_ref()))
}

// `fn to_wit`: the panel's cells as `ui.set-data` takes them (shared, CamCraftLabs#575).
plugin_panel::wit_data!();

/// `updated`: the status says to restart SolidCraft to finish the plugin's update (update.rs).
fn rate(params: &Value, updated: bool) -> Result<Value, PluginError> {
    rate_run(params, updated).map(|(reply, _)| reply)
}

/// Rates the design, draws the panel and keeps the rating; gives the reply and the rating.
fn rate_run(params: &Value, updated: bool) -> Result<(Value, crate::Rated), PluginError> {
    let values = if options::is_panel_event(params) {
        stored("settings")?.unwrap_or_else(|| json!({}))
    } else {
        options::dialog_values(params)
    };
    let (s, used, design) = intent::settings(&values)?; // the design's intent first (#395)
    let requirement = requirement::for_rating(params)?; // CamCraftLabs#398, kept in the design
    if let Some(save) = options::settings_to_save(params) {
        let save = crate::language::with_tag(save);
        user_storage::set("settings", &save.to_string())?;
        language::remember(&save)?;
    }
    control::progress(0.05, t("progress.reading"));
    // The jaws and other fixtures (CamCraftLabs#1085) are not the part.
    let all = bodies()?;
    let bodies = machinability::jaws::parts(&all);
    if bodies.is_empty() {
        return Err(PluginError::Unsupported(t("error.no_body").into()));
    }
    control::progress(0.1, t("progress.exporting"));
    let part = read::part(crate::STEP_FILE, &all, &bodies)?.map_err(PluginError::Unsupported)?;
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
    let mut rated = crate::rate_part(part, &s, &bodies, &model_faces, Some(memory()))
        .map_err(PluginError::Unsupported)?;
    // The intent's row goes under the score, above the requirement's (#396).
    crate::requirement::add(&mut rated, requirement.as_deref());
    crate::intent::add(&mut rated, used, design.as_ref());
    let now = token()?;
    tapped::keep(&now, &rated.analysis)?; // what Confirm threads confirms (#616)
    let resting = rated
        .model
        .steps
        .as_ref()
        .map(|s| s.resting())
        .unwrap_or_else(|| t("status.rated").to_string());
    let mut saved = Saved::new(rated.model.clone(), resting.as_str());
    step::select(&saved.model, false);
    keep(&now, &saved)?;
    let mut reply = rated.reply.take();
    if updated {
        // Only drawn: the kept panel and the listener have the plain status.
        saved.status = t("status.updated").into();
        reply[crate::update::REPLY_KEY] = t("status.updated").into();
    }
    draw(&saved)?;
    shown(&now)?;
    remember(&now, &saved, &resting)?;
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
    Ok((reply, rated))
}

/// A line in SolidCraft's plugin log, cut to the length SolidCraft takes.
fn say(level: log::Level, text: &str) {
    log::log(level, &crate::fix::clip(text, crate::fix::LOG_BYTES));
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
    /// Every entry, the `design.changed` listener too, speaks one language (../language.rs).
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        machinability::text::with_language(&language::of_run(&entry, &params), || {
            Self::run_entry(entry, params)
        })
    }
}

impl Plugin {
    fn run_entry(entry: String, params: String) -> Result<String, PluginError> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let (entry, p) = step::resolve(entry, p)?;
        let p = options::from_ribbon(&entry, p);
        let started = clock::now();
        let updated = logged(&entry) && update::due();
        let result = match entry.as_str() {
            "rate" => rate(&p, updated).map_err(FixFailed::from),
            "show" => clicks::show(&p).map_err(FixFailed::from),
            crate::jaws::ENTRY => show_jaws::show(&p),
            crate::make_it::ENTRY => make_it::make(&p).map_err(FixFailed::from),
            crate::make_it::ASK_ENTRY => make_it::ask().map_err(FixFailed::from),
            "show-all" => clicks::show_all(&p).map_err(FixFailed::from),
            "log-save" => clicks::log_save().map_err(FixFailed::from),
            "report-save" => clicks::report_save(&p).map_err(FixFailed::from),
            "settings" => requirement::settings().map_err(FixFailed::from),
            "changed" => changed::changed(&p).map_err(FixFailed::from),
            BACK | NEXT | WHY | OTHER | step::NO_BUTTON => {
                step::press(&entry, &p).map_err(FixFailed::from)
            }
            "set-intent" => intent::set(&p).map_err(FixFailed::from),
            "intent" => lists::intent(&p).map_err(FixFailed::from),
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
        // Show jaws (#1085) from a panel is like the fixes: a press that refuses before the
        // first drawing command ends without error and the panel says why (#1273, #315); a
        // failure while the jaws are drawn fails the call, so SolidCraft takes them back.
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
mod changed;
mod clicks;
mod intent;
mod language;
mod limits;
mod lists;
mod make_it;
mod panel;
mod read;
mod relieve;
mod requirement;
mod show_jaws;
mod step;
mod tapped;
mod tell;
mod update;
use apply::{FixFailed, FixFrom, fix};
use limits::{memory, usage};
use step::draw_kept;
use tell::{tell_panel, to_failure};

export!(Plugin);
