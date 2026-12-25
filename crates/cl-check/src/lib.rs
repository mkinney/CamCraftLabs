//! cl-check: an independent check that a posted 3-axis toolpath does not
//! gouge the part and leaves the expected stock. The toolpath is read from
//! the posted NC program (or CamCraft's CL moves), sampled, and compared with
//! drop-cutter Z values and with a simulated cut stock; both oracles
//! (OpenCAMLib, CAMotics) run as external programs in a throwaway container.

/// Why a program with no move has no result: a clean one would say nothing.
pub const NO_MOVES: &str = "no move was read, so nothing was checked";

pub mod advice;
pub mod axis_report;
pub mod camotics;
pub mod case;
pub mod cl;
pub mod findings;
pub mod index;
pub mod lathe;
/// The multi-axis check engine ([`camcraft_clcheck::multiaxis`]) with the
/// text report and the shared finding form of this CLI ([`multiaxis::report`]).
pub mod multiaxis {
    pub use camcraft_clcheck::multiaxis::{
        case, catalog, check, interp, kin, program, project, shapes,
    };
    #[path = "report.rs"]
    pub mod report;
}
pub mod nc;
pub mod report;
pub mod run;
pub mod sample;
pub mod table;

/// A straight or circular (XY plane, helical in Z) tool-tip move.
#[derive(Debug, Clone, PartialEq)]
pub struct Move {
    /// Where the move comes from: the NC line number (1-based), or the
    /// index of the CL move (0-based) for CamCraft CL data.
    pub line: usize,
    pub kind: MoveKind,
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub arc: Option<Arc>,
    /// Index of the operation (in the case's operation list).
    pub op: usize,
    /// Unit tool axis in the part frame (0, 0, 1 for 3-axis work).
    pub axis: [f64; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    Rapid,
    Feed,
    /// A feed move that turns a part-turning axis while it cuts (CamCraftLabs
    /// #129): the tool axis changes along it, so the drop-cutter check does
    /// not sample it as a line (the multi-axis check of #95 checks these);
    /// the posted/CL axis comparison still checks its end pose.
    Simultaneous,
}

/// A circular move in the XY plane, with its centre and direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc {
    pub center: [f64; 2],
    pub ccw: bool,
}
