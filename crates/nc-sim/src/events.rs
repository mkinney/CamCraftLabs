//! What the interpreter records for the cycle time besides the moves: the path mode
//! (G61, G61.1, G64 with its tolerance), dwells, tool changes and spindle starts.
//! Provenance: NIST RS274NGC (public) for the order of execution; the units and
//! defaults come from the facts (`MotionFacts`), never from the code.

use nc_lint::token::Block;

use crate::execute::num;
use crate::interp::Sim;
use crate::issue::{Blend, EventKind};
use crate::rules::Code;

impl Sim<'_> {
    /// G61, G61.1 or G64 (`code` is 610, 611 or 640) in block `b`.
    pub(crate) fn set_path_mode(&mut self, b: &Block, code: i64) {
        let facts = &self.rules.motion;
        let name = crate::interp::code_name(('G', code));
        self.st.blend = if code != 640 {
            match facts.exact.get(&('G', code)) {
                Some(c) => Blend::Exact(c.clone()),
                None => Blend::Unknown(format!("{name}: no fact says how it runs corners")),
            }
        } else {
            self.g64(b)
        };
    }

    fn g64(&self, b: &Block) -> Blend {
        let facts = &self.rules.motion;
        let Some(blend) = &facts.blend else {
            return Blend::Unknown("G64: no fact describes it as path blending".to_string());
        };
        let mut cites = vec![blend.clone()];
        let p = match num(b, 'P') {
            Some(p) if p > 0.0 => p,
            Some(p) => {
                return Blend::Unknown(format!(
                    "G64 P{p}: the facts do not say what a tolerance of zero or less does"
                ));
            }
            None => match &facts.blend_default_p {
                Some((p, c)) => {
                    cites.push(c.clone());
                    *p
                }
                None => {
                    return Blend::Unknown(
                        "G64 without P: the facts do not give its default tolerance".to_string(),
                    );
                }
            },
        };
        let Some(inch) = &facts.blend_p_inch else {
            return Blend::Unknown("G64 P: the facts do not give its unit".to_string());
        };
        cites.push(inch.clone());
        // The fact makes P inch in G20 and G21 alike; the model works in machine units.
        let k = self.machine.to_program(true);
        Blend::Tolerance {
            value: p / k,
            cites,
        }
    }

    /// A dwell of `p` (the P word) by `code`, in seconds when a fact says so.
    pub(crate) fn dwell_event(&mut self, line: usize, code: Code, p: f64) {
        if p == 0.0 {
            return; // no dwell, whatever the unit
        }
        let name = crate::interp::code_name(code);
        // G4 with a negative P is refused before this; a canned cycle's P is not, and no
        // fact says what its control does with it, so its time is not simulated.
        let kind = match self.rules.motion.dwell_seconds.get(&code) {
            _ if p < 0.0 => Err(format!(
                "{name} P{p}: a negative dwell, and no fact says how the control runs it"
            )),
            Some(c) => Ok((p, c.clone())),
            None => Err(format!("{name} P{p}: no fact gives the unit of the dwell")),
        };
        self.event(line, EventKind::Dwell(kind));
    }

    /// Records a spindle start when M3/M4 starts the spindle or turns it the other way.
    pub(crate) fn spindle_event(&mut self, b: &Block, was: i64) {
        let now = self.st.spindle;
        if matches!(now, 30 | 40) && now != was {
            self.event(b.line, EventKind::SpindleStart);
        }
    }
}
