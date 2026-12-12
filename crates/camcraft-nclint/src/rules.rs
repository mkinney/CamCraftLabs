//! Rule data model: control dialect facts from control manuals (cited by manual and page,
//! written in our own words), loaded from JSON files. Our own design (CamCraftLabs#1, #10).

use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Map, Value};
use thiserror::Error;

use crate::advice::{Advice, Impact, SuggestSpec};
use crate::source::Source;
use crate::token::{Code, Dialect, parse_code};

/// A rule file could not be read or does not follow the format.
#[derive(Debug, Error)]
pub enum Error {
    #[error("cannot read {}: {source}", .path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// The text is not valid rule JSON, or a rule breaks a rule of the format.
    #[error("{0}")]
    Rule(String),
}

/// A rule file: the rules of one control (the dialect that `lint` checks against).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSet {
    /// Control id, the same as in the ncfacts data (for example `fanuc-0if-mc`).
    pub control: String,
    pub title: String,
    /// Bare keywords of the control (for example Sinumerik `NORM`) that the tokenizer skips, so
    /// that a block with one is still read word by word. Any other multi-letter word makes the
    /// block a macro statement.
    #[serde(default)]
    pub keywords: Vec<String>,
    /// The dialect of the program text, and with it the tokenizer that reads it (default:
    /// RS-274 / ISO 6983 word-address blocks).
    #[serde(default)]
    pub dialect: Dialect,
    #[serde(rename = "rule")]
    pub rules: Vec<Rule>,
}

/// One rule: one verified fact and the check that applies it. Unknown keys are errors, so a
/// misspelt optional key (`non_zero`, `scop`) cannot quietly weaken a rule: the rule object is
/// split into the common keys ([`RuleHead`]) and the check keys ([`Check`]), and each part
/// denies unknown fields.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "Map<String, Value>")]
pub struct Rule {
    pub id: String,
    pub severity: Severity,
    /// The fact, in our own words.
    pub fact: String,
    pub source: Source,
    /// Guidance for the user (why, impact, fixes).
    pub advice: Advice,
    pub check: Check,
}

/// The keys every rule has, whatever its check.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleHead {
    id: String,
    #[serde(default)]
    severity: Severity,
    fact: String,
    source: Source,
    impact: Option<Impact>,
    why: Option<String>,
    #[serde(default)]
    suggest: Vec<SuggestSpec>,
    no_safe_suggestion: Option<String>,
}

const HEAD_KEYS: [&str; 8] = [
    "id",
    "severity",
    "fact",
    "source",
    "impact",
    "why",
    "suggest",
    "no_safe_suggestion",
];

impl TryFrom<Map<String, Value>> for Rule {
    type Error = String;

    fn try_from(mut object: Map<String, Value>) -> Result<Self, String> {
        let id = object
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("(no id)")
            .to_string();
        let mut head = Map::new();
        for key in HEAD_KEYS {
            if let Some(v) = object.remove(key) {
                head.insert(key.to_string(), v);
            }
        }
        let head: RuleHead =
            serde_json::from_value(Value::Object(head)).map_err(|e| format!("rule {id}: {e}"))?;
        let check: Check =
            serde_json::from_value(Value::Object(object)).map_err(|e| format!("rule {id}: {e}"))?;
        Ok(Rule {
            id: head.id,
            severity: head.severity,
            fact: head.fact,
            source: head.source,
            advice: Advice {
                impact: head.impact,
                why: head.why,
                suggest: head.suggest,
                no_safe_suggestion: head.no_safe_suggestion,
            },
            check,
        })
    }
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
    /// The code is the active motion mode (written or modal) and the block moves an axis
    /// with it (the axis words of a G92, G28 or G31 block, for example, are not its own).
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
    /// Inverse time feed G93 is active.
    InverseTime,
    /// An earlier block selected G18 or G19 (and this block selects no plane).
    NotXyPlane,
}

fn unbounded() -> f64 {
    f64::INFINITY
}

/// The check that a rule makes.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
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
        /// The word's value must be greater than zero.
        #[serde(default)]
        positive: bool,
        /// The rule applies only while this state holds (after the block).
        #[serde(default)]
        state: Option<State>,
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
        /// No upper limit when left out.
        #[serde(default = "unbounded")]
        max: f64,
        #[serde(default)]
        integer: bool,
    },
    /// At most `max` words with this letter in one block.
    MaxPerBlock { letter: char, max: usize },
    /// Two codes of one modal group must not be in one block.
    SameGroup { groups: Vec<Vec<String>> },
    /// These codes must not be commanded in this state. With `same_block`, a code of the block
    /// that turns the state on (G41/G42/G41.1/G42.1 for `cutter_comp`, G93 for `inverse_time`)
    /// counts too: the control runs it before the listed codes (its order of execution).
    ForbiddenWhile {
        codes: Vec<String>,
        state: State,
        #[serde(default)]
        same_block: bool,
    },
    /// Only these codes may be commanded, of every letter in `letters` (for example the G and
    /// M codes that a control supports).
    AllowedCodes {
        letters: Vec<char>,
        codes: Vec<String>,
    },
    /// A block with one of these codes must have no other G code.
    OnlyGCode { codes: Vec<String> },
    /// A full circle (end point equals start point) must not use R.
    FullCircleR {},
    /// Each word is an address letter with a well-formed number.
    WordFormat {},
    /// After G80 cancels the motion mode, a block must not give axis words unless it states a
    /// new motion code or one of the `exempt` codes (codes that take axis words for another
    /// purpose, such as G28 or G92).
    AxisAfterCancel { exempt: Vec<String> },
    /// The program opens with a `%` header line and closes with the `N99999999 %` end block
    /// (the frame of a Heidenhain ISO program).
    ProgramFrame {},
    /// The value of a numbered parameter word (`Q201=-8` in a Heidenhain ISO cycle block) must
    /// lie in a range.
    ParamRange {
        letter: char,
        param: i64,
        min: f64,
        max: f64,
    },
    /// The program must contain one of these codes (M02, M30), or, when `or_percent`, be
    /// wrapped in two `%` lines.
    ProgramEnd {
        codes: Vec<String>,
        #[serde(default)]
        or_percent: bool,
    },
}

/// The rule files that ship with the crate: `(control id, JSON text)`.
const BUILTIN: &[(&str, &str)] = &[
    ("fagor-8055t", include_str!("../rules/fagor-8055t.json")),
    ("fagor-8065", include_str!("../rules/fagor-8065.json")),
    ("fagor-8070", include_str!("../rules/fagor-8070.json")),
    ("fanuc-0id", include_str!("../rules/fanuc-0id.json")),
    (
        "fanuc-0if-lathe",
        include_str!("../rules/fanuc-0if-lathe.json"),
    ),
    ("fanuc-0if-mc", include_str!("../rules/fanuc-0if-mc.json")),
    ("fanuc-15b-mc", include_str!("../rules/fanuc-15b-mc.json")),
    (
        "fanuc-30i-lathe",
        include_str!("../rules/fanuc-30i-lathe.json"),
    ),
    ("fanuc-30i-mc", include_str!("../rules/fanuc-30i-mc.json")),
    ("fanuc-macro-b", include_str!("../rules/fanuc-macro-b.json")),
    ("g2core", include_str!("../rules/g2core.json")),
    ("grbl", include_str!("../rules/grbl.json")),
    ("grblhal", include_str!("../rules/grblhal.json")),
    ("gsk-218m", include_str!("../rules/gsk-218m.json")),
    ("gsk-980tb", include_str!("../rules/gsk-980tb.json")),
    (
        "haas-classic-lathe",
        include_str!("../rules/haas-classic-lathe.json"),
    ),
    (
        "haas-classic-mill",
        include_str!("../rules/haas-classic-mill.json"),
    ),
    ("haas-ngc-mill", include_str!("../rules/haas-ngc-mill.json")),
    (
        "heidenhain-itnc530",
        include_str!("../rules/heidenhain-itnc530.json"),
    ),
    (
        "heidenhain-tnc640",
        include_str!("../rules/heidenhain-tnc640.json"),
    ),
    ("linuxcnc", include_str!("../rules/linuxcnc.json")),
    ("mach4", include_str!("../rules/mach4.json")),
    (
        "sinumerik-808d-mill",
        include_str!("../rules/sinumerik-808d-mill.json"),
    ),
    (
        "sinumerik-808d-turn",
        include_str!("../rules/sinumerik-808d-turn.json"),
    ),
    (
        "sinumerik-810m",
        include_str!("../rules/sinumerik-810m.json"),
    ),
    (
        "sinumerik-828d-mill",
        include_str!("../rules/sinumerik-828d-mill.json"),
    ),
    (
        "sinumerik-840d",
        include_str!("../rules/sinumerik-840d.json"),
    ),
    ("sinumerik-one", include_str!("../rules/sinumerik-one.json")),
    ("sodick-edm", include_str!("../rules/sodick-edm.json")),
    ("tinyg", include_str!("../rules/tinyg.json")),
    (
        "tormach-pathpilot",
        include_str!("../rules/tormach-pathpilot.json"),
    ),
    ("uccnc", include_str!("../rules/uccnc.json")),
    ("winpcnc", include_str!("../rules/winpcnc.json")),
];

impl RuleSet {
    /// Reads a rule file (JSON text) and checks that every code in it parses.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let set: RuleSet =
            serde_json::from_str(text).map_err(|e| Error::Rule(format!("rule file: {e}")))?;
        for rule in &set.rules {
            if let Check::ForbiddenWhile {
                state: State::CannedCycle | State::ArcMotion | State::NotXyPlane,
                same_block: true,
                ..
            } = rule.check
            {
                return Err(Error::Rule(format!(
                    "rule {}: same_block applies only to cutter_comp and inverse_time",
                    rule.id
                )));
            }
            rule.check
                .code_lists()
                .into_iter()
                .flatten()
                .try_for_each(|c| parse_code(c).map(|_| ()))
                .map_err(|e| Error::Rule(format!("rule {}: {e}", rule.id)))?;
        }
        Ok(set)
    }

    /// Loads a rule file from disk.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let text = std::fs::read_to_string(path).map_err(|source| Error::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_json(&text)
    }

    /// The rule set that ships with the crate for a control id (see [`RuleSet::builtin_controls`]).
    pub fn builtin(control: &str) -> Result<Self, Error> {
        match BUILTIN.iter().find(|(id, _)| *id == control) {
            Some((_, text)) => Self::from_json(text),
            None => Err(Error::Rule(format!("no built-in rule set for {control:?}"))),
        }
    }

    /// The control ids that have a built-in rule set.
    pub fn builtin_controls() -> impl Iterator<Item = &'static str> {
        BUILTIN.iter().map(|(id, _)| *id)
    }
}

impl Check {
    fn code_lists(&self) -> Vec<&Vec<String>> {
        match self {
            Check::RequiresWord { triggers, .. } | Check::WordsTogether { triggers, .. } => {
                vec![triggers]
            }
            Check::ForbiddenWhile { codes, .. }
            | Check::AllowedCodes { codes, .. }
            | Check::OnlyGCode { codes }
            | Check::ProgramEnd { codes, .. } => vec![codes],
            Check::AxisAfterCancel { exempt } => vec![exempt],
            Check::SameGroup { groups } => groups.iter().collect(),
            _ => Vec::new(),
        }
    }
}

/// Parses a list of codes; the list was validated by [`RuleSet::from_json`].
pub fn codes(list: &[String]) -> Vec<Code> {
    list.iter().filter_map(|s| parse_code(s).ok()).collect()
}
