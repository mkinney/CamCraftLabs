//! How many M codes one block may hold. Each rule cites its control's fact; the block format is that of
//! RS-274/NGC (NIST IR 6556, section 3.3). Our own code (CamCraftLabs#663).

use camcraft_nclint::token::Block;
use serde::{Deserialize, Serialize};

use crate::binding::Rule;
use crate::run::{Ctx, fmt_num};
use crate::state::g;

/// The most M codes that a control takes in one block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MWordLimit {
    pub max: u32,
    /// A setting of the machine raises the limit to this. The program does not show the setting, so
    /// a block with more than `max` M codes is a finding, and its message names both numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_with_setting: Option<u32>,
}

impl MWordLimit {
    /// What is wrong with a block that holds these M codes, if anything.
    fn fault(self, names: &[String]) -> Option<String> {
        let n = names.len();
        let over = |max: u32| usize::try_from(max).is_ok_and(|max| n > max);
        if !over(self.max) {
            return None;
        }
        let takes = match self.max_with_setting {
            Some(more) if over(more) => format!("at most {more}"),
            Some(more) => format!("{}, or {more} when a parameter is set", self.max),
            None => format!("at most {}", self.max),
        };
        Some(format!(
            "{} in one block: {n} M codes, the control takes {takes}",
            names.join(", ")
        ))
    }
}

/// Checks the number of M codes in one block. In a macro call (G65, G66) the words are arguments of
/// the called program, so its block is not counted; the walk lists it.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    if b.has_code(g(650)) || b.has_code(g(660)) {
        return;
    }
    let names: Vec<String> = b.codes('M').map(|c| format!("M{}", fmt_num(c.1))).collect();
    let hits: Vec<(&Rule, String)> = cx
        .rules()
        .filter_map(|(r, _)| match r {
            Rule::MWords { limit, .. } => Some((r, limit.fault(&names)?)),
            _ => None,
        })
        .collect();
    for (r, msg) in hits {
        cx.emit(r, "m-words", b.line, msg);
    }
}
