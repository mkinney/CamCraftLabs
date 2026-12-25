//! Findings and the report of one post check: each finding with its line and citation, the
//! coverage of each check category, and what was not checked. Our own design (CamCraftLabs#663).

use serde::Serialize;

use crate::binding::{Binding, FactRef, Rule, Severity};
use crate::limits::Limits;
use crate::tool_number::TableUse;

/// The check categories of CamCraftLabs#663.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    ModalGroups,
    MWords,
    CannedCycles,
    SetupState,
    ToolChange,
    Spindle,
    Arcs,
    Feed,
    Words,
    ToolNumbers,
    ProbeMoves,
    MachineMoves,
    CutterComp,
    Rotation,
    IoWords,
    BlockWords,
    SoftLimits,
}

impl Category {
    pub const ALL: [Category; 17] = [
        Category::ModalGroups,
        Category::MWords,
        Category::CannedCycles,
        Category::SetupState,
        Category::ToolChange,
        Category::Spindle,
        Category::Arcs,
        Category::Feed,
        Category::Words,
        Category::ToolNumbers,
        Category::ProbeMoves,
        Category::MachineMoves,
        Category::CutterComp,
        Category::Rotation,
        Category::IoWords,
        Category::BlockWords,
        Category::SoftLimits,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Category::ModalGroups => "modal groups",
            Category::MWords => "number of M codes in a block",
            Category::CannedCycles => "canned cycles",
            Category::SetupState => "state before motion",
            Category::ToolChange => "tool change",
            Category::Spindle => "spindle at cuts",
            Category::Arcs => "arcs",
            Category::Feed => "feed",
            Category::Words => "dwell, offset, speed and tool words",
            Category::ToolNumbers => "tool numbers (T, H, D and the P of G10)",
            Category::ProbeMoves => "probe moves",
            Category::MachineMoves => "machine moves (G53)",
            Category::CutterComp => "cutter compensation",
            Category::Rotation => "rotation (G68)",
            Category::IoWords => "I/O words (M62 to M68)",
            Category::BlockWords => "words of G5, G5.1, G43.2 and M66",
            Category::SoftLimits => "soft limits",
        }
    }
}

/// What a finding rests on.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "basis", rename_all = "snake_case")]
pub enum Cite {
    /// A claim of the control's ncfacts data.
    Fact { control: String, fact: FactRef },
    /// The machine limits given for the run, with their source.
    Limits { source: String },
    /// No control fact: an own rule of this checker, with its reason. Never an error.
    Own { reason: String },
}

impl std::fmt::Display for Cite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cite::Fact { control, fact } => write!(f, "{control}: {fact}"),
            Cite::Limits { source } => write!(f, "machine limits: {source}"),
            Cite::Own { reason } => write!(f, "own rule, no control fact: {reason}"),
        }
    }
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    /// 1-based line of the program.
    pub line: usize,
    pub category: Category,
    /// Short stable id of the check, e.g. `peck-positive`.
    pub check: &'static str,
    pub severity: Severity,
    pub message: String,
    pub cite: Cite,
}

/// Whether a category has a rule for the control.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Coverage {
    pub category: Category,
    /// Number of rules (or limits) that check this category for the control.
    pub rules: usize,
}

impl Coverage {
    /// The coverage of every category. A rule that only looks tools up in the tool table counts
    /// when there is one.
    pub(crate) fn of(binding: &Binding, limits: Option<&Limits>) -> Vec<Self> {
        let table = limits.is_some_and(|l| l.tools.is_some());
        let runs = |r: &&Rule| match r {
            Rule::ToolNumber { tool, .. } => table || !tool.only_in_table(),
            _ => true,
        };
        Category::ALL
            .iter()
            .map(|&category| Self {
                category,
                rules: if category == Category::SoftLimits {
                    limits.map_or(0, Limits::count)
                } else {
                    let of_category = |r: &&Rule| r.category() == category;
                    binding
                        .rules
                        .iter()
                        .filter(runs)
                        .filter(of_category)
                        .count()
                },
            })
            .collect()
    }
}

/// A part of the program that was not checked, with the reason.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Skipped {
    pub line: usize,
    pub reason: String,
}

/// How much of the program the checks saw, so that a clean report shows what it covered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Checked {
    /// Feed moves (G1, G2, G3, G33, G33.1, cycle blocks, probe moves).
    pub feed_moves: usize,
    pub arcs: usize,
    /// Centre-format arcs whose start and end radius were compared.
    pub arc_radii_compared: usize,
    pub cycle_blocks: usize,
    pub tool_changes: usize,
}

/// The result of one run.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub control: String,
    pub findings: Vec<Finding>,
    pub coverage: Vec<Coverage>,
    pub checked: Checked,
    /// Lines not checked (macro statements, moves from an unknown position), at most
    /// [`MAX_SKIPPED`] kept; `skipped_total` counts all.
    pub skipped: Vec<Skipped>,
    pub skipped_total: usize,
    pub blocks: usize,
    /// Whether tools were looked up in the tool table of the user.
    pub tool_table: TableUse,
}

/// Skipped lines kept in a report.
pub const MAX_SKIPPED: usize = 50;

impl Report {
    /// The program fails: at least one error.
    pub fn fails(&self) -> bool {
        self.findings.iter().any(|f| f.severity == Severity::Error)
    }

    /// A part of the program was not checked, or the program has no block: a result with no
    /// finding is then not a clean one.
    pub fn incomplete(&self) -> bool {
        self.skipped_total > 0 || self.blocks == 0
    }

    /// Categories with no rule for the control.
    pub fn not_covered(&self) -> impl Iterator<Item = Category> + '_ {
        self.coverage
            .iter()
            .filter(|c| c.rules == 0)
            .map(|c| c.category)
    }

    pub(crate) fn skip(&mut self, line: usize, reason: impl Into<String>) {
        self.skipped_total += 1;
        if self.skipped.len() < MAX_SKIPPED {
            self.skipped.push(Skipped {
                line,
                reason: reason.into(),
            });
        }
    }
}
