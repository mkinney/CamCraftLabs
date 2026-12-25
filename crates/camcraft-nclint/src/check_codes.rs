//! The codes that each check of the rule data model names, and how a finding shows its code and
//! its measured value. Our own design (CamCraftLabs#440).

use crate::rules::{Check, When};
use crate::token::{Block, Code};

impl Check {
    /// Every list of codes in the check; each code must parse.
    pub(crate) fn code_lists(&self) -> Vec<&Vec<String>> {
        match self {
            Check::RequiresWord {
                triggers,
                superseded_by,
                ..
            } => vec![triggers, superseded_by],
            Check::WordsTogether { triggers, .. } => vec![triggers],
            Check::ForbiddenWhile { codes, .. }
            | Check::AllowedCodes { codes, .. }
            | Check::OnlyGCode { codes }
            | Check::ProgramEnd { codes, .. } => vec![codes],
            Check::AxisAfterCancel { exempt: list } | Check::CycleReturnR { cycles: list } => {
                vec![list]
            }
            Check::SameGroup { groups } => groups.iter().collect(),
            _ => Vec::new(),
        }
    }

    /// The codes that the check compares with the active motion mode: the modal state must
    /// follow each one, or the check never fires on it.
    pub(crate) fn motion_codes(&self) -> &[String] {
        match self {
            Check::RequiresWord {
                triggers,
                when: When::Motion | When::Arc,
                ..
            }
            | Check::WordsTogether {
                triggers,
                when: When::Motion | When::Arc,
                ..
            } => triggers,
            Check::CycleReturnR { cycles } => cycles,
            _ => &[],
        }
    }
}

/// The measured value and the limit of a check that compares a number.
pub(crate) fn measure(check: &Check, block: &Block) -> Option<(String, String)> {
    match check {
        Check::WordRange { word, min, max, .. } => {
            let w = block.word(*word)?;
            Some((w.raw.clone(), format!("{min}..{max}")))
        }
        Check::MaxPerBlock { letter, max } => {
            let n = block.words.iter().filter(|w| w.letter == *letter).count();
            Some((format!("{n} {letter} words"), format!("at most {max}")))
        }
        Check::ParamRange {
            letter,
            param,
            min,
            max,
        } => {
            let w = block
                .words
                .iter()
                .find(|w| w.letter == *letter && w.param == Some(*param))?;
            Some((w.raw.clone(), format!("{min}..{max}")))
        }
        _ => None,
    }
}

pub(crate) fn show(c: Code) -> String {
    if c.1 % 10 == 0 {
        format!("{}{:02}", c.0, c.1 / 10)
    } else {
        format!("{}{:02}.{}", c.0, c.1 / 10, c.1 % 10)
    }
}
