//! The plugin's own run log (CamCraftLabs#309): one line per run, the last [`KEEP`], shown in the
//! panel's Log tab and saved to a file in the work folder for a bug report. Each line has the
//! time, the entry, the design, the faces, the memory used against the limit, the time taken and
//! the result or the error in plain words. The memory lines leave SolidCraft's Messages: they are
//! written there only with the **Debug** setting.
//! SolidCraft 0.60.2 publishes a run's settings and files only when the run ends well, and throws
//! them away when it stops the run (`docs/plugin-runtime.md`, `docs/plugins.md` "Per-user
//! settings"), so a run that SolidCraft stops leaves no line and no start marker: the log can
//! hold only the runs that ended.
//! Provenance: our own format and our own day-count to calendar-date arithmetic (Gregorian).

use crate::text::{t, tf};
use serde_json::Value;

/// The lines the log keeps.
pub const KEEP: usize = 50;
/// The longest line, in bytes.
pub const LINE_BYTES: usize = 300;
/// The user setting with the newest rows of the Log tab, broken to the panel's width ([`newest`]).
pub const NEWEST: &str = "log_rows";
/// The most rows in it.
pub const NEWEST_ROWS: usize = 40;
/// The work-folder file **Save log** writes.
pub const LOG_FILE: &str = "machinability-log.txt";

/// The entries the run log records: the ones that rate the design or fix its shape.
pub fn logged(entry: &str) -> bool {
    entry == "rate" || entry.starts_with("fix")
}

/// One finished run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Run {
    /// Seconds since 1970 (UTC) when the run started; 0 when SolidCraft gave no clock.
    pub started: u64,
    pub seconds: u64,
    pub entry: String,
    pub design: String,
    pub faces: Option<u64>,
    pub memory_bytes: u64,
    pub memory_limit_bytes: u64,
    pub result: String,
}

/// `YYYY-MM-DD HH:MM:SS UTC` of seconds since 1970.
pub fn utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// The log line of a run.
pub fn line(r: &Run) -> String {
    let when = if r.started == 0 {
        t("log.no_clock").to_string()
    } else {
        utc(r.started)
    };
    let faces = r
        .faces
        .map(|f| tf("log.faces", &[("n", &f)]))
        .unwrap_or_default();
    let mib = |b: u64| b.div_ceil(1 << 20);
    let design = if r.design.is_empty() {
        t("log.the_design")
    } else {
        &r.design
    };
    let text = tf(
        "log.line",
        &[
            ("when", &when),
            ("entry", &r.entry),
            ("design", &design),
            ("faces", &faces),
            ("used", &mib(r.memory_bytes)),
            ("limit", &mib(r.memory_limit_bytes)),
            ("seconds", &r.seconds),
            ("result", &r.result),
        ],
    );
    crate::fix::clip(&text, LINE_BYTES)
}

/// The stored log (user storage `log`: a list of lines, oldest first).
pub fn lines(stored: Option<&Value>) -> Vec<String> {
    stored
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

/// The log with `line` added, the oldest lines dropped beyond [`KEEP`].
pub fn push(mut log: Vec<String>, line: String) -> Vec<String> {
    log.push(line);
    let extra = log.len().saturating_sub(KEEP);
    log.drain(..extra);
    log
}

/// The panel rows of the Log tab, newest first.
pub fn rows(log: &[String]) -> Vec<(String, crate::report::Cell)> {
    let newest: Vec<String> = log.iter().rev().cloned().collect();
    if newest.is_empty() {
        return plugin_panel::text_rows("log", &[t("log.none").to_string()]);
    }
    plugin_panel::text_rows("log", &newest)
}

/// The newest rows of the Log tab for the step into the workspace (CamCraftLabs#1505), one per line.
/// That step has a small fixed fuel, which a full log is over: reading and breaking 50 lines alone
/// costs more. So the run that adds a line keeps these rows ready. `…` stands last when the log has
/// more; the next check shows them all.
pub fn newest(log: &[String]) -> String {
    let lines = log.iter().rev();
    let mut rows: Vec<String> = lines
        .flat_map(|l| plugin_panel::wrap(l, plugin_panel::WIDTH))
        .take(NEWEST_ROWS + 1)
        .collect();
    if rows.len() > NEWEST_ROWS {
        rows.truncate(NEWEST_ROWS - 1);
        rows.push("…".into());
    }
    rows.join("\n")
}

/// The panel rows of what [`newest`] kept, as the JSON text of the user setting. None before the first
/// run of a version that keeps it.
pub fn newest_rows(stored: Option<&str>) -> Vec<(String, crate::report::Cell)> {
    let kept: String = stored
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();
    kept.lines()
        .enumerate()
        .flat_map(|(k, text)| plugin_panel::cell_row("log", k, &format!("log{k}"), text))
        .collect()
}

/// SolidCraft's log line when a run could not be added to the run log. The run itself stands:
/// logging is best effort, so a fix that changed the design is never taken back for its log.
pub fn not_logged(entry: &str, why: &str) -> String {
    format!("machinability: the {entry} run worked but is not in the panel's Log tab: {why}")
}

/// The run log is best effort (review of PR #354): the result of storing a run's line becomes
/// at most a line for SolidCraft's log ([`not_logged`]), never an error of the run, so a fix
/// that changed the design is never taken back because its line could not be stored.
pub fn best_effort<E: std::fmt::Debug>(entry: &str, stored: Result<(), E>) -> Option<String> {
    stored.err().map(|e| not_logged(entry, &format!("{e:?}")))
}

/// The text of the log file: every line, oldest first, for a bug report.
pub fn file_text(log: &[String], version: &str) -> String {
    let mut out = tf("log.file", &[("version", &version), ("n", &log.len())]);
    out.push('\n');
    for l in log {
        out.push_str(l);
        out.push('\n');
    }
    out
}
