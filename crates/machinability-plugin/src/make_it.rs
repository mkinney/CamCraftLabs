//! The Make it tab (CamCraftLabs#1295): one way to make the part, as the machinability crate's
//! worksheet gives it. Its dialog asks the three questions about the use of the part; the tab has
//! one row for each line, and a click on a line opens its why. The page to print goes into the
//! work folder. No score changes.
//! Provenance: our own form; the page itself is `machinability::worksheet`.

use crate::panel::{WIDTH, wrap};
use crate::report::Cell;
use crate::text::{t, tf};
use machinability::Settings;
use machinability::worksheet::{self, Answers, Sheet, page, words};
use serde::{Deserialize, Serialize};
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

/// The tab as the panel keeps it: the lines of the page, and the one whose why is open.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    pub lines: Vec<TabLine>,
    #[serde(default)]
    pub open: Option<usize>,
}

/// A line of the tab; a heading has no why.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TabLine {
    pub text: String,
    #[serde(default)]
    pub why: Option<String>,
}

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
    let brep = crate::read(step)?;
    few(brep.faces.len())?;
    worksheet::make(name, &brep, s, a)
}

/// The page to print.
pub fn html(sheet: &Sheet) -> String {
    page::html(sheet)
}

/// The page as the tab shows it: each heading, and its lines with their numbers.
pub fn tab(sheet: &Sheet) -> Tab {
    let mut lines = Vec::new();
    for s in &sheet.sections {
        lines.push(TabLine {
            text: s.title.clone(),
            why: None,
        });
        lines.extend(s.lines.iter().map(|l| TabLine {
            text: words::numbered(l),
            why: Some(words::why(l)),
        }));
    }
    Tab { lines, open: None }
}

/// The line that a click in the tab names: its rows are `m<n>`. None for a row of another table.
pub fn line_of(row: &str) -> Option<usize> {
    row.strip_prefix('m')?.parse().ok()
}

/// The tab after a click on line `n`: its why opens, or closes when it was open. A heading and a
/// line that is not there change nothing.
pub fn clicked(tab: &Tab, n: usize) -> Tab {
    let mut out = tab.clone();
    if tab.lines.get(n).is_some_and(|l| l.why.is_some()) {
        out.open = (tab.open != Some(n)).then_some(n);
    }
    out
}

/// The cells of the tab; before the first page one line says how to get it.
pub fn rows(tab: Option<&Tab>) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    let mut add = |id: &str, text: &str, indent: i64| {
        for line in wrap(text, WIDTH) {
            let k = out.len() / 3;
            out.extend(plugin_panel::cell_row("make", k, id, &line));
            out.push((format!("/make/{k}/indent"), Cell::Integer(indent)));
        }
    };
    let Some(tab) = tab else {
        add(crate::list::INFO_ROW, t("make_it.none"), 0);
        return out;
    };
    for (n, l) in tab.lines.iter().enumerate() {
        let id = format!("m{n}");
        add(&id, &l.text, i64::from(l.why.is_some()));
        if let Some(why) = l.why.as_ref().filter(|_| tab.open == Some(n)) {
            add(&id, why, 2);
        }
    }
    out
}
