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
    /// What the rating that they belong to was made from (made_from.rs); a panel of an older version has none, and
    /// its answer is not used again.
    #[serde(default)]
    pub from: Option<String>,
}

impl Sides {
    /// Whether the problem goes away when the part is rotated: the list leaves it out.
    pub fn is_gone(&self, p: &Problem) -> bool {
        !p.findings.is_empty() && p.findings.iter().all(|n| self.gone.contains(n))
    }

    /// Whether the answer is of the rating `m`: of the same part, with the same settings.
    pub fn is_of(&self, m: &Model) -> bool {
        self.from.is_some() && self.from == m.sides.from
    }

    /// Puts the score and the verdict that the answer gives in a new rating of the same part (CamCraftLabs#1644):
    /// its reply, its first sentence and its report. Before `requirement::add`, which judges the score. A rating
    /// made from anything else keeps its own.
    pub fn settle(&self, rated: &mut Rated) -> Result<(), String> {
        let Some(there) = self.outlook.as_ref().filter(|_| self.is_of(&rated.model)) else {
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

    /// Puts what the panel says of the other sides in the new rating `rated` and in its report: this answer when it
    /// is of that rating, else what the rating says itself.
    pub fn stay(&self, rated: &mut Rated) {
        if self.is_of(&rated.model) {
            rated.model.sides = self.clone();
        }
        rated.model.sides.report(&mut rated.report);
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

/// What the panel says once they were tried for the rating made `from` that.
pub fn answer(hint: Option<&Rotation>, from: Option<String>) -> Sides {
    let Some(r) = hint else {
        return Sides {
            lines: vec![say(t("sideup.none"))],
            from,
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
        from,
    }
}

/// Puts the sentences of the new rating `from` in the panel `m`, which keeps its step: the score and, when the
/// design has a requirement, whether it is met. When the settings changed since the panel's rating, its findings
/// are not those of the answer: the panel then gets the whole new rating, and this gives true.
pub fn take(m: &mut Model, from: &Model) -> bool {
    if !m.sides.is_of(from) {
        let page = m.make_it.take();
        *m = Model {
            make_it: page,
            ..from.clone()
        };
        return true;
    }
    m.rating = from.rating.clone();
    if let (Some(steps), Some(new)) = (m.steps.as_mut(), &from.steps) {
        steps.open = new.open.clone();
        steps.failed = new.failed;
    }
    false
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
