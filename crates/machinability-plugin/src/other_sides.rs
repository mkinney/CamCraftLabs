//! The other sides in the panel (CamCraftLabs#1642): a part that cannot be made from the top gets a row
//! at the top of the tab All that tries them, in a run of its own, so that **Check part** stays as fast
//! and within SolidCraft's limit for one run. Then the answer stands there, with a row that checks the
//! part with that side up, and after it one that goes back. The design and the settings stay as they
//! are; the answer and its words are the machinability crate's (rotate.rs). A fix checks the part again
//! by the numbers of the findings, so it must look from the sides that the panel shows ([`shown`]).
//! Provenance: our own layout.

use crate::fixarea::info;
use crate::list::Model;
use machinability::rotate::{self, Rotation};
use machinability::settings::top_only;
use machinability::text::{sentences, t};
use machinability::{Analysis, Settings};
use plugin_panel::Item;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The row that tries the other sides, and the start of a row that checks from there.
const ASK: &str = "side?";
const FROM: &str = "side:";
const TOP: &str = "3axis";

/// One line: a click on it does what its `row` says; a line without one is a sentence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub row: Option<String>,
    pub text: String,
}

fn say(text: impl Into<String>) -> Line {
    let text = text.into();
    Line { row: None, text }
}

fn press(row: String, text: &str) -> Line {
    Line {
        row: Some(row),
        text: text.into(),
    }
}

/// What a click on a row does.
#[derive(Debug, Clone, PartialEq)]
pub enum Click {
    /// Try the other sides.
    Ask,
    /// Check the part from these tool directions.
    From(String),
}

pub fn picked(row: &str) -> Option<Click> {
    if row == ASK {
        return Some(Click::Ask);
    }
    row.strip_prefix(FROM).map(|d| Click::From(d.into()))
}

/// The lines of a rating `a` with the settings `s`: the row that tries the other sides, or where a check
/// from another side stands and the way back; none for a part that can be made from the top.
pub fn lines(a: &Analysis, s: &Settings) -> Vec<Line> {
    if rotate::wanted(a, s) {
        return vec![press(ASK.into(), t("sideup.ask"))];
    }
    let is_rotated = match s.directions[..] {
        [_] => s.directions != top_only(),
        [a, b] => a == b.map(|x| -x),
        _ => false,
    };
    if !is_rotated {
        return Vec::new();
    }
    let words = rotate::words(a);
    let back = format!("{FROM}{TOP}");
    vec![say(words.now), press(back, t("sideup.top"))]
}

/// The tool directions of the settings `s` for the next run; none for tilted ones, which only the
/// saved settings have.
pub fn directions(s: &Settings) -> Option<String> {
    let along = |d: &[f64; 3]| d.iter().filter(|x| x.abs() > 1e-9).count() == 1;
    let all = &s.directions;
    all.iter().all(along).then(|| rotate::names(all))
}

/// The lines of the answer.
pub fn answer(hint: Option<&Rotation>) -> Vec<Line> {
    let Some(r) = hint else {
        return vec![say(t("sideup.none"))];
    };
    let mut out = vec![say(r.text.clone())];
    if !r.directions.is_empty() {
        let row = format!("{FROM}{}", r.directions);
        out.push(press(row, t("sideup.check")));
    }
    out.extend(r.gone_text.clone().map(say));
    out
}

/// The saved settings with the sides of the check that the panel `shown` has.
pub fn shown(saved: Option<Value>, shown: Option<&Model>) -> Value {
    let mut out = saved.unwrap_or_else(|| json!({}));
    if let Some(directions) = shown.and_then(|m| m.directions.as_ref()) {
        out["directions"] = json!(directions);
    }
    out
}

/// The click that checks the part again as the panel `m` shows it.
pub fn again(params: &Value, m: &Model) -> Value {
    let mut out = params.clone();
    if let Some(directions) = &m.directions {
        out["row"] = json!(format!("{FROM}{directions}"));
    }
    out
}

/// The saved settings with the side that the click `params` asks for; they are not saved.
pub fn settings(params: &Value, saved: Option<Value>) -> Value {
    let mut out = saved.unwrap_or_else(|| json!({}));
    let row = params.get("row").and_then(Value::as_str);
    if let Some(Click::From(directions)) = row.and_then(picked) {
        out["directions"] = json!(directions);
    }
    out
}

/// The rows of the lines, for the top of the list.
pub fn items(lines: &[Line]) -> Vec<Item> {
    let item = |l: &Line| match &l.row {
        Some(row) => Item::new(row, &l.text, 0),
        None => info(&l.text, 0),
    };
    lines.iter().map(item).collect()
}

/// What a report says of the sides before its verdict: the answer, once it was asked for.
pub fn verdict(lines: &[Line], verdict: &str) -> String {
    let said = lines.iter().filter(|l| l.row.is_none());
    let first = said.map(|l| l.text.clone()).next();
    sentences(&[first.unwrap_or_default(), verdict.into()])
}
