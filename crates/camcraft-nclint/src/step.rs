//! The kind of motion a block commands and the motion of one block: the RS-274 /
//! ISO 6983 modal reading of a program, our own design (CamCraftLabs).

use crate::state::Pos;

/// What kind of motion a block commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    Rapid,
    Feed,
    /// An arc; `cw` is G02.
    Arc {
        cw: bool,
    },
    /// A drilling cycle at one hole; the end is the hole bottom.
    Cycle,
    /// A probing (skip) move: G31 on Fanuc and Haas, G38.x on LinuxCNC.
    Probe,
}

/// The motion of one block.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub line: usize,
    pub kind: MoveKind,
    pub start: Pos,
    pub end: Pos,
    /// Arc centre (absolute, in the arc plane's axes X/Y/Z), when given by I/J/K.
    pub center: Option<[Option<f64>; 3]>,
    /// Arc radius word R, when given.
    pub radius: Option<f64>,
    pub feed: Option<f64>,
    pub inverse_time: bool,
    /// Plane code times ten (170, 180, 190).
    pub plane: i64,
}

impl Step {
    /// Indices (into X/Y/Z) of the two axes of the arc plane.
    pub fn plane_axes(&self) -> (usize, usize) {
        match self.plane {
            180 => (2, 0),
            190 => (1, 2),
            _ => (0, 1),
        }
    }
}
