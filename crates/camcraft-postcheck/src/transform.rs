//! Coordinate transforms that stay active until a code cancels them: polar coordinates, scaling,
//! mirror image, rotation, tilted plane, dynamic work offset, cylinder and polar interpolation,
//! lathe diameter mode. The walk does not compute them: while one is active, no position is known.
//! Which code starts and cancels each one is from the ncfacts of the four controls
//! (G68.1, G68.3 and G68.4 have no fact there: decision file); our own code.

use camcraft_nclint::token::{Block, Code};

use crate::flow::squeeze;
use crate::known::Mode;
use crate::run::fmt_num;
use crate::state::AXES;

/// The transforms that are active independently of each other. The first three are the mirror
/// image of X, Y and Z, because a cancel can name one axis only.
const KINDS: usize = 11;
const MIRROR: usize = 0;

/// The transforms of the control while it reads a program. `Unset` is off.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Transforms {
    active: [Mode<Code>; KINDS],
    /// The program has a code that starts it, or a G code whose number is an expression.
    used: [bool; KINDS],
}

/// The transform that a code starts (`true`) or cancels (`false`). A code that has this meaning
/// on one control only is read so on all: the worst result is a line listed as not checked.
fn switch(c: Code) -> Option<(usize, bool)> {
    if c.0 != 'G' {
        return None;
    }
    Some(match c.1 {
        511 | 1010 => (MIRROR, true),
        501 | 1000 => (MIRROR, false),
        160 => (3, true),
        150 => (3, false),
        510 => (4, true),
        500 => (4, false),
        680..=684 => (5, true),
        690 => (5, false),
        2680 => (6, true),
        2690 => (6, false),
        2540 => (7, true),
        2550 => (7, false),
        121 | 1120 => (8, true),
        131 | 1130 => (8, false),
        70 => (9, true),
        80 => (9, false),
        // Cylinder mapping: the same code ends it, with words that differ. It is not followed.
        71 | 1070 => (10, true),
        _ => return None,
    })
}

/// Whether `c` starts or cancels a transform.
pub(crate) fn is_transform(c: Code) -> bool {
    switch(c).is_some()
}

impl Transforms {
    /// All off, at the start of the program with these blocks.
    pub fn of(blocks: &[Block]) -> Self {
        let mut t = Self::default();
        for b in blocks {
            let text = squeeze(&b.text);
            for part in text.split('G').skip(1) {
                if part.starts_with(['#', '[']) {
                    t.used = [true; KINDS];
                    continue;
                }
                let end = part
                    .find(|c: char| !c.is_ascii_digit() && c != '.')
                    .unwrap_or(part.len());
                let code = part[..end].parse::<f64>().ok();
                let code = code.map(|n| ('G', (n * 10.0).round() as i64));
                match code.and_then(switch) {
                    Some((MIRROR, true)) => t.used[..AXES.len()].fill(true),
                    Some((kind, true)) => t.used[kind] = true,
                    _ => {}
                }
            }
        }
        t
    }

    /// Applies one code of block `b`. Returns whether a transform started or ended.
    pub fn apply(&mut self, c: Code, b: &Block) -> bool {
        let Some((kind, on)) = switch(c) else {
            return false;
        };
        let before = self.active;
        let to = if on { Mode::Set(c) } else { Mode::Unset };
        if kind == MIRROR {
            // The axes that the block names; with no axis word, all of them.
            let all = !"XYZABCUVW".chars().any(|l| b.has(l));
            for (slot, axis) in self.active.iter_mut().zip(AXES) {
                if all || b.has(axis) {
                    *slot = to;
                }
            }
        } else {
            self.active[kind] = to;
        }
        on || self.active != before
    }

    /// After a line that can do anything. A transform that is off, and that no line of the program
    /// starts, stays off: otherwise nothing after a subprogram call would be checked.
    pub fn forget(&mut self) {
        for (slot, used) in self.active.iter_mut().zip(self.used) {
            if used || !slot.is_unset() {
                *slot = Mode::Unknown;
            }
        }
    }

    /// The state after lines that may or may not have run.
    pub fn merge(mut self, ran: Self) -> Self {
        for (slot, other) in self.active.iter_mut().zip(ran.active) {
            *slot = slot.merge(other);
        }
        self
    }

    /// Whether a transform is active or may be.
    pub fn any(&self) -> bool {
        self.active.iter().any(|m| !m.is_unset())
    }

    /// Why a position is not checked now, when a transform is active or may be.
    pub fn reason(&self) -> Option<String> {
        if let Some(c) = self.active.iter().find_map(|m| m.get()) {
            let code = fmt_num(c.1);
            return Some(format!(
                "coordinate transform active (G{code}): position not checked"
            ));
        }
        self.any().then(|| {
            "a coordinate transform may be active after a line that is not evaluated: position not \
             checked"
                .into()
        })
    }
}
