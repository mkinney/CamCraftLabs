//! The panel's clicks and its log (CamCraftLabs#309): `show` (a row of the findings list),
//! `show-all`, `log-save` and the run log's line after each rating or fix. Split from
//! component.rs to keep each file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{clock, control, files, ui_v2 as ui, user_storage};
use super::{
    bodies, draw_kept, invalid, keep, load, log_lines, rate_run, run, shown, status, stored,
    to_wit, token, usage,
};
use crate::list::{self, Kind};
use crate::options::PANEL;
use crate::other_sides::{self, Click};
use crate::panel::STATUS_ROWS;
use crate::runlog;
use crate::text::{t, tf};
use machinability::rotate;
use serde_json::{Value, json};

/// A click on a row of the findings list: selects the row's faces and frames them (`view.fit`,
/// which SolidCraft applies after the run), and opens the row in the list: a rule shows only its
/// own findings, a group its places; the details then say what **Fix chosen** does to it.
pub(super) fn show(params: &Value) -> Result<Value, PluginError> {
    let row = params
        .get("row")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("row", t("error.click_first")))?;
    // A row of a sentence (the clean part's "No problems found") names no faces: the click
    // changes nothing and is not an error (review of PR #352).
    if let Some(n) = crate::make_it::line_of(row) {
        // A line of the Make it page opens its why (CamCraftLabs#1295).
        return super::make_it::open(n);
    }
    if let Some(k) = crate::ways::picked(row) {
        return way(k);
    }
    if let Some(click) = crate::other_sides::picked(row) {
        return sides(params, click);
    }
    if list::is_info_row(row) {
        return Ok(json!({ "selected": null, "info_row": row }));
    }
    // The checks row of a clean rating names no faces either: it opens or closes the list of the
    // checks that ran (CamCraftLabs#337), and leaves the row the fix buttons act on as it was.
    if row == list::CHECKS_ROW {
        return checks(row);
    }
    // The row names the body by its place in the list without the fixture bodies (the jaws of
    // Show jaws, CamCraftLabs#1250), so the click looks it up in that list too.
    let selected = match crate::select_params(row, &machinability::jaws::parts(&bodies()?)) {
        Ok(args) => {
            let reply = run("select.set", &args)?;
            run("view.fit", &json!({}))?;
            reply.get("selected").cloned().unwrap_or(Value::Null)
        }
        // A rule or group row whose faces SolidCraft could not name still opens in the list.
        Err(e) if matches!(list::kind(row), Some((Kind::Finding, _)) | None) => {
            return Err(invalid("row", e));
        }
        Err(_) => Value::Null,
    };
    // The fix buttons act on the row clicked last (CamCraftLabs#264).
    user_storage::set("row", &Value::String(row.into()).to_string())?;
    let now = token()?;
    let mut reply = json!({ "selected": selected });
    let saved = match load(&now) {
        Ok(saved) => saved,
        // A panel file that does not read: the status says to rate again (review of PR #352),
        // and on a place row that Fix chosen still works (review of PR #410).
        Err(why) => {
            let text = crate::saved::click_status(row, &why);
            // The list on the panel stays: another place in it can still be clicked.
            ui::set_data(
                PANEL,
                &to_wit(crate::panel::status_over(&text, STATUS_ROWS)),
            )?;
            if crate::saved::still_fixes(row) {
                let on = plugin_panel::switch::cells(["fix-row"], true);
                ui::set_data(PANEL, &to_wit(on))?;
            }
            ui::show_panel(PANEL, true)?;
            reply["status"] = json!(text);
            reply["saved_error"] = json!(why);
            return Ok(reply);
        }
    };
    if let Some(mut saved) = saved {
        saved.view = list::clicked(&saved.model, &saved.view, row);
        if saved.chosen.as_deref() != Some(row) {
            saved.way = 0;
        }
        saved.chosen = Some(row.to_string());
        saved.status = list::shown_status(!selected.is_null()).to_string();
        keep(&now, &saved)?;
        draw_kept(&now, &saved)?;
        shown(&now)?;
        reply["only"] = json!(saved.view.only);
        reply["open"] = json!(saved.view.open);
        reply["fix_area"] = json!(crate::fixarea::chosen(&saved));
        reply["status"] = json!(saved.status);
    }
    Ok(reply)
}

/// A click on another way to fix the chosen row: **Fix chosen** takes it now, and the status says that it
/// is still to be pressed (CamCraftLabs#1498).
fn way(k: usize) -> Result<Value, PluginError> {
    let now = token()?;
    let Ok(Some(mut saved)) = load(&now) else {
        return Ok(json!({ "selected": null }));
    };
    saved.way = k;
    saved.status = t("status.way").into();
    keep(&now, &saved)?;
    draw_kept(&now, &saved)?;
    shown(&now)?;
    Ok(json!({
        "selected": null,
        "way": crate::ways::chosen(&saved).map(|w| w.entry.clone()),
        "status": saved.status,
        "fix_area": crate::fixarea::chosen(&saved),
    }))
}

/// A click on a line of the other sides (CamCraftLabs#1642): tries them, or checks the part with one of
/// them up. Each is a run of its own that rates the design as it is open now.
fn sides(params: &Value, click: Click) -> Result<Value, PluginError> {
    let (mut reply, rated) = rate_run(params, false)?;
    let (a, s) = (&rated.analysis, &rated.settings);
    let now = token()?;
    let Ok(Some(mut saved)) = load(&now) else {
        return Ok(reply);
    };
    // The design may have changed since the row was drawn: then its own check says what is so.
    if click == Click::Ask && rotate::wanted(a, s) {
        control::progress(0.6, t("progress.checking"));
        let hint = rotate::advise(&a.file, &rated.brep, a, s);
        let hint = hint.map_err(PluginError::Unsupported)?;
        saved.model.sides = other_sides::answer(hint.as_ref());
        reply["rotate"] = json!(hint);
        keep(&now, &saved)?;
        draw_kept(&now, &saved)?;
        shown(&now)?;
    }
    reply["sides"] = json!(saved.model.sides);
    Ok(reply)
}

/// The saved settings, with the sides of the check that the panel shows: its rows have the numbers of
/// that check's findings.
pub(super) fn settings_shown() -> Result<Value, PluginError> {
    let kept = load(&token()?).ok().flatten();
    let kept = kept.as_ref().map(|s| &s.model);
    Ok(other_sides::shown(stored("settings")?, kept))
}

/// A click on the checks row of a clean rating, which opens the checks (one row each) or closes
/// them: draws the panel again. The reply says whether the list is open.
fn checks(row: &str) -> Result<Value, PluginError> {
    let now = token()?;
    let mut saved = match load(&now) {
        Ok(Some(saved)) => saved,
        found => {
            let text = found
                .err()
                .unwrap_or_else(|| t("status.not_rated_yet").to_string());
            status(&text)?;
            ui::show_panel(PANEL, true)?;
            return Ok(json!({"selected": null, "status": text}));
        }
    };
    saved.view = list::clicked(&saved.model, &saved.view, row);
    keep(&now, &saved)?;
    draw_kept(&now, &saved)?;
    shown(&now)?;
    Ok(json!({
        "selected": null,
        "open": saved.view.open,
        "checks": saved.model.checks.len(),
    }))
}

/// **Show all**: every rule's findings again, after a rule row was clicked.
pub(super) fn show_all() -> Result<Value, PluginError> {
    let now = token()?;
    let mut saved = match load(&now) {
        Ok(Some(saved)) => saved,
        found => {
            let text = found
                .err()
                .unwrap_or_else(|| t("status.not_rated_yet").to_string());
            status(&text)?;
            ui::show_panel(PANEL, true)?;
            return Ok(json!({"shown": false, "status": text}));
        }
    };
    saved.view = list::View {
        all: true,
        ..Default::default()
    };
    keep(&now, &saved)?;
    let says = draw_kept(&now, &saved)?;
    shown(&now)?;
    Ok(json!({"shown": "all", "rules": saved.model.rules.len(), "status": says}))
}

/// **Save the log to a file**: the panel's last runs, oldest first, in the work folder, to
/// attach to a bug report (SolidCraft 0.60.2 gives a plugin no clipboard).
pub(super) fn log_save() -> Result<Value, PluginError> {
    let lines = log_lines()?;
    let text = runlog::file_text(&lines, env!("CARGO_PKG_VERSION"));
    files::write_file(crate::WORK_GRANT, runlog::LOG_FILE, text.as_bytes())?;
    // The folder is known only after an export named it; then the line says where the file
    // is, and before that it says which folder takes it (CamCraftLabs#1512).
    let kept = stored(plugin_panel::folder::KEY)?;
    let line = match kept.as_ref().and_then(Value::as_str) {
        Some(folder) => tf(
            "status.saved_log",
            &[(
                "file",
                &plugin_panel::folder::named(Some(folder), runlog::LOG_FILE),
            )],
        ),
        None => tf("status.saved_log_where", &[("file", &runlog::LOG_FILE)]),
    };
    super::lists::say(&token()?, &line, &lines)?;
    ui::show_panel(PANEL, true)?;
    Ok(json!({"saved": runlog::LOG_FILE, "lines": lines.len()}))
}

/// **Export report** (CamCraftLabs#574): rates the design again, so the report is of the shape
/// that is open, and writes the shop report as one web page to the work folder (page.rs).
pub(super) fn report_save(params: &Value) -> Result<Value, PluginError> {
    let now = token()?;
    // The rating below draws a new panel; the Make it page of the same shape stays in its tab, but not
    // one in another language (#1504).
    let ours = |s: &list::Saved| s.language == crate::text::language();
    let kept = match super::step::is_current(&now)? {
        true => load(&now).ok().flatten().filter(ours),
        false => None,
    };
    // From the sides that the panel shows; what it says of the other sides stands in the report and
    // stays in the panel (#1642).
    let again = kept.as_ref().map(|s| other_sides::again(params, &s.model));
    let (mut reply, mut rated) = rate_run(again.as_ref().unwrap_or(params), false)?;
    if let (Some(kept), Ok(Some(mut saved))) = (&kept, load(&now)) {
        let verdict = &mut rated.report.verdict;
        *verdict = other_sides::verdict(&kept.model.sides, verdict);
        saved.model.sides = kept.model.sides.clone();
        keep(&now, &saved)?;
    }
    let page = kept.and_then(|s| s.model.make_it);
    if let (Some(page), Ok(Some(mut saved))) = (page, load(&now)) {
        saved.model.make_it = Some(page);
        keep(&now, &saved)?;
    }
    let page = crate::page::html(&rated);
    files::write_file(crate::WORK_GRANT, crate::REPORT_FILE, page.as_bytes())?;
    let name = super::read::full_name(crate::REPORT_FILE)?;
    status(&tf("status.saved_report", &[("file", &name)]))?;
    reply["saved"] = json!(crate::REPORT_FILE);
    Ok(reply)
}

/// The entry whose failure rules a run's failure: Export report fails as the rating it runs.
pub(super) fn rating_of(entry: &str) -> &str {
    if entry == "report-save" {
        "rate"
    } else {
        entry
    }
}

/// What a run's reply says, for its log line: the error, the fix's status or the score.
fn result(reply: &Value) -> String {
    if let Some(e) = reply.get("error").and_then(Value::as_str) {
        return tf("log.failed", &[("reason", &e)]);
    }
    if let Some(s) = reply.get("status").and_then(Value::as_str) {
        return s.to_string();
    }
    match reply.get("score").and_then(Value::as_f64) {
        Some(score) => {
            let n = reply.get("finding_count").and_then(Value::as_u64);
            let score = format!("{score:.0}");
            tf("log.score", &[("score", &score), ("n", &n.unwrap_or(0))])
        }
        None => t("log.done").to_string(),
    }
}

/// Adds the line of the run `entry` that started at `started` (seconds since 1970) to the log
/// and to the panel's Log tab.
pub(super) fn log_run(entry: &str, started: u64, reply: &Value) -> Result<(), PluginError> {
    let rating = reply.get("rating").unwrap_or(reply);
    let design = rating
        .get("bodies")
        .and_then(Value::as_array)
        .map(|b| {
            b.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let used = usage();
    let run = runlog::Run {
        started,
        seconds: if started == 0 {
            0
        } else {
            clock::now().saturating_sub(started)
        },
        entry: entry.to_string(),
        design,
        faces: rating.get("faces").and_then(Value::as_u64),
        memory_bytes: used["memory_bytes"].as_u64().unwrap_or(0),
        memory_limit_bytes: used["memory_limit_bytes"].as_u64().unwrap_or(0),
        result: result(reply),
    };
    let lines = runlog::push(log_lines()?, runlog::line(&run));
    user_storage::set("log", &json!(lines).to_string())?;
    user_storage::set(runlog::NEWEST, &json!(runlog::newest(&lines)).to_string())?;
    ui::set_data(PANEL, &to_wit(runlog::rows(&lines)))
}
