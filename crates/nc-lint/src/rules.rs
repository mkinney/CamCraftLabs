//! Rule data model: control dialect facts from control manuals (cited by manual
//! and page, written in our own words), loaded from TOML files.

use serde::Deserialize;

use crate::token::{Code, parse_code};

/// A rule file: the rules of one control.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSet {
    /// Control id, the same as in the knowledge graph (for example `fanuc-0if-mc`).
    pub control: String,
    pub title: String,
    #[serde(rename = "rule")]
    pub rules: Vec<Rule>,
}

/// One rule: one verified fact and the check that applies it.
/// (`deny_unknown_fields` does not work with a flattened enum, so a misspelt
/// optional field is ignored; the tests load each rule file.)
#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    pub id: String,
    #[serde(default)]
    pub severity: Severity,
    /// The fact, in our own words.
    pub fact: String,
    pub source: Source,
    #[serde(flatten)]
    pub check: Check,
}

/// Where the fact comes from.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Manual document number.
    pub doc: String,
    /// PDF page of the manual.
    pub page: u32,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    #[default]
    Error,
    Warning,
}

/// When a trigger code applies to a block.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum When {
    /// The code is written in the block.
    #[default]
    InBlock,
    /// The code is the active motion mode (written or modal) and the block moves an axis.
    Motion,
}

/// Where a required word may be.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// In the same block.
    #[default]
    Block,
    /// In the same block or any earlier block (a modal word such as F or S).
    Modal,
}

/// A modal state of the control before the block.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// A drilling canned cycle is active (not cancelled by G80 in this block).
    CannedCycle,
    /// Cutter radius compensation G41/G42 is active (not cancelled in this block).
    CutterComp,
    /// The block's motion mode is G02 or G03.
    ArcMotion,
}

/// The check that a rule makes.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Check {
    /// A non-zero whole-number value of these words must have a decimal point.
    DecimalPoint { words: Vec<char> },
    /// A trigger code needs one of these words.
    RequiresWord {
        triggers: Vec<String>,
        #[serde(default)]
        when: When,
        any_of: Vec<char>,
        #[serde(default)]
        scope: Scope,
        /// The word's value must not be zero.
        #[serde(default)]
        nonzero: bool,
    },
    /// A trigger code must not have a word of `first` and a word of `second` together.
    WordsTogether {
        triggers: Vec<String>,
        #[serde(default)]
        when: When,
        first: Vec<char>,
        second: Vec<char>,
    },
    /// The value of a word must lie in a range.
    WordRange {
        word: char,
        min: f64,
        max: f64,
        #[serde(default)]
        integer: bool,
    },
    /// At most `max` words with this letter in one block.
    MaxPerBlock { letter: char, max: usize },
    /// Two codes of one modal group must not be in one block.
    SameGroup { groups: Vec<Vec<String>> },
    /// These codes must not be commanded in this state.
    ForbiddenWhile { codes: Vec<String>, state: State },
    /// A full circle (end point equals start point) must not use R.
    FullCircleR,
    /// Each word is an address letter with a well-formed number.
    WordFormat,
}

impl RuleSet {
    /// Reads a rule file's text and checks that every code in it parses.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let set: RuleSet = toml::from_str(text).map_err(|e| format!("rule file: {e}"))?;
        for rule in &set.rules {
            rule.check
                .code_lists()
                .into_iter()
                .flatten()
                .try_for_each(|c| parse_code(c).map(|_| ()))
                .map_err(|e| format!("rule {}: {e}", rule.id))?;
        }
        Ok(set)
    }
}

impl Check {
    fn code_lists(&self) -> Vec<&Vec<String>> {
        match self {
            Check::RequiresWord { triggers, .. } | Check::WordsTogether { triggers, .. } => {
                vec![triggers]
            }
            Check::ForbiddenWhile { codes, .. } => vec![codes],
            Check::SameGroup { groups } => groups.iter().collect(),
            _ => Vec::new(),
        }
    }
}

/// Parses a list of codes; the list was validated by [`RuleSet::from_toml`].
pub fn codes(list: &[String]) -> Vec<Code> {
    list.iter().filter_map(|s| parse_code(s).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_rule_file() {
        let text = r#"
control = "test"
title = "Test"
[[rule]]
id = "T-1"
kind = "requires_word"
triggers = ["G01"]
when = "motion"
any_of = ["F"]
scope = "modal"
fact = "Linear feed moves need a feed rate."
source = { doc = "DOC-1", page = 9 }
"#;
        let set = RuleSet::from_toml(text).unwrap();
        assert_eq!(set.rules.len(), 1);
        assert_eq!(set.rules[0].severity, Severity::Error);
        assert!(matches!(
            set.rules[0].check,
            Check::RequiresWord {
                when: When::Motion,
                scope: Scope::Modal,
                ..
            }
        ));
    }

    #[test]
    fn rejects_a_bad_code() {
        let text = r#"
control = "test"
title = "Test"
[[rule]]
id = "T-1"
kind = "forbidden_while"
codes = ["Gxx"]
state = "cutter_comp"
fact = "x"
source = { doc = "D", page = 1 }
"#;
        let err = RuleSet::from_toml(text).unwrap_err();
        assert!(err.contains("T-1"), "{err}");
    }
}
