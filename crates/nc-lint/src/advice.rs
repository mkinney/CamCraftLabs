//! Guidance of a rule for the user (why it matters, fixes) and the conversion
//! of an nc-lint finding to the shared form of CamCraftLabs#34.
//! Original design; the guidance text is in our own words.

use findings::{Confidence, Location, Severity, Source, Suggestion, Why};
use serde::Deserialize;

use crate::check::Finding;
use crate::unread::Unchecked;

/// One suggested fix, as written in a rule file.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SuggestSpec {
    pub fix: String,
    pub trade_off: String,
    /// `false` when the tool cannot be sure the fix suits the job.
    #[serde(default = "yes")]
    pub sure: bool,
}

fn yes() -> bool {
    true
}

/// The user-facing part of a rule. All parts are optional when a rule file is
/// read; the shipped rule files must have them all (a test checks it), and
/// [`Advice::is_complete`] says whether a rule has them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Advice {
    /// Severity on the shared scale (the rule's own `severity` stays the gate:
    /// an `error` fails the lint run).
    pub impact: Option<Severity>,
    pub why: Option<String>,
    pub suggest: Vec<SuggestSpec>,
    /// Why no safe fix can be offered, for a rule that has no `suggest`.
    pub no_safe_suggestion: Option<String>,
}

impl Advice {
    /// Impact, why, and either a fix or the reason for none.
    pub fn is_complete(&self) -> bool {
        self.impact.is_some()
            && self.why.as_deref().is_some_and(|w| !w.trim().is_empty())
            && (!self.suggest.is_empty() != self.no_safe_suggestion.is_some())
    }
}

/// Text used when a rule file has no guidance yet; the finding then says so.
const MISSING: &str = "This rule has no guidance written yet.";

impl Finding {
    /// The finding in the shared form. `file` is the program's path.
    pub fn to_shared(&self, file: &str) -> findings::Finding {
        let a = &self.advice;
        let (suggestions, none) = if a.suggest.is_empty() {
            (
                Vec::new(),
                Some(a.no_safe_suggestion.clone().unwrap_or(MISSING.into())),
            )
        } else {
            let list = a.suggest.iter().map(|s| Suggestion {
                fix: s.fix.clone(),
                trade_off: s.trade_off.clone(),
                confidence: if s.sure {
                    Confidence::Sure
                } else {
                    Confidence::Unsure
                },
            });
            (list.collect(), None)
        };
        let (measured, limit) = match &self.measured {
            Some((m, l)) => (Some(m.clone()), Some(l.clone())),
            None => (None, None),
        };
        findings::Finding {
            tool: "nc-lint".into(),
            rule_id: self.rule.clone(),
            severity: a.impact.unwrap_or(Severity::Note),
            what: self.message.clone(),
            location: Location {
                file: Some(file.to_string()),
                line: Some(self.line),
                block: Some(self.block.clone()),
                detail: None,
            },
            why: Why {
                text: a.why.clone().unwrap_or_else(|| self.fact.clone()),
                measured,
                limit,
                source: Source {
                    document: Some(self.doc.clone()),
                    page: Some(self.page),
                    ncfact: None,
                },
            },
            suggestions,
            no_safe_suggestion: none,
        }
    }
}

/// The rule id of a part of the program that was not checked, in the shared form.
pub const NOT_CHECKED: &str = "NC-LINT-NOT-CHECKED";

impl Unchecked {
    /// The part that was not checked in the shared form: a note, never a pass.
    pub fn to_shared(&self, file: &str) -> findings::Finding {
        findings::Finding {
            tool: "nc-lint".into(),
            rule_id: NOT_CHECKED.into(),
            severity: Severity::Note,
            what: format!("not checked: {}", self.reason),
            location: Location {
                file: Some(file.to_string()),
                line: Some(self.line),
                block: Some(self.block.clone()),
                detail: None,
            },
            why: Why {
                text: "The control can do something here that the rules did not look at.".into(),
                measured: None,
                limit: None,
                source: Source {
                    document: Some("nc-lint own rule (no manual page)".into()),
                    page: None,
                    ncfact: None,
                },
            },
            suggestions: Vec::new(),
            no_safe_suggestion: Some("Check this part of the program by hand.".into()),
        }
    }
}

#[cfg(test)]
#[path = "advice_tests.rs"]
mod tests;
