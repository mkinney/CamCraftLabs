//! Words that name a tool of the tool table: T, the H of G43 and G43.2, the D of G41 and G42, and the
//! P of G10 L1, L10 and L11. A number that no tool can have is refused as the control's fact says;
//! whether a tool is in the table is checked only when the user gives the table (`Limits::tools`).
//! The words are those of RS-274/NGC (NIST IR 6556); each rule cites its control's fact. Our own
//! code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code, Word};
use serde::{Deserialize, Serialize};

use crate::binding::{Binding, Rule};
use crate::io_words::has_exact_code;
use crate::limits::Limits;
use crate::run::{Ctx, fmt_num};

/// What the control does with the number 0 in place of a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zero {
    /// It takes 0.
    Allowed,
    /// It refuses 0.
    Refused,
    /// It takes 0 on one kind of tool changer only: with a tool table that has no tool 0, the block
    /// is listed as not checked.
    ByChanger,
}

/// What a control asks of a word that names a tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolWord {
    /// The rule holds for a block with one of these codes; with none listed, for every block.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub codes: Vec<String>,
    /// With numbers here, only for a block whose L word is one of them (G10 L1, not G10 L2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub l: Vec<u32>,
    pub letter: char,
    /// The block must have the word.
    #[serde(default)]
    pub needed: bool,
    pub zero: Zero,
    /// A negative number or a fraction is refused by this rule, with or without a tool table. Not
    /// set where a `word` rule of the binding says so already.
    #[serde(default)]
    pub whole: bool,
    /// The highest number that a tool of the control can have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u32>,
    /// The tool must be in the tool table that the user gives.
    #[serde(default)]
    pub in_table: bool,
}

/// Whether tools were looked up in a tool table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TableUse {
    /// The control has no rule that reads a tool table.
    NoRule,
    /// The control has one, and no table was given: no tool was looked up.
    NotGiven,
    Checked,
}

impl TableUse {
    pub(crate) fn of(binding: &Binding, limits: Option<&Limits>) -> Self {
        let reads = |r: &Rule| matches!(r, Rule::ToolNumber { tool, .. } if tool.in_table);
        if !binding.rules.iter().any(reads) {
            Self::NoRule
        } else if limits.is_some_and(|l| l.tools.is_some()) {
            Self::Checked
        } else {
            Self::NotGiven
        }
    }
}

/// What a rule says about a block: a finding with the id of its check, or a line not checked.
enum Outcome {
    Finding(&'static str, String),
    NotChecked(String),
}

impl ToolWord {
    /// The rule does nothing without a tool table.
    pub(crate) fn only_in_table(&self) -> bool {
        self.in_table
            && !self.needed
            && !self.whole
            && self.max.is_none()
            && self.zero != Zero::Refused
    }

    /// The code (and L word) of the block that the rule holds for, as text, with a space after it;
    /// `None` when the rule does not hold for the block.
    fn holds(&self, b: &Block, codes: &[Code]) -> Option<String> {
        let mut name = String::new();
        if !codes.is_empty() {
            let c = codes.iter().find(|c| has_exact_code(b, **c))?;
            name = format!("{}{} ", c.0, fmt_num(c.1));
        }
        if !self.l.is_empty() {
            let l = b.word('L')?;
            let v = l.value?;
            self.l.iter().find(|n| f64::from(**n) == v)?;
            name = format!("{name}{} ", l.raw);
        }
        Some(name)
    }

    fn judge(&self, b: &Block, lead: &str, limits: Option<&Limits>) -> Option<Outcome> {
        let bad = |msg: String| Some(Outcome::Finding("tool-number", msg));
        let Some(w) = b.word(self.letter) else {
            let msg = format!("{lead}with no {} word: it must name a tool", self.letter);
            return if self.needed { bad(msg) } else { None };
        };
        // A word with an expression has no value: the walk lists its whole block.
        let v = w.value?;
        if self.whole && (v < 0.0 || v.fract() != 0.0) {
            return bad(format!("{lead}{} is not a tool number", w.raw));
        }
        if v == 0.0 && self.zero == Zero::Refused {
            return bad(format!("{lead}{}: 0 is not a tool", w.raw));
        }
        if let Some(max) = self.max.filter(|m| v > f64::from(*m)) {
            return bad(format!("{lead}{}: the highest tool number is {max}", w.raw));
        }
        // A `word` rule reports the negative numbers that get here.
        if !self.in_table || v < 0.0 || (v == 0.0 && self.zero == Zero::Allowed) {
            return None;
        }
        look_up(w, v, lead, limits?)
    }
}

/// Looks tool `v` of word `w` up in the tool table, when there is one.
fn look_up(w: &Word, v: f64, lead: &str, limits: &Limits) -> Option<Outcome> {
    if limits.has_tool(v)? {
        return None;
    }
    if v == 0.0 {
        return Some(Outcome::NotChecked(format!(
            "{lead}{}: whether the control takes tool 0 depends on its tool changer",
            w.raw
        )));
    }
    let source = &limits.source;
    let msg = format!("{lead}{}: not in the tool table ({source})", w.raw);
    Some(Outcome::Finding("tool-not-in-table", msg))
}

/// Checks the words of one block that name a tool.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    let limits = cx.limits;
    let outcomes: Vec<(&Rule, Outcome)> = cx
        .rules()
        .filter_map(|(r, codes)| match r {
            Rule::ToolNumber { tool, .. } => {
                let lead = tool.holds(b, codes)?;
                Some((r, tool.judge(b, &lead, limits)?))
            }
            _ => None,
        })
        .collect();
    for (r, outcome) in outcomes {
        match outcome {
            Outcome::Finding(id, msg) => cx.emit(r, id, b.line, msg),
            Outcome::NotChecked(why) => cx.report.skip(b.line, why),
        }
    }
}
