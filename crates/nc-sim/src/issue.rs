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
    /// The manual page of `basis`, when the machine file names one for the value.
    pub basis_page: Option<u32>,
    pub fix: Option<String>,
}

impl Issue {
    /// The source as one line of text. The text of a machine value can name more than one
    /// document, so its page goes first and not after the last of them.
    pub fn source_line(&self, file: &str) -> String {
        match (&self.cite, &self.basis, self.basis_page) {
            (None, Some(b), Some(page)) => format!("manual p.{page}: {b}"),
            _ => self.to_finding(file).why.source.show(),
        }
    }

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
                page: self.basis_page,
                ncfact: None,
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
    /// Start point X, Y, Z, A, B, C (the end of the move before; zero for the first).
    pub start: [f64; 6],
    /// End point X, Y, Z, A, B, C.
    pub end: [f64; 6],
    pub feed: f64,
    /// Feed was in inverse-time mode (G93): the number is not a feed rate.
    pub inverse_time: bool,
    /// Arc centre X, Y, Z and counter-clockwise flag.
    pub arc: Option<([f64; 3], bool)>,
    /// Program units were inch (G20) for this move.
    pub inch: bool,
    /// Plane of an arc: 170 (G17), 180 (G18) or 190 (G19).
    pub plane: i64,
    /// Path mode in force for this move (decides the corner at its end).
    pub blend: Blend,
    /// A G28/G30 move: it ends at a stored position that the simulator assumes.
    pub home: bool,
    /// What X, Y and Z of `start` are measured from.
    pub start_frame: [Frame; 3],
    /// What X, Y and Z of `end` are measured from.
    pub end_frame: [Frame; 3],
    /// Cutter compensation (G41/G42) puts the tool beside this path, at one end or both:
    /// it is on, or no move since G40 has brought the tool back to the path. The points
    /// of the path are the programmed ones, without the offset.
    pub beside_path: bool,
}

/// What one coordinate of the path is measured from. The path itself is printed with
/// every offset zero; the collision check in machine coordinates needs the difference.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Frame {
    /// No fact gives it: a stored G28/G30 position, or the place where a tool change or a
    /// probing move ends.
    #[default]
    Unknown,
    /// A canned cycle started while this axis was not in the cycle's work coordinates (the
    /// first move of a program, or after G53, G43 or a new work offset): the levels of the
    /// cycle cannot be compared with the start point.
    CycleStart,
    /// The place of the axis when the program starts. The coordinate is the distance from
    /// there (zero until an incremental word moves it).
    Start,
    /// Work coordinates: the work offset in force (code and the P of G54.1), and whether
    /// tool length compensation was on (Z is then the tool tip, else the spindle nose).
    Work { wcs: (i64, i64), tlo: bool },
    /// Machine coordinates (G53): the position of the axis itself, the spindle nose in Z.
    Machine,
}

/// How the control joins a move to the next one (G61, G61.1, G64).
#[derive(Debug, Clone, PartialEq)]
pub enum Blend {
    /// Stops at every end point unless the next move goes on in a straight line.
    Exact(Cite),
    /// Blends corners within this deviation, in the units of the machine file.
    Tolerance { value: f64, cites: Vec<Cite> },
    /// The facts do not say how the corner is run (the reason).
    Unknown(String),
}

/// Something between two moves that takes time or stops the motion.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub line: usize,
    /// Number of moves before it: it sits between `moves[after_move - 1]` and `moves[after_move]`.
    pub after_move: usize,
    pub kind: EventKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EventKind {
    /// A dwell (G4, or at the bottom of G82/G86/G89): seconds and the fact that
    /// gives the unit, or the reason why the time is not known.
    Dwell(Result<(f64, Cite), String>),
    /// M6.
    ToolChange,
    /// M3 or M4 starts the spindle or changes its direction (also the G86 restart).
    SpindleStart,
    /// G84 reverses the spindle at the bottom of the hole.
    SpindleReverse,
    /// M0 or M1: the machine waits for the operator.
    OperatorStop,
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

impl Run {
    /// The control refuses the program, or it cannot run on this machine as it is.
    pub fn fails(&self) -> bool {
        let stops = |i: &Issue| i.refusal || i.severity == Severity::WillFail;
        self.outcome == Outcome::Refused || self.issues.iter().any(stops)
    }

    /// The program, or a part of it, was not simulated or not compared with the machine.
    pub fn incomplete(&self) -> bool {
        self.outcome == Outcome::NotSimulated || !self.not_checked.is_empty()
    }
}

/// The result of one run.
#[derive(Debug, Clone)]
pub struct Run {
    pub outcome: Outcome,
    pub issues: Vec<Issue>,
    pub moves: Vec<Move>,
    /// Dwells, tool changes, spindle starts and stops between the moves.
    pub events: Vec<Event>,
    /// Line and reason of the first construct that is not simulated.
    pub not_simulated: Option<(usize, String)>,
    /// What was not compared with the machine though the program ran: the line and the reason.
    pub not_checked: Vec<(usize, String)>,
    /// The number of moves, from the first, that were made before the program set its units.
    pub moves_without_units: usize,
    /// The modal state at the end, as `name=value` words.
    pub final_modal: Vec<String>,
}
