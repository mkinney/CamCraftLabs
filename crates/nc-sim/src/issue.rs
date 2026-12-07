//! What the simulator reports: refusals of the control, limit findings, and the
//! moves of the run. Provenance: our own types; the finding form is CamCraftLabs#34.

use findings::{Finding, Location, Severity, Source, Suggestion, Why};

use crate::rules::Cite;

/// One thing the simulator found in a program.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub line: usize,
    pub block: String,
    pub rule_id: String,
    pub what: String,
    pub why: String,
    pub severity: Severity,
    /// The control refuses the program here (the run stops).
    pub refusal: bool,
    pub measured: Option<(String, String)>,
    pub cite: Option<Cite>,
    /// Used when no manual page applies (a machine value or an own rule).
    pub basis: Option<String>,
    pub fix: Option<String>,
}

impl Issue {
    /// The issue in the shared finding form.
    pub fn to_finding(&self, file: &str) -> Finding {
        let source = match (&self.cite, &self.basis) {
            (Some(c), _) => Source {
                document: Some(c.document.clone()),
                page: Some(c.page),
                ncfact: Some(c.fact.clone()),
            },
            (None, Some(b)) => Source {
                document: Some(b.clone()),
                ..Source::default()
            },
            (None, None) => Source {
                document: Some("nc-sim (no source given)".to_string()),
                ..Source::default()
            },
        };
        let (suggestions, no_safe) = match &self.fix {
            Some(f) => (
                vec![Suggestion {
                    fix: f.clone(),
                    trade_off: "changes the program; check the part and re-run the simulation"
                        .to_string(),
                    confidence: findings::Confidence::Unsure,
                }],
                None,
            ),
            None => (
                Vec::new(),
                Some(
                    "the simulator cannot tell whether the program, the post or the facts are wrong"
                        .to_string(),
                ),
            ),
        };
        Finding {
            tool: "nc-sim".to_string(),
            rule_id: self.rule_id.clone(),
            severity: self.severity,
            what: self.what.clone(),
            location: Location {
                file: Some(file.to_string()),
                line: Some(self.line),
                block: Some(self.block.clone()),
                detail: None,
            },
            why: Why {
                text: self.why.clone(),
                measured: self.measured.as_ref().map(|m| m.0.clone()),
                limit: self.measured.as_ref().map(|m| m.1.clone()),
                source,
            },
            suggestions,
            no_safe_suggestion: no_safe,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    Traverse,
    Feed,
    Arc,
    Probe,
}

/// One move of the path, in program units, work coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct Move {
    pub line: usize,
    pub kind: MoveKind,
    /// End point X, Y, Z, A, B, C.
    pub end: [f64; 6],
    pub feed: f64,
    /// Feed was in inverse-time mode (G93): the number is not a feed rate.
    pub inverse_time: bool,
    /// Arc centre X, Y, Z and counter-clockwise flag.
    pub arc: Option<([f64; 3], bool)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The control would run the program.
    Accepted,
    /// The control would refuse the program (first refusal in `issues`).
    Refused,
    /// A construct that the facts do not cover: nothing is claimed.
    NotSimulated,
}

/// The result of one run.
#[derive(Debug, Clone)]
pub struct Run {
    pub outcome: Outcome,
    pub issues: Vec<Issue>,
    pub moves: Vec<Move>,
    /// Line and reason of the first construct that is not simulated.
    pub not_simulated: Option<(usize, String)>,
    /// The modal state at the end, as `name=value` words.
    pub final_modal: Vec<String>,
}
