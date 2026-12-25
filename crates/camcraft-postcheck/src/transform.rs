//! Coordinate transforms that stay active until a code cancels them: polar coordinates, scaling,
//! mirror image, rotation, tilted plane, dynamic work offset, cylinder and polar interpolation,
//! lathe diameter mode, tool centre point control, and the rotation kept in a work offset. The walk
//! does not compute them:
//! while one is active, no position is known.
//! Which code starts and cancels each one is from the ncfacts of the four controls
//! (G68.1, G68.3 and G68.4 have no fact there: decision file); our own code.

use camcraft_nclint::token::{Block, Code};
use camcraft_nclint::unread::repeated;

use crate::blocks::with_open_comment;
use crate::flow::{squeeze, words};
use crate::known::Mode;
use crate::run::fmt_num;
use crate::state::{AXES, g, value};
use crate::unread::unread_g;

/// The transforms that are active independently of each other. The first three are the mirror
/// image of X, Y and Z, because a cancel can name one axis only.
const KINDS: usize = 12;
const MIRROR: usize = 0;
const SCALING: usize = 4;
const ROTATION: usize = 5;

/// Every work offset may be rotated: bits 0 to 9 of `Transforms::rotated`.
const ANY_OFFSET: u16 = 0x3FF;

/// The transforms of the control while it reads a program. `Unset` is off.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Transforms {
    active: [Mode<Code>; KINDS],
    /// The program has a code that starts it, or a G code whose number is an expression.
    used: [bool; KINDS],
    /// The work offsets that have a rotation or may have one: bit 1 for G54 to bit 9 for G59.3,
    /// and bit 0 for an offset that is not known, which nothing clears.
    rotated: u16,
    /// The program has a line that rotates a work offset.
    rotates: bool,
    /// The last G68 had an I, J or K word: on FANUC a conversion in space, not in the plane.
    in_space: bool,
    /// A G69 has ended a rotation in the plane, and no absolute move has followed.
    pub(crate) cancelled: Mode<()>,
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
        510 => (SCALING, true),
        500 => (SCALING, false),
        680..=684 => (ROTATION, true),
        690 => (ROTATION, false),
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
        // Tool centre point control: the words give the tool tip, and the axes go elsewhere when the
        // tool or the table is tilted. Any plain length offset, or its cancel, ends it.
        434 | 435 | 2340 => (11, true),
        430 | 440 | 490 => (11, false),
        _ => return None,
    })
}

/// Whether `c` starts or cancels a transform.
pub(crate) fn is_transform(c: Code) -> bool {
    switch(c).is_some()
}

/// The bit of work offset `p` in `Transforms::rotated`.
fn offset_bit(p: Option<i64>) -> u16 {
    match p {
        Some(n @ 1..=9) => 1 << n,
        _ => 1,
    }
}

/// The number that G10 gives to the work offset of `code` (540 is G54, number 1). G54.1 and, on
/// PathPilot, G59 can pick an offset with a P word that the walk does not keep: not known.
fn offset_number(code: i64) -> Option<i64> {
    match code {
        540 | 550 | 560 | 570 | 580 => Some((code - 530) / 10),
        591..=593 => Some(code - 584),
        _ => None,
    }
}

impl Transforms {
    /// All off, at the start of the program with these blocks.
    pub fn of(blocks: &[Block]) -> Self {
        let mut t = Self::default();
        for b in blocks {
            let text = squeeze(&with_open_comment(&b.text));
            let line = words(&text).map(|words| Block {
                words,
                ..Block::default()
            });
            let mut probe = Self::default();
            probe.assign(&text);
            if let Some(line) = &line {
                probe.rotate_offset(line, Mode::Unset);
            }
            t.rotates |= probe.rotated != 0;
            if unread_g(b) {
                t.used = [true; KINDS];
                t.rotates = true;
            }
            // Only the first of two words with one letter is read above.
            let twice = line.as_ref().is_some_and(|l| repeated(&l.words).is_some());
            for part in text.split('G').skip(1) {
                if part.starts_with(['#', '[']) {
                    t.used = [true; KINDS];
                    t.rotates = true;
                    continue;
                }
                let end = part
                    .find(|c: char| !c.is_ascii_digit() && c != '.')
                    .unwrap_or(part.len());
                let code = part[..end].parse::<f64>().ok();
                let code = code.map(|n| ('G', (n * 10.0).round() as i64));
                // A G10 in a line that cannot be read as words, or not in one way only.
                t.rotates |= code == Some(g(100)) && (line.is_none() || twice);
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
        if kind == ROTATION {
            self.cancelled = match self.plane_rotation() {
                _ if on => Mode::Unset,
                Mode::Set(true) => Mode::Set(()),
                Mode::Unknown => Mode::Unknown,
                _ => self.cancelled,
            };
        }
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
        if c == g(680) {
            self.in_space = ['I', 'J', 'K'].iter().any(|l| b.has(*l));
        }
        on || self.active != before
    }

    /// Applies the rotation of a G10 block, with the active work offset `active`. L2 sets the
    /// rotation of offset P to R, and P0 is the active one (LinuxCNC p. 942, PathPilot p. 8).
    /// L20 with R counts as a rotation too; only L2 with R0 ends one. The R of the other L
    /// numbers is a tool value. Returns whether the block may change a rotation.
    pub fn rotate_offset(&mut self, b: &Block, active: Mode<i64>) -> bool {
        // `Some(None)` is a word with an expression.
        let l = b.word('L').map(|w| w.value);
        let sets = matches!(l, Some(None)) || l == Some(Some(2.0)) || l == Some(Some(20.0));
        if !b.has_code(g(100)) || !sets || !b.has('R') {
            return false;
        }
        let p = value(b, 'P').filter(|p| p.fract() == 0.0);
        let p = match p.map(|p| p as i64) {
            Some(0) => active.get().and_then(offset_number),
            p => p,
        };
        let bit = offset_bit(p);
        if value(b, 'R') != Some(0.0) {
            self.rotated |= bit;
        } else if l == Some(Some(2.0)) && bit != 1 {
            self.rotated &= !bit;
        }
        true
    }

    /// Applies a line of parameter assignments (squeezed text): #5230 holds the rotation of G54,
    /// #5250 that of G55, and so on to #5390 (LinuxCNC p. 955, PathPilot p. 20). A parameter whose
    /// number is computed can be one of them. Writing 0 starts no rotation, and ends none here.
    pub fn assign(&mut self, text: &str) {
        let text = text.rsplit("THEN").next().unwrap_or(text);
        let mut to: Vec<&str> = text.split('=').collect();
        let last = to.pop().and_then(|v| v.parse::<f64>().ok());
        if to.len() == 1 && last == Some(0.0) {
            return;
        }
        for p in to {
            let Some((before, name)) = p.rsplit_once('#') else {
                continue;
            };
            let indirect = before.ends_with('#');
            match name.parse::<i64>() {
                Ok(n) if !indirect => {
                    if (5230..=5390).contains(&n) && (n - 5230) % 20 == 0 {
                        self.rotated |= offset_bit(Some((n - 5230) / 20 + 1));
                    }
                }
                Err(_) if name.starts_with('<') && !indirect => {}
                _ => self.rotated |= 1,
            }
        }
    }

    /// After a line that can do anything. A transform that is off, and that no line of the program
    /// starts, stays off: otherwise nothing after a subprogram call would be checked.
    pub fn forget(&mut self) {
        for (slot, used) in self.active.iter_mut().zip(self.used) {
            if used || !slot.is_unset() {
                *slot = Mode::Unknown;
            }
        }
        if self.rotates || self.rotated != 0 {
            self.rotated = ANY_OFFSET;
        }
        self.doubt_cancelled();
    }

    /// After a block that may have made the absolute move that a G69 needs.
    pub fn doubt_cancelled(&mut self) {
        if !self.cancelled.is_unset() {
            self.cancelled = Mode::Unknown;
        }
    }

    /// The state after lines that may or may not have run.
    pub fn merge(mut self, ran: Self) -> Self {
        for (slot, other) in self.active.iter_mut().zip(ran.active) {
            *slot = slot.merge(other);
        }
        self.rotated |= ran.rotated;
        self.in_space |= ran.in_space;
        self.cancelled = self.cancelled.merge(ran.cancelled);
        self
    }

    /// Whether a G68 rotation in the plane is active. A G68 in space is not known to be one, and
    /// G68.1 to G68.4 are other functions.
    pub fn plane_rotation(&self) -> Mode<bool> {
        match self.active[ROTATION] {
            Mode::Set(c) if c == g(680) && !self.in_space => Mode::Set(true),
            Mode::Set(c) if c == g(680) => Mode::Unknown,
            Mode::Unknown => Mode::Unknown,
            Mode::Set(_) | Mode::Unset => Mode::Set(false),
        }
    }

    /// Whether scaling (G51) is active.
    pub fn scaling(&self) -> Mode<bool> {
        match self.active[SCALING] {
            Mode::Set(_) => Mode::Set(true),
            Mode::Unknown => Mode::Unknown,
            Mode::Unset => Mode::Set(false),
        }
    }

    /// Whether a transform is active or may be.
    pub fn any(&self) -> bool {
        self.rotated != 0 || self.active.iter().any(|m| !m.is_unset())
    }

    /// Why a position is not checked now, when a transform is active or may be.
    pub fn reason(&self) -> Option<String> {
        if let Some(c) = self.active.iter().find_map(|m| m.get()) {
            let code = fmt_num(c.1);
            return Some(format!(
                "coordinate transform active (G{code}): position not checked"
            ));
        }
        let why = if self.active.iter().any(|m| m.is_unknown()) {
            "a coordinate transform may be active after a line that is not evaluated: position not \
             checked"
        } else if self.rotated != 0 {
            "a work offset is or may be rotated (G10 R or its parameter): position not checked"
        } else {
            return None;
        };
        Some(why.into())
    }
}
