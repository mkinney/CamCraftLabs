//! The other sides in the panel (CamCraftLabs#1642): for a part that cannot be made from the top, a button of
//! the tab All tries them. It is an entry of its own that runs as a job, so that **Check part** stays as
//! fast, SolidCraft can cancel it, and the first result stays until the answer is there. Then the answer
//! stands at the top of the list, with a row that checks the part with that side up, and after it one that
//! goes back. The design and the settings stay as they are; the answer and its words are the machinability
//! crate's (rotate.rs). A fix checks the part again by the numbers of the findings, so it must look from the
//! sides that the panel shows ([`shown`]).
//! Provenance: our own layout.

use crate::Rated;
use crate::fixarea::info;
use crate::list::{Model, Problem};
use crate::text::{label, tf};
use findings::ShopReport;
use machinability::outlook::{self, Outlook};
use machinability::rotate::{self, Rotation};
use machinability::settings::{parse_directions, top_only};
use machinability::text::{sentences, t};
use machinability::{Analysis, Settings};
use plugin_panel::Item;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The entry of the button.
pub const ENTRY: &str = "other-sides";
/// The seconds that the search may take: a run has SolidCraft's 100,000,000,000 units of fuel, and one that
/// uses them all is stopped without a word.
pub const LIMIT: u64 = 30;
/// The field of a run's values with the side that the panel shows or a click asks for: it goes over the
/// settings and the design's intent (intent.rs), and is never saved.
pub const SIDE: &str = "side";
/// The start of a row that checks from there.
const FROM: &str = "side:";
const TOP: &str = "3axis";

/// One line: a click on it checks from the side that its `row` names; a line without one is a sentence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub row: Option<String>,
    pub text: String,
}

/// What the panel says of the other sides.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sides {
    pub lines: Vec<Line>,
    /// The button works: they were not tried yet, or that did not go well.
    pub ask: bool,
    /// The numbers (from 1) of the findings that go away when the part is rotated, and their line.
    pub gone: Vec<usize>,
    pub gone_text: Option<String>,
    /// Whether and how the part can be made with them (CamCraftLabs#1644); a panel of an older version has none.
    #[serde(default)]
    pub outlook: Option<Outlook>,
    /// The settings of the check that the answer is for, as text: a number that is read from JSON again can
    /// differ in its last digit. None when they were not tried, and in a panel of an older version.
    #[serde(default)]
    pub checked: Option<String>,
}

fn key(s: &Settings) -> Option<String> {
    serde_json::to_string(s).ok()
}

impl Sides {
    /// Whether the problem goes away when the part is rotated: the list leaves it out.
    pub fn is_gone(&self, p: &Problem) -> bool {
        !p.findings.is_empty() && p.findings.iter().all(|n| self.gone.contains(n))
    }

    /// The answer as that for a check with the settings `s`.
    pub fn of(mut self, s: &Settings) -> Sides {
        self.checked = key(s);
        self
    }

    /// Whether it is the answer for a check with the settings `s`: with another stock, machine or material the
    /// other sides can give another one.
    fn is_of(&self, s: &Settings) -> bool {
        self.checked.is_some() && self.checked == key(s)
    }

    /// What a new rating `rated` of the same part says of the sides: the answer that the panel has, or its own
    /// when the settings are not those of the answer any more.
    pub fn still(self, rated: &Rated) -> Sides {
        match self.is_of(&rated.settings) {
            true => self,
            false => rated.model.sides.clone(),
        }
    }

    /// Puts the score and the verdict that the answer gives in a new rating of the same part (CamCraftLabs#1644):
    /// its reply, its first sentence and its report; not in one with other settings. Before
    /// `requirement::add`, which judges the score.
    pub fn settle(&self, rated: &mut Rated) -> Result<(), String> {
        let there = self.outlook.as_ref();
        let Some(there) = there.filter(|_| self.is_of(&rated.settings)) else {
            return Ok(());
        };
        let a = &mut rated.analysis;
        outlook::settle(a, Some(there))?;
        rated.reply["score"] = json!(a.score);
        rated.reply["verdict"] = json!(a.verdict);
        rated.report.verdict = machinability::shop::verdict(a);
        if let Some(score) = rated.model.rating.first_mut() {
            *score = crate::panel::score_line(a);
        }
        Ok(())
    }

    /// The answer in a report that has every finding: it stands before the verdict, and one line stands
    /// in place of the findings that go away.
    pub fn report(&self, report: &mut ShopReport) {
        // That a button tries them is no answer.
        let first = self.lines.iter().find(|l| l.row.is_none() && !self.ask);
        let first = first.map(|l| l.text.clone()).unwrap_or_default();
        report.verdict = sentences(&[first, report.verdict.clone()]);
        if let Some(line) = &self.gone_text {
            let mut n = 0;
            report.items.retain(|_| {
                n += 1;
                !self.gone.contains(&n)
            });
            report.add_section(t("sideup.heading"), vec![line.clone()]);
        }
    }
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

/// The tool directions that a click on `row` checks the part from.
pub fn picked(row: &str) -> Option<&str> {
    row.strip_prefix(FROM)
}

/// What a rating `a` with the settings `s` says of the sides: that the button tries the others, or where a
/// check from another side stands and the way back; nothing for a part that can be made from the top.
pub fn sides(a: &Analysis, s: &Settings) -> Sides {
    if rotate::wanted(a, s) {
        let button = label("button.other-sides");
        return Sides {
            lines: vec![say(tf("sides.ask", &[("button", &button)]))],
            ask: true,
            ..Sides::default()
        };
    }
    let is_rotated = match s.directions[..] {
        [_] => s.directions != top_only(),
        [a, b] => a == b.map(|x| -x),
        _ => false,
    };
    if !is_rotated {
        return Sides::default();
    }
    let words = rotate::words(a);
    let back = format!("{FROM}{TOP}");
    Sides {
        lines: vec![say(words.now), press(back, &words.back)],
        ..Sides::default()
    }
}

/// The side that a click chose, from what a check `used` (intent.rs `settings`): the next run looks from
/// there too. Without one it asks the settings and the design's intent again, which may have changed.
pub fn chosen(used: &Value) -> Option<String> {
    let machine = (used["from"]["machine"] == "panel").then(|| used["machine"].as_str());
    machine.flatten().map(String::from)
}

/// What the panel says once they were tried; [`Sides::of`] adds for which settings.
pub fn answer(hint: Option<&Rotation>) -> Sides {
    let Some(r) = hint else {
        return Sides {
            lines: vec![say(t("sideup.none"))],
            ..Sides::default()
        };
    };
    let mut lines = vec![say(r.text.clone())];
    if !r.directions.is_empty() {
        let row = format!("{FROM}{}", r.directions);
        lines.push(press(row, &rotate::check()));
    }
    lines.extend(r.gone_text.clone().map(say));
    Sides {
        lines,
        ask: !r.complete && r.sides.is_empty(),
        gone: r.gone.iter().map(|i| i + 1).collect(),
        gone_text: r.gone_text.clone(),
        outlook: r.outlook.clone(),
        checked: None,
    }
}

/// Puts the sentences of the new rating `from` in the panel `m`, which keeps its step: the score and, when the
/// design has a requirement, whether it is met.
pub fn take(m: &mut Model, from: &Model) {
    m.rating = from.rating.clone();
    if let (Some(steps), Some(new)) = (m.steps.as_mut(), &from.steps) {
        steps.open = new.open.clone();
        steps.failed = new.failed;
    }
}

/// The saved settings with the side that was chosen for the check that the panel `shown` has.
pub fn shown(saved: Option<Value>, shown: Option<&Model>) -> Value {
    with_side(saved, shown.and_then(|m| m.directions.as_deref()))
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
    let row = params.get("row").and_then(Value::as_str);
    with_side(saved, row.and_then(picked))
}

fn with_side(saved: Option<Value>, side: Option<&str>) -> Value {
    let mut out = saved.unwrap_or_else(|| json!({}));
    if let Some(side) = side {
        out[SIDE] = json!(side);
    }
    out
}

/// Puts the side of the `saved` settings in `out`, unless the call `params` names its own directions: it is
/// checked from these, whatever was clicked before.
pub fn keep(saved: &Value, params: &Value, out: &mut Value) {
    let own = params.get("directions").is_some_and(|d| !d.is_null());
    if let Some(side) = saved.get(SIDE).filter(|_| !own) {
        out[SIDE] = side.clone();
    }
}

/// Puts the side of a run's `values` in the settings `s`, when they look from other ones, and gives it.
pub fn over(values: &Value, s: &mut Settings) -> Result<Option<String>, String> {
    let Some(side) = values.get(SIDE).and_then(Value::as_str) else {
        return Ok(None);
    };
    let all = parse_directions(side)?;
    let is_other = all != s.directions;
    s.directions = all;
    Ok(is_other.then(|| side.into()))
}

/// The rows of the lines, for the top of the list.
pub fn items(lines: &[Line]) -> Vec<Item> {
    let item = |l: &Line| match &l.row {
        Some(row) => Item::new(row, &l.text, 0),
        None => info(&l.text, 0),
    };
    lines.iter().map(item).collect()
}
