//! The glue to SolidCraft's plugin contract: the entries `check`, `show`, `settings`, the two
//! fixes (component/apply.rs), the tab Fix (component/step.rs) and **Make mold**
//! (component/make.rs), what the panel shows (component/drawn.rs) and its declarations. Only the
//! WebAssembly build has it; everything it calls is tested natively in the other modules. The WIT
//! file is the machinability plugin's copy of SolidCraft's (crates/machinability-plugin/wit), world
//! `panel-plugin-v2`.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

wit_bindgen::generate!({ path: "../machinability-plugin/wit", world: "panel-plugin-v2", generate_all });

use crate::failure::{self, Failure};
use crate::kept;
use crate::options;
use crate::text::{t, tf};
use crate::{hinge, pick, steps};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as WitValue};
use craft::plugin::{commands, control, design_state, files, forms, log};
use machinability_plugin::rated;
use quiet::user_storage;
use serde_json::{Value, json};

// `mod quiet`: the writes that the call of a program leaves out (CamCraftLabs#1631).
plugin_panel::wit_quiet!();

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

// `fn to_wit`: the panel's cells as `ui.set-data` takes them (shared, CamCraftLabs#575).
plugin_panel::wit_data!();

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
    // Not a warning: SolidCraft would put it beside its own "finished" in one message.
    say(
        log::Level::Info,
        &format!(
            "moldability: check failed: {} {}",
            plain.problem, plain.todo
        ),
    );
    let cells = kept::failed_cells(&plain.problem, &plain.todo);
    draw(cells, t("status.not_checked"))?;
    keep(None)?;
    drawn::keep_failed(Some((&plain.problem, &plain.todo)))?;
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

/// Names the faces of `bodies` and checks the exported design. The `copies` are not in it.
fn checked(
    text: &str,
    s: &mold::Settings,
    marks: &[Value],
    (bodies, copies): (&[String], &[String]),
    memory: machinability_plugin::Memory,
) -> Result<crate::Checked, PluginError> {
    if mold::silicone_check::is_silicone_check(&s.process) {
        return listed::checked(s, marks, (bodies, copies), memory);
    }
    let (faces, named) = (model_faces(bodies), (bodies, copies));
    crate::check_within(text, s, marks, named, &faces, Some(memory))
        .map_err(PluginError::Unsupported)
}

fn check(params: &Value) -> Result<Value, PluginError> {
    Ok(run_check(params)?.reply)
}

/// **Export report** (CamCraftLabs#574): checks the design again, so the report is of the shape
/// that is open, and writes the shop report as one web page to the approved folder (page.rs).
fn export_report(params: &Value) -> Result<Value, PluginError> {
    let checked = run_check(params)?;
    let page = crate::page::html(&checked);
    files::write_file(crate::WORK_GRANT, crate::REPORT_FILE, page.as_bytes())?;
    let name = design::full_name(crate::REPORT_FILE)?;
    status(&tf("status.exported", &[("file", &name)]))?;
    let mut reply = checked.reply;
    reply["saved"] = json!(crate::REPORT_FILE);
    Ok(reply)
}

/// Checks the design with the settings of the call, draws the panel and keeps the check.
fn run_check(params: &Value) -> Result<crate::Checked, PluginError> {
    let params = &with_pick(params)?;
    let s = settings_for(params)?;
    // Before the settings are saved: a hinge on a copy must not stay in them.
    let (mut bodies, copies) = to_check()?;
    // A silicone mold that stands built beside its part is checked after the part (#961).
    let built = whole_mold::built_of(&s.process, &mut bodies)?;
    hinge::not_on_a_copy(params, &bodies, &copies).map_err(|e| invalid("hinge_faces", e))?;
    let marks = hinge_marks(params)?;
    if let Some(save) = options::settings_to_save(params) {
        let save = crate::language::with_tag(save);
        user_storage::set("settings", &save.to_string())?;
        language::remember(&save)?;
        user_storage::set(hinge::KEY, &json!(marks).to_string())?;
    }
    control::progress(0.05, t("progress.reading"));
    if bodies.is_empty() {
        return Err(PluginError::Unsupported(t("error.no_body").into()));
    }
    let (token, shape) = (token()?, fingerprint());
    control::progress(0.1, t("progress.exporting"));
    // The check for a silicone mold reads SolidCraft's lists, and no STEP file.
    let text = match mold::silicone_check::is_silicone_check(&s.process) {
        true => String::new(),
        false => export(&bodies)?,
    };
    control::progress(0.3, t("progress.checking"));
    let named = (bodies.as_slice(), copies.as_slice());
    let mut checked = checked(&text, &s, &marks, named, limits::memory())?;
    drop(text);
    whole_mold::add(&mut checked, built.as_ref())?;
    // Make mold counts the copies too: it takes a design with one body.
    let all = bodies.len() + copies.len();
    checked.complete(values_for(params)?, &s, &marks, &bodies, all);
    // Whether Make mold can work stands in the reply too, as the grey button shows it
    // (CamCraftLabs#1515).
    checked.reply["mold_ready"] = json!(checked.panel.mold_ready);
    draw_kept(&checked.panel, &token, shape)?;
    step::select(&checked.panel.steps, false);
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
    // A line of the advice for the pour opens or closes (pour.rs).
    if let Some(k) = crate::pour::step(row) {
        return step::pour(k);
    }
    // A line of the tab Make mold opens its full text, or closes it.
    if let Some(n) = plugin_panel::lines::line_of(row) {
        return step::mold(n);
    }
    // Rows of another shape may name other faces: nothing is selected.
    let last = last_check()?;
    let (now, shape) = (token()?, fingerprint());
    // A click on a row that an earlier check left (CamCraftLabs#1597).
    let of_other = options::is_panel_event(params) && crate::stale::unchecked(last.as_ref(), &now);
    if of_other && crate::report::parse_row(row).is_ok() {
        return step::not_checked();
    }
    if let Some(l) = last.as_ref().filter(|l| !l.is_of_shape(shape.as_deref())) {
        drawn::take_off(l, &now, shape.as_deref())?;
        status(&l.pressed(&now, shape.as_deref()))?;
        return Ok(json!({ "selected": null, "stale": true }));
    }
    let args = selection(row)?;
    // The details of the chosen line (CamCraftLabs#1415), when the work folder has the panel.
    let kept = match last {
        Some(_) => drawn::current()?.ok(),
        None => None,
    };
    let line = kept
        .as_ref()
        .and_then(|k| crate::overview::chosen(&k.overview, row));
    let (selected, said) = match args {
        Ok(args) => {
            let reply = run("select.set", &args)?;
            run("view.fit", &json!({}))?;
            let selected = reply.get("selected").cloned().unwrap_or(Value::Null);
            (selected, t("status.clicked").to_string())
        }
        // A finding about the machine marks no face: its details open all the same.
        Err(why) if line.is_some() => (Value::Null, why),
        Err(why) => return Err(invalid("row", why)),
    };
    let mut reply = json!({ "selected": selected });
    if let Some(mut panel) = kept {
        if let Some(line) = line {
            (panel.chosen, panel.all) = (Some(line), false);
            reply["line"] = json!(line + 1);
        }
        panel.status = said;
        draw_kept(&panel, &now, shape)?;
        return Ok(reply);
    }
    status(t("status.clicked"))?;
    // The record follows the design the click was on (the same shape, perhaps reopened), so
    // that the listener keeps this status.
    if let Some(last) = last {
        keep(last.moved(&now, t("status.clicked")))?;
    }
    Ok(reply)
}

/// **Settings**, and **Moldability** in the ribbon: the form of the check, filled with what is saved. The
/// form that SolidCraft opens by itself has the defaults, and its Run would save those (CamCraftLabs#1546).
fn settings() -> Result<Value, PluginError> {
    let values = stored("settings")?.unwrap_or_else(|| json!({}));
    forms::open("check", &values.to_string())?;
    Ok(json!({"opened": "check"}))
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
        quiet::set(crate::call::of_a_program(&entry, &p));
        let p = options::from_ribbon(&entry, p);
        let result = match entry.as_str() {
            "check" | "export-report" | "make-mold" | "fix-draft" | "fix-corners"
                if make::stands(&p)? =>
            {
                make::undo_first()
            }
            _ if step::no_check(&entry, &p)? => step::not_checked(),
            "check" => check(&p),
            "check-part" => part::entry(&p),
            "check-mold" => whole_mold::entry(&p),
            "export-report" => export_report(&p),
            "show" => show(&p),
            "show-all" => step::show_all(),
            "settings" => settings(),
            "fix-draft" => apply::fix(&p, crate::fix::Kind::Draft),
            "fix-corners" => apply::fix(&p, crate::fix::Kind::Corners),
            "make-mold" => make::entry(&p),
            steps::FIX => step::fix(),
            steps::BACK | steps::NEXT | steps::WHY | steps::OTHER => step::press(&entry),
            "changed" => changed::changed(&p),
            // The second listener too (manifest.rs): only the way out of the workspace names one.
            "leave" if p.get("workspace").is_none() => lists::changed(&p),
            "leave" => changed::leave(),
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
mod changed;
mod design;
mod drawn;
mod language;
mod limits;
mod listed;
mod lists;
mod make;
mod panel;
mod part;
mod step;
mod whole_mold;
use design::{components, export, no_place, parts, selection, to_check};
use drawn::{draw, draw_kept, keep, last_check, status};

export!(Plugin);
