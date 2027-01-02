//! Rule data model: control dialect facts from control manuals (cited by manual
//! and page, written in our own words), loaded from TOML files.

use serde::Deserialize;

use crate::advice::{Advice, SuggestSpec};
use crate::check::show;
use crate::source::Source;
use crate::state::{Modal, Plane};
use crate::token::{Code, Dialect, parse_code};

/// A rule file: the rules of one control.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSet {
    /// Control id, the same as in the ncfacts data (for example `fanuc-0if-mc`).
    pub control: String,
    pub title: String,
    /// Bare keywords of the control (for example Sinumerik `NORM`) that the
    /// tokenizer skips, so that a block with one is still read word by word.
    /// Any other multi-letter word makes the block a macro statement.
    #[serde(default)]
    pub keywords: Vec<String>,
    /// The dialect of the program text, and with it the tokenizer that reads
    /// it (default: RS-274 / ISO 6983 word-address blocks).
    #[serde(default)]
    pub dialect: Dialect,
    /// The mark at the start of a line that continues the block before it
    /// (Okuma OSP `$`); none on most controls.
    #[serde(default)]
    pub continuation: Option<char>,
    /// The canned cycles of this control that mean something else on others (Mazak mill
    /// `G75`); the usual ones (G73, G74, G76, G77, G81 to G89, G84.2, G84.3) need no entry.
    #[serde(default)]
    pub cycles: Vec<String>,
    /// The modal motion codes of this control besides G00 to G03 (KND K0T threading `G32`).
    /// They mean something else on others, such as the `G32` feed mode of the Fagor 8035 T.
    #[serde(default)]
    pub motions: Vec<String>,
    /// True when a fixed cycle code and a motion code in one block leave the fixed cycle active
    /// whatever the order (Okuma OSP-P300M p.138: G00 to G03 cancel the fixed cycle only when
    /// they stand alone). False, the default: the code written last is the mode of the block.
    #[serde(default)]
    pub cycle_wins_in_block: bool,
    #[serde(rename = "rule")]
    pub rules: Vec<Rule>,
}

/// One rule: one verified fact and the check that applies it. Unknown keys
/// are errors, so a misspelt optional key (`non_zero`, `scop`) cannot quietly
/// weaken a rule: the rule table is split into the common keys ([`RuleHead`])
/// and the check keys ([`Check`]), and each part denies unknown fields.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "toml::Table")]
pub struct Rule {
    pub id: String,
    pub severity: Severity,
    /// The fact, in our own words.
    pub fact: String,
    pub source: Source,
    /// The ncfacts claims that a generated rule comes from (empty for a hand-written rule).
    pub from_facts: Vec<FactRef>,
    /// Guidance for the user (why, severity on the shared scale, fixes).
    pub advice: Advice,
    pub check: Check,
}

/// One ncfacts claim that a generated rule was made from: its key (the control
/// is the rule file's), its value and its page. A drift test checks each one.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FactRef {
    pub subject: String,
    #[serde(default)]
    pub qualifier: String,
    pub predicate: String,
    pub object: String,
    pub page: u32,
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
    #[serde(default)]
    from_facts: Vec<FactRef>,
    impact: Option<findings::Severity>,
    why: Option<String>,
    #[serde(default)]
    suggest: Vec<SuggestSpec>,
    no_safe_suggestion: Option<String>,
}

const HEAD_KEYS: [&str; 9] = [
    "id",
    "severity",
    "fact",
    "source",
    "from_facts",
    "impact",
    "why",
    "suggest",
    "no_safe_suggestion",
];

impl TryFrom<toml::Table> for Rule {
    type Error = String;

    fn try_from(mut table: toml::Table) -> Result<Self, String> {
        let id = table
            .get("id")
            .and_then(toml::Value::as_str)
            .unwrap_or("(no id)")
            .to_string();
        let mut head = toml::Table::new();
        for key in HEAD_KEYS {
            if let Some(v) = table.remove(key) {
                head.insert(key.to_string(), v);
            }
        }
        let head: RuleHead = toml::Value::Table(head)
            .try_into()
            .map_err(|e| format!("rule {id}: {e}"))?;
        let check: Check = toml::Value::Table(table)
            .try_into()
            .map_err(|e| format!("rule {id}: {e}"))?;
        Ok(Rule {
            id: head.id,
            severity: head.severity,
            fact: head.fact,
            source: head.source,
            from_facts: head.from_facts,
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
    /// As `motion`, and also a block with the arc code written, or with it modal and the
    /// arc's I, J, K or radius P, but no endpoint word.
    Arc,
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
    /// Constant surface speed G96 is active (not ended by G97 in this block).
    ConstantSurfaceSpeed,
    /// An earlier block selected G18 or G19 (and this block selects no plane).
    NotXyPlane,
}

impl State {
    /// The state in a finding's message.
    pub(crate) fn name(self) -> &'static str {
        match self {
            State::CannedCycle => "a canned cycle is active",
            State::CutterComp => "cutter compensation is active",
            State::ArcMotion => "in arc mode (G02/G03)",
            State::InverseTime => "inverse time feed (G93) is active",
            State::ConstantSurfaceSpeed => "constant surface speed (G96) is active",
            State::NotXyPlane => "the active plane is G18 or G19",
        }
    }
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
        /// A file name in round brackets directly after the trigger code
        /// (Mach3 `M98 (part.tap)`) stands in for the word.
        #[serde(default)]
        or_file: bool,
        /// One-shot codes that cancel the trigger when written after it in the block: the
        /// control runs only the later code, so the trigger needs no words then.
        #[serde(default)]
        superseded_by: Vec<String>,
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
    /// that turns the state on (G41/G42/G41.1/G42.1 for `cutter_comp`, G93 for `inverse_time`,
    /// G96 for `constant_surface_speed`) counts too: the control runs it before the listed codes.
    ForbiddenWhile {
        codes: Vec<String>,
        state: State,
        #[serde(default)]
        same_block: bool,
        /// The code of the plane that is already active (G17 at the start) is
        /// allowed: only a change of plane is forbidden.
        #[serde(default)]
        plane_change: bool,
        /// For `plane_change`: the control's plane at program start (a lathe starts in G18).
        #[serde(default)]
        start_plane: Plane,
        /// G41 and G42 count only when they start compensation (not a change of side
        /// while it is on), and G40 only when it ends it.
        #[serde(default)]
        comp_change: bool,
    },
    /// These canned cycles must not run while G99 (return to the R point) is active, whichever
    /// of the two comes first: G99 is modal until G98.
    CycleReturnR { cycles: Vec<String> },
    /// Only these codes may be commanded, of every letter in `letters` (a control's G and M codes).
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
    /// After G80 cancels the motion mode, a block must not give axis words unless it states a new
    /// motion code or one of the `exempt` codes (they use axis words otherwise, such as G28, G92).
    AxisAfterCancel { exempt: Vec<String> },
    /// The program opens with a `%` header line and closes with the
    /// `N99999999 %` end block (the frame of a Heidenhain ISO program).
    ProgramFrame {},
    /// The value of a parameter word (`Q201=-8`, Heidenhain ISO cycle) must lie in a range.
    ParamRange {
        letter: char,
        param: i64,
        min: f64,
        max: f64,
    },
    /// The program must contain one of these codes (M02, M30), or, when
    /// `or_percent`, be wrapped in two `%` lines.
    ProgramEnd {
        codes: Vec<String>,
        #[serde(default)]
        or_percent: bool,
    },
}

impl RuleSet {
    /// Reads a rule file's text and checks that every code in it parses, and that the modal
    /// state follows each code that a rule looks for in it (the rule could never fire).
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let set: RuleSet = toml::from_str(text).map_err(|e| format!("rule file: {e}"))?;
        if set.rules.is_empty() {
            return Err("rule file: no rule, so nothing would be checked (the generated sets are in rules/generated)".to_string());
        }
        for c in set.cycles.iter().chain(&set.motions) {
            parse_code(c).map_err(|e| format!("cycles or motions: {e}"))?;
        }
        let modal = Modal::for_control(
            codes(&set.cycles),
            codes(&set.motions),
            set.cycle_wins_in_block,
        );
        for rule in &set.rules {
            if let Check::ForbiddenWhile {
                state: State::CannedCycle | State::ArcMotion | State::NotXyPlane,
                same_block: true,
                ..
            } = rule.check
            {
                return Err(format!(
                    "rule {}: same_block does not apply to canned_cycle, arc_motion and not_xy_plane",
                    rule.id
                ));
            }
            rule.check
                .code_lists()
                .into_iter()
                .flatten()
                .try_for_each(|c| parse_code(c).map(|_| ()))
                .map_err(|e| format!("rule {}: {e}", rule.id))?;
            let lost = codes(rule.check.motion_codes());
            if let Some(&c) = lost.iter().find(|&&c| !modal.follows(c)) {
                return Err(format!(
                    "rule {}: {} is no motion code or cycle of this set (name it in motions or cycles)",
                    rule.id,
                    show(c)
                ));
            }
        }
        Ok(set)
    }
}

/// Parses a list of codes; the list was validated by [`RuleSet::from_toml`].
pub fn codes(list: &[String]) -> Vec<Code> {
    list.iter().filter_map(|s| parse_code(s).ok()).collect()
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
