//! The coordinates that the travel limits of a job belong to: the first work offset of the
//! program, as the operator set it. After a code that selects or writes another offset, or shifts
//! the coordinates (G52, G92), the same number is another place on the machine, so the limits do
//! not apply. That G52 with zero ends a local shift is from the ncfacts of the controls (FANUC
//! America Setup p. 161, Haas Mill Programming p. 52, LinuxCNC p. 891); our own code.

use camcraft_nclint::token::{Block, Code};

use crate::blocks::with_open_comment;
use crate::flow::{squeeze, words};
use crate::run::fmt_num;
use crate::state::{AXES, g, has_axis, value};
use crate::unread::unread_g;

/// A work offset: its code, and the P word of a code that takes one.
type Offset = (i64, Option<i64>);

/// The bit of an offset that is not known in `JobFrame::written`.
const ANY: u16 = 1;

/// Where the program is against the coordinates of the job.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct JobFrame {
    /// The offset of the job: the first one that the program selects.
    home: Option<Offset>,
    now: Option<Offset>,
    /// The offsets that the program writes: bit 1 for G54 to bit 9 for G59.3, bit 0 for any.
    written: u16,
    /// The axes that G52 has shifted.
    local: [bool; 3],
    /// The code of a shift that nothing here ends (G92, G92.3).
    shift: Option<Code>,
    /// A line that is not evaluated may have done any of these.
    doubt: bool,
    /// The program has a line that leaves the coordinates of the job.
    leaves: bool,
}

/// The work offset that a code of the block selects. G54.1, G154 and, on PathPilot, G59 can take
/// a P word; one with no number is a different offset each time.
fn selected(c: Code, b: &Block) -> Option<Offset> {
    let p = || value(b, 'P').map(|p| p.round() as i64);
    match c {
        ('G', 541 | 1540) => Some((c.1, p())),
        ('G', 590) if b.has('P') => Some((c.1, p())),
        ('G', 540..=593 | 1100..=1290) => Some((c.1, None)),
        _ => None,
    }
}

/// The number that G10 gives to an offset: 1 for G54 to 9 for G59.3.
fn number((code, p): Offset) -> Option<i64> {
    match (code, p) {
        (540..=590, None) if code % 10 == 0 => Some((code - 530) / 10),
        (591..=593, None) => Some(code - 584),
        _ => None,
    }
}

/// The line has a G code that is not known, or one that can change the coordinates.
fn may_change(text: &str) -> bool {
    text.split('G').skip(1).any(|part| {
        let end = part.find(|c: char| !c.is_ascii_digit() && c != '.');
        let code = part[..end.unwrap_or(part.len())].parse::<f64>().ok();
        code.is_none_or(|n| {
            let c = (n * 10.0).round() as i64;
            matches!(c, 100 | 520 | 540..=593 | 920 | 923 | 1100..=1290 | 1540)
        })
    })
}

/// A line of assignments (squeezed text) writes something else than a rotation (#5230 to #5390,
/// every twentieth: LinuxCNC p. 955), which `Transforms` follows.
fn writes_offset(text: &str) -> bool {
    let mut to: Vec<&str> = text.split('=').collect();
    to.pop();
    let rotation = |p: &str| {
        let n = p.rsplit('#').next().and_then(|n| n.parse::<i64>().ok());
        n.is_some_and(|n| (5230..=5390).contains(&n) && (n - 5230) % 20 == 0)
    };
    let own = |p: &str| {
        let n = p.rsplit('#').next().unwrap_or("");
        n.starts_with('<') || n.parse::<i64>().is_ok_and(|n| n < 1000)
    };
    to.iter()
        .any(|p| p.contains("##") || !(rotation(p) || own(p)))
}

impl JobFrame {
    /// The coordinates at the start of the program with these blocks.
    pub fn of(blocks: &[Block]) -> Self {
        let mut walk = Self::default();
        let leaves = blocks.iter().any(|b| {
            let text = squeeze(&with_open_comment(&b.text));
            if text.contains('#') && text.contains('=') {
                return writes_offset(&text);
            }
            let Some(words) = words(&text) else {
                return unread_g(b) || may_change(&text);
            };
            let unknown = words.iter().any(|w| w.letter == 'G' && w.value.is_none());
            let line = Block {
                words,
                ..Block::default()
            };
            walk.apply(&line, false);
            unknown || unread_g(b) || walk.reason().is_some()
        });
        Self {
            leaves,
            ..Self::default()
        }
    }

    /// Applies the codes of one block; `moved` when the program has moved in work coordinates
    /// before it. A program that moves first and selects an offset later has moved in one that is
    /// not known here.
    pub fn apply(&mut self, b: &Block, moved: bool) {
        let codes = || b.codes('G');
        for to in codes().filter_map(|c| selected(c, b)) {
            if self.home.is_none() && !moved {
                self.home = Some(to);
            }
            self.now = Some(to);
        }
        if codes().any(|c| c == g(100)) && has_axis(b) {
            self.write(b);
        }
        // Parameter input: the lines up to G11 can write any parameter, also one that holds a
        // work offset (L50: FANUC 16i/18i-MB p. 487; L52: 0i-D p. 298, 30i-A p. 570; L70:
        // Mitsubishi M700V p. 507).
        if codes().any(|c| c == g(100)) && value(b, 'L').is_some_and(|l| l >= 50.0) {
            self.doubt = true;
        }
        if codes().any(|c| c == g(520)) {
            for (slot, a) in self.local.iter_mut().zip(AXES) {
                if b.has(a) {
                    *slot = value(b, a) != Some(0.0);
                }
            }
        }
        // G92 with S and no axis is a spindle limit on some controls.
        let shift = codes().find(|c| *c == g(923) || (*c == g(920) && has_axis(b)));
        self.shift = shift.or(self.shift);
    }

    /// Takes a G10 with axis words. Its L says what it writes: L1 and L10 to L13 are tool values
    /// (Haas operator's manual p. 367, LinuxCNC p. 941 to 944, FANUC 0i-F p. 199).
    fn write(&mut self, b: &Block) {
        let l = value(b, 'L');
        if [1.0, 10.0, 11.0, 12.0, 13.0].iter().any(|t| l == Some(*t)) {
            return;
        }
        self.written |= match value(b, 'P') {
            Some(p) if l == Some(2.0) && (1.0..=9.0).contains(&p) && p.fract() == 0.0 => {
                1 << (p as i64)
            }
            _ => ANY,
        };
    }

    /// After a restore of the modes: the work offset of `then` is active again. What the program
    /// wrote or shifted since stays.
    pub fn select_again(&mut self, then: &Self) {
        self.now = then.now;
    }

    /// After a line that can do anything. In a program that never leaves the coordinates of the
    /// job they stay: otherwise nothing after a subprogram call would be checked.
    pub fn forget(&mut self) {
        self.doubt |= self.leaves;
    }

    /// Applies a line of parameter assignments (squeezed text).
    pub fn assign(&mut self, text: &str) {
        self.doubt |= writes_offset(text);
    }

    /// The state after lines that may or may not have run.
    pub fn merge(mut self, ran: Self) -> Self {
        self.doubt |= self != ran;
        self
    }

    /// Why the travel limits do not apply here, if so.
    pub fn reason(&self) -> Option<String> {
        const NOT: &str = "travel limits not applied";
        if let Some(c) = self.shift {
            let code = fmt_num(c.1);
            return Some(format!("{NOT}: G{code} has shifted the coordinates"));
        }
        if self.local.contains(&true) {
            return Some(format!("{NOT}: G52 has shifted the coordinates"));
        }
        if self.home != self.now || self.now.is_some_and(|(c, p)| takes_p(c) && p.is_none()) {
            let code = self.now.map_or(String::new(), |(c, _)| fmt_num(c));
            return Some(format!(
                "{NOT}: G{code} is not known to be the work offset that they belong to"
            ));
        }
        let home = self.home.and_then(number).map_or(u16::MAX, |n| 1 << n);
        if self.written & (home | ANY) != 0 {
            return Some(format!("{NOT}: G10 has written the work offset"));
        }
        self.doubt.then(|| {
            format!("{NOT}: a line that is not evaluated may have changed the coordinates")
        })
    }
}

/// The offsets that always need a P word.
fn takes_p(code: i64) -> bool {
    matches!(code, 541 | 1540)
}
