//! Per-control binding of the post checks to ncfacts claims: which fact each check cites
//! and the numbers it uses. Our own format (CamCraftLabs#663); the facts are in the ncfacts data.

use serde::{Deserialize, Serialize};

use crate::{
    block_words::WordForm, g_codes::GCodeSet, m_words::MWordLimit, o_words::OForm,
    params::ParamForm, program_end::EndForm, tool_number::ToolWord, words::WordRule,
};

pub use crate::arc_checks::ArcTolerance;
pub use crate::builtin::BUILTIN;
pub use crate::cycle_words::KeptWords;

/// The cited claim: the ncfacts key, its object, its source and page. Every field must match one
/// fact of the control exactly ([`crate::verify`]), so a citation cannot drift from the data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactRef {
    pub subject: String,
    pub qualifier: String,
    pub predicate: String,
    pub object: String,
    /// Public title of the document.
    pub source: String,
    /// `pdf_page` of the fact.
    pub page: u32,
}

impl std::fmt::Display for FactRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let q = if self.qualifier.is_empty() {
            String::new()
        } else {
            format!(" [{}]", self.qualifier)
        };
        write!(
            f,
            "{}{} {} \"{}\" ({}, p. {})",
            self.subject, q, self.predicate, self.object, self.source, self.page
        )
    }
}

/// How a finding of a rule counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// The control refuses the program, or the program depends on a state that a setting of the
    /// machine decides. Fails the check.
    Error,
    /// The fact is a recommendation, or the check is not exact. Reported, does not fail.
    Warning,
}

/// A modal state that a program should set itself before its first motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    /// G20 / G21.
    Units,
    /// G17 / G18 / G19.
    Plane,
    /// G90 / G91.
    Distance,
    /// G54 to G59.3, G54.1.
    WorkOffset,
}

/// Which switch of the cutter radius compensation a move carries out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Switch {
    /// G41 or G42.
    Start,
    /// G40.
    Cancel,
}

/// One rule: a check kind, its parameters and the fact it cites.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "check", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Rule {
    /// These I/O codes require words in their own block. With `any`, one listed word suffices.
    IoWords {
        codes: Vec<String>,
        words: String,
        #[serde(default)]
        any: bool,
        severity: Severity,
        fact: FactRef,
    },
    /// At most one code of each listed modal group in one block.
    ModalGroup {
        /// The group as the fact names it, e.g. `Group 1 (Motion)`.
        group: String,
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// None of the G codes that the control does not have.
    GCodes {
        set: GCodeSet,
        severity: Severity,
        fact: FactRef,
    },
    /// A block holds at most this many M codes.
    MWords {
        limit: MWordLimit,
        severity: Severity,
        fact: FactRef,
    },
    /// A canned cycle needs these words, given in its block or kept from the same cycle run. Z
    /// stands for the depth word: that of the drilling axis.
    CycleWords {
        codes: Vec<String>,
        words: String,
        severity: Severity,
        fact: FactRef,
    },
    /// The peck depth Q of these cycles must be greater than zero (or, with `zero_only`, not
    /// zero: the control takes the size of Q).
    PeckPositive {
        codes: Vec<String>,
        #[serde(default)]
        zero_only: bool,
        severity: Severity,
        fact: FactRef,
    },
    /// In absolute mode the R plane must not be below the cycle depth.
    CycleRBelowZ { severity: Severity, fact: FactRef },
    /// A cycle block needs at least one axis word.
    CycleAxisWord { severity: Severity, fact: FactRef },
    /// No canned cycle while cutter radius compensation is on.
    CycleUnderComp { severity: Severity, fact: FactRef },
    /// No canned cycle in inverse-time feed mode (G93).
    CycleInverseTime { severity: Severity, fact: FactRef },
    /// The repeat count L of a cycle block is a positive integer.
    CycleRepeatCount { severity: Severity, fact: FactRef },
    /// The dwell P of these cycles is not negative.
    CycleDwellNegative {
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// A cycle block has no rotary axis word (A, B, C).
    CycleRotaryAxis { severity: Severity, fact: FactRef },
    /// A cycle block does not mix X, Y, Z words with U, V, W words.
    CycleMixedAxes { severity: Severity, fact: FactRef },
    /// None of these codes while a drilling cycle is active (no G80 before them).
    CodeInCycle {
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// Axis words after G80 with no new motion code.
    AxisAfterCancel { severity: Severity, fact: FactRef },
    /// The program sets this state before its first motion.
    SetBeforeMotion {
        item: Item,
        severity: Severity,
        fact: FactRef,
    },
    /// M72 with no modal state saved before it at its call level (M70 or M73).
    RestoreUnsaved { severity: Severity, fact: FactRef },
    /// M6 with no tool selected by a T word before it or in its block.
    ToolChangeNoTool { severity: Severity, fact: FactRef },
    /// M6 while cutter radius compensation is on.
    ToolChangeUnderComp { severity: Severity, fact: FactRef },
    /// After M6, the tool length offset is set (G43) before the first feed move.
    LengthAfterChange { severity: Severity, fact: FactRef },
    /// These cycles and spindle-synchronized moves need the spindle turning.
    SpindleForCycle {
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// In constant surface speed (G96), no feed move with the spindle stopped.
    SpindleInCss { severity: Severity, fact: FactRef },
    /// A feed move (G1, G2, G3, a cycle) needs a feed rate other than zero.
    FeedSet { severity: Severity, fact: FactRef },
    /// In G93 every G1, G2, G3 block has its own F.
    InverseTimeEveryBlock { severity: Severity, fact: FactRef },
    /// After a switch to one of these feed modes a new F comes before the next feed move.
    NewFeedAfterSwitch {
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// A word that some codes need, or the values that the control takes for it.
    Word {
        word: WordRule,
        severity: Severity,
        fact: FactRef,
    },
    /// A word that names a tool of the tool table.
    ToolNumber {
        tool: ToolWord,
        severity: Severity,
        fact: FactRef,
    },
    /// Centre-format arc: start and end radius agree within the tolerance.
    ArcRadius {
        tolerance: ArcTolerance,
        severity: Severity,
        fact: FactRef,
    },
    /// Radius-format arc: the end point differs from the start point.
    ArcRadiusEndpoint { severity: Severity, fact: FactRef },
    /// An arc gives its size: R or a centre offset.
    ArcNoSize { severity: Severity, fact: FactRef },
    /// An arc does not mix R with centre offsets.
    ArcRadiusAndCentre { severity: Severity, fact: FactRef },
    /// An arc gives only the centre offsets of its plane.
    ArcOffPlaneCentre { severity: Severity, fact: FactRef },
    /// A probe move with one of these codes is at least this long. With both numbers zero, it
    /// must not end where it starts.
    ProbeLength {
        codes: Vec<String>,
        #[serde(default)]
        min_in: f64,
        #[serde(default)]
        min_mm: f64,
        severity: Severity,
        fact: FactRef,
    },
    /// No probe move in inverse-time feed mode (G93).
    ProbeInverseTime { severity: Severity, fact: FactRef },
    /// A probe move does not turn a rotary axis (A, B, C).
    ProbeRotary { severity: Severity, fact: FactRef },
    /// A probe move names X, Y or Z.
    ProbeLinearAxis { severity: Severity, fact: FactRef },
    /// A skip move (G31) has an F word in its own block.
    SkipFeed { severity: Severity, fact: FactRef },
    /// A skip move (G31) names at least one axis.
    SkipAxis { severity: Severity, fact: FactRef },
    /// A G53 move needs G0 or G1 as the motion mode.
    MachineMoveMode { severity: Severity, fact: FactRef },
    /// No G53 move while cutter radius compensation is on.
    MachineMoveUnderComp { severity: Severity, fact: FactRef },
    /// These codes do not turn cutter radius compensation on while it is on.
    CompAlreadyOn {
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// These codes need these words in their block.
    CompWords {
        codes: Vec<String>,
        words: String,
        severity: Severity,
        fact: FactRef,
    },
    /// At one of these codes, compensation is not on in one of these planes (G17, G18, G19).
    CompPlane {
        codes: Vec<String>,
        planes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// These plane codes do not change the plane while compensation is on.
    PlaneUnderComp {
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// None of these codes while compensation is on. With `l`, only a block whose L word is one
    /// of these numbers (G10 L1, L10 and L11 change the tool table; G10 L2 does not).
    CodeUnderComp {
        codes: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        l: Vec<u32>,
        severity: Severity,
        fact: FactRef,
    },
    /// The words of a block with one of these codes have this form.
    BlockWords {
        codes: Vec<String>,
        form: WordForm,
        severity: Severity,
        fact: FactRef,
    },
    /// A block with one of these codes has at least one axis word (G92 sets the offset from them).
    AxisWordRequired {
        codes: Vec<String>,
        /// The rule holds only for a block with none of these codes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        without: Option<crate::block_words::Codes>,
        /// With numbers here, only a block whose L word is one of them (G10 L10, L11, L20).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        l: Vec<u32>,
        /// A word with one of these letters also gives the block something to set.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        or_letters: String,
        severity: Severity,
        fact: FactRef,
    },
    /// A G10 block whose L word is one of these numbers (L2, L20: a work offset) has a P word that
    /// is an integer from `min` to `max`.
    OffsetNumber {
        l: Vec<u32>,
        min: u32,
        max: u32,
        severity: Severity,
        fact: FactRef,
    },
    /// These codes do not switch compensation while the motion mode is G2 or G3.
    CompInArcMode {
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// The move that starts or ends compensation is not an arc.
    CompArc {
        at: Switch,
        severity: Severity,
        fact: FactRef,
    },
    /// While compensation stays on, an arc block does not change the D word or the side.
    CompChangeInArc { severity: Severity, fact: FactRef },
    /// None of these codes while a G68 rotation is active (no G69 before them).
    CodeInRotation {
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// These plane codes do not change the plane while a G68 rotation is active.
    PlaneInRotation {
        codes: Vec<String>,
        severity: Severity,
        fact: FactRef,
    },
    /// No G68 while scaling (G51) and cutter radius compensation are both on.
    RotationInScaledComp { severity: Severity, fact: FactRef },
    /// The end of the program: a code that ends it, or a closing percent line.
    ProgramEnd {
        form: EndForm,
        severity: Severity,
        fact: FactRef,
    },
    /// An O-word with one of these keywords does not have this fault.
    OWords {
        form: OForm,
        severity: Severity,
        fact: FactRef,
    },
    /// The numbered and named parameters (`#5`, `#<name>`) do not have this fault.
    Parameters {
        form: ParamForm,
        severity: Severity,
        fact: FactRef,
    },
    /// The first move after the G69 that ends a rotation is absolute (G90).
    AbsoluteAfterRotation { severity: Severity, fact: FactRef },
}

/// The rules of one control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    /// ncfacts control id, e.g. `tormach-pathpilot`.
    pub control: String,
    /// Arc centre offsets are absolute (G90.1) until the program says otherwise. Most controls
    /// start incremental (G91.1); the cited fact of an `arc-radius` rule says which.
    #[serde(default)]
    pub arc_centre_absolute_at_start: bool,
    /// The fact that M6 stops the spindle. Without one, a tool change leaves it not known whether
    /// the spindle turns, and no rule that cites a fact rests on it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_change_stops_spindle: Option<FactRef>,
    /// The fact that the X of a dwell block (G4) is a time, not a move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dwell_takes_x: Option<FactRef>,
    /// The fact that a canned cycle drills along the axis perpendicular to the active plane.
    /// Without one, the depth and R of a cycle in G18 or G19 are not checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle_follows_plane: Option<FactRef>,
    /// The fact that the axis words of G43.1 are offset values, not a move. Without one, a G43.1
    /// block with axis words is listed as not checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_offset_takes_axes: Option<FactRef>,
    /// The fact that G41.1 and G42.1 turn cutter radius compensation on. Without one they can be
    /// another function (normal direction control on FANUC), and the walk does not follow them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamic_comp: Option<FactRef>,
    /// The fact that M72 restores the modes that M70 or M73 saved. Without one, M70 to M73 can be
    /// other functions, and the walk does not follow them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saves_state: Option<FactRef>,
    /// The fact that `;` ends a block, so that text after it is the next block. Without one, `;`
    /// starts a comment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semicolon_ends_block: Option<FactRef>,
    /// Cycle words kept when the cycle code changes. Every other word belongs to its own cycle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cycle_words_kept: Vec<KeptWords>,
    pub rules: Vec<Rule>,
}
