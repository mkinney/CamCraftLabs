//! The spec of one control for the rule generator (CamCraftLabs#8): which verified
//! ncfacts claims become rules, with the check options and the user guidance that
//! the facts do not hold. Our own format; no vendor source.

use serde::Deserialize;

/// The spec of one control: which facts become rules, with the check shape and
/// the user guidance that the facts do not hold, and a clean and a faulty
/// program for each rule (its test).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub control: String,
    pub title: String,
    /// Fact source title (as in the data) to the short manual id used in rules.
    pub docs: std::collections::BTreeMap<String, String>,
    /// The program dialect of the set (for example `heidenhain_iso`); the
    /// default is RS-274 / ISO 6983 word-address blocks.
    #[serde(default)]
    pub dialect: Option<String>,
    /// Bare keywords of the control that the tokenizer skips, as in the
    /// hand-written set of the same control.
    #[serde(default)]
    pub keywords: Vec<String>,
    /// The mark of a line that continues the block before it (Okuma OSP `$`).
    #[serde(default)]
    pub continuation: Option<char>,
    /// The canned cycles that only this control has under their code (`cycles` of a rule file).
    #[serde(default)]
    pub cycles: Vec<String>,
    /// The modal motion codes of this control besides G00 to G03 (`motions` of a rule file).
    #[serde(default)]
    pub motions: Vec<String>,
    /// True when a fixed cycle and a motion code in one block leave the cycle active whatever
    /// the order (`cycle_wins_in_block` of the rule file).
    #[serde(default)]
    pub cycle_wins_in_block: bool,
    /// Facts whose qualifier starts with one of these are not selected by
    /// `requires_word`, `needs_decimal_point` or `in_modal_group`: a set of the
    /// native language leaves out the facts of another mode (for example the
    /// Sinumerik `ISO dialect`, which has its own modal group numbers).
    #[serde(default)]
    pub skip_qualifiers: Vec<String>,
    #[serde(rename = "rule")]
    pub rules: Vec<SpecRule>,
}

/// One claim that a `claims` rule rests on. It must exist in the data, verified.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecClaim {
    pub subject: String,
    #[serde(default)]
    pub qualifier: String,
    pub predicate: String,
    pub object: String,
    pub page: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecRule {
    pub id: String,
    /// `requires_word`, `needs_decimal_point` or `in_modal_group` (the check is
    /// derived from the claims), or `claims` (the claim object is free text, such
    /// as an `alarm_if` or `same_block` claim: the spec gives `check`, the facts
    /// are cited and watched for drift, and the faulty program is the negative test).
    pub predicate: String,
    /// Fact subjects (codes or words); not used by `in_modal_group`.
    #[serde(default)]
    pub subjects: Vec<String>,
    /// Only the claims with these words as object (`requires_word`); default all.
    #[serde(default)]
    pub words: Vec<String>,
    /// Modal group numbers to turn into `same_group` (only `in_modal_group`).
    #[serde(default)]
    pub groups: Vec<String>,
    /// Subjects left out of the groups, for a claim that the data contradicts elsewhere.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// Count only the claims whose source is the one of the claim on `page`, so the
    /// manual that the rule cites is the manual of every member (`in_modal_group`).
    #[serde(default)]
    pub same_source: bool,
    /// The page that the rule cites; facts of other pages are kept as extra references.
    pub page: u32,
    /// Manual id to cite when it is not the one of the fact's source title.
    pub doc: Option<String>,
    /// `warning` for a rule that the oracle does not confirm; default `error`.
    pub severity: Option<String>,
    /// The claims of a `claims` rule.
    #[serde(default)]
    pub claims: Vec<SpecClaim>,
    /// The check keys of a `claims` rule (`kind` and its options).
    pub check: Option<toml::Table>,
    pub when: Option<String>,
    pub scope: Option<String>,
    #[serde(default)]
    pub nonzero: bool,
    #[serde(default)]
    pub positive: bool,
    pub impact: Option<String>,
    pub why: Option<String>,
    #[serde(default)]
    pub suggest: Vec<toml::Value>,
    /// Why no fix can be suggested safely (instead of `suggest`).
    pub no_safe_suggestion: Option<String>,
    /// A program that must not trigger this rule.
    pub clean: String,
    /// A program that must trigger this rule.
    pub fault: String,
}

impl Spec {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| format!("spec: {e}"))
    }
}
