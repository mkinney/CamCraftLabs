//! The Make it tab (CamCraftLabs#1295): one way to make the part, as the machinability crate's
//! worksheet gives it. Its dialog asks the three questions about the use of the part; the tab has
//! one row for each line, and a click on a line opens its why. The page to print goes into the
//! work folder. No score changes.
//! Provenance: our own form; the page itself is `machinability::worksheet`.

use crate::list::Model;
use crate::report::Cell;
use crate::text::{REVIEWED, language, t, tf};
use machinability::Settings;
use machinability::brep::Brep;
use machinability::worksheet::{self, Answers, Sheet, page, words};
use plugin_panel::lines;
pub use plugin_panel::lines::{Tab, TabLine, clicked, line_of};
use serde_json::{Map, Value, json};

/// The entry that makes the page, and the one behind the panel's button, which opens its dialog.
pub const ENTRY: &str = "make-it";
pub const ASK_ENTRY: &str = "make-it-ask";
/// The page to print, in the work folder.
pub const FILE: &str = "machinability-make-it.html";
/// Where the user's storage keeps the last answers, for the dialog.
pub const KEY: &str = "make-it";
/// The questions, in the order of the dialog.
const QUESTIONS: [&str; 3] = ["load", "wet", "slide"];
/// A part with more faces is not a first part, and rating it and making its page in one run could
/// pass SolidCraft's limit for a run. Our own number.
pub const MOST_FACES: usize = 150;

/// The dialog: the three questions, each yes, no or not said.
pub fn schema() -> Value {
    let ask = |id: &'static str| {
        json!({"type": "string", "title": t(id), "default": "", "oneOf": [
            {"const": "", "title": t("choice.not_said")},
            {"const": "yes", "title": t("choice.yes")},
            {"const": "no", "title": t("choice.no")}]})
    };
    json!({"type": "object", "additionalProperties": true, "properties": {
        "load": ask("field.make_it.load"),
        "wet": ask("field.make_it.wet"),
        "slide": ask("field.make_it.slide")}})
}

/// The answers of the dialog or of a script, and what is kept of them for the next dialog.
pub fn answers(params: &Value) -> Result<(Answers, Value), String> {
    let mut kept = Map::new();
    let mut found = [None; 3];
    for (key, answer) in QUESTIONS.iter().zip(&mut found) {
        let said = match params.get(key) {
            None | Some(Value::Null) => "",
            Some(Value::String(s)) => s.trim(),
            Some(_) => return Err(tf("error.make_it.answer", &[("field", key)])),
        };
        *answer = match said {
            "" => None,
            "yes" => Some(true),
            "no" => Some(false),
            _ => return Err(tf("error.make_it.answer", &[("field", key)])),
        };
        kept.insert(key.to_string(), json!(said));
    }
    let [load, wet, slide] = found;
    Ok((Answers { load, wet, slide }, Value::Object(kept)))
}

/// Refuses a part of `n` faces when they are too many.
pub fn few(n: usize) -> Result<(), String> {
    if n <= MOST_FACES {
        return Ok(());
    }
    let numbers: [(&str, &dyn std::fmt::Display); 2] = [("n", &n), ("most", &MOST_FACES)];
    Err(tf("error.make_it.faces", &numbers))
}

/// The page of the exported design, with the settings that its rating used.
pub fn sheet(step: &str, name: &str, s: &Settings, a: &Answers) -> Result<Sheet, String> {
    sheet_of(&crate::read(step)?, name, s, a)
}

/// [`sheet`] for a part that is read.
pub fn sheet_of(brep: &Brep, name: &str, s: &Settings, a: &Answers) -> Result<Sheet, String> {
    few(brep.faces.len())?;
    crate::whole(brep)?;
    worksheet::make(name, brep, s, a)
}

/// The page to print: it carries the sentence of a machine translation when the plugin's language
/// is unreviewed (CamCraftLabs#1690), as the saved report does. The machinability crate knows the
/// texts but not the review mark of the catalogs, so the plugin hands the sentence over.
pub fn html(sheet: &Sheet) -> String {
    page::html(
        sheet,
        plugin_panel::notice::report_notice(language(), REVIEWED),
    )
}

/// The page as the tab shows it: each heading, and its lines with their numbers.
pub fn tab(sheet: &Sheet) -> Tab {
    let mut lines = Vec::new();
    for s in &sheet.sections {
        lines.push(TabLine::heading(s.title.clone()));
        let line = |l| TabLine::new(words::numbered(l), words::why(l));
        lines.extend(s.lines.iter().map(line));
    }
    Tab { lines, open: None }
}

/// The cells of the tab; before the first page one line says how to get it.
pub fn rows(tab: Option<&Tab>) -> Vec<(String, Cell)> {
    match tab {
        Some(tab) => lines::rows("make", tab),
        None => say(t("make_it.none")),
    }
}

/// [`rows`] of the panel `m`; for a part that gets no page the line says why.
pub fn page(m: &Model) -> Vec<(String, Cell)> {
    let why = m.on.as_ref().and_then(|on| on.no_page.as_ref());
    match why {
        Some(why) if m.make_it.is_none() => say(why),
        _ => rows(m.make_it.as_ref()),
    }
}

fn say(text: &str) -> Vec<(String, Cell)> {
    lines::note("make", crate::list::INFO_ROW, text)
}
