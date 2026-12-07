//! Checks of a whole block before it runs: line limits, repeated words, codes the facts
//! refuse or do not cover, modal-group conflicts, required words. Provenance: the rules
//! come from ncfacts via `Rules`; the order of checks is our own.

use nc_lint::token::Block;

use crate::interp::{AXES, Flow, Sim, code_name};
use crate::rules::{Code, Need, Support};

impl Sim<'_> {
    pub(crate) fn check_block_limits(&mut self, b: &Block) -> Option<Flow> {
        if let Some((max, cite)) = self.rules.limits.line_chars.clone()
            && b.text.len() > max
        {
            return Some(self.refuse(
                b,
                "NS-LIMIT-LINE-CHARS",
                format!("line of {} characters", b.text.len()),
                format!("a line may hold at most {max} characters"),
                Some(cite),
            ));
        }
        if let Some((max, cite)) = self.rules.limits.m_words.clone() {
            let n = b.codes('M').count();
            if n > max {
                return Some(self.refuse(
                    b,
                    "NS-LIMIT-M-WORDS",
                    format!("{n} M words in one block"),
                    format!("a block may hold at most {max} M words"),
                    Some(cite),
                ));
            }
        }
        for l in AXES
            .iter()
            .chain(['F', 'S', 'T', 'P', 'Q', 'R', 'I', 'J', 'K', 'H', 'D', 'L'].iter())
        {
            if b.words.iter().filter(|w| w.letter == *l).count() > 1 {
                return Some(self.refuse(
                    b,
                    "NS-WORD-REPEAT",
                    format!("word {l} twice in one block"),
                    "a block holds at most one word for each letter other than G and M".to_string(),
                    None,
                ));
            }
        }
        None
    }

    pub(crate) fn check_support(&mut self, b: &Block, code: Code) -> Option<Flow> {
        let name = code_name(code);
        match self.rules.support_of(code).clone() {
            Support::Documented(_) => None,
            Support::Unsupported(c) => Some(self.refuse(
                b,
                "NS-CODE-UNSUPPORTED",
                format!("{name} is not supported by this control"),
                format!("the control manual lists {name} as not supported on a mill"),
                Some(c),
            )),
            Support::Conflict(y, n) => Some(self.not_sim(
                b,
                format!(
                    "{name}: facts disagree ({} p.{} says supported, {} p.{} says not)",
                    y.document, y.page, n.document, n.page
                ),
            )),
            Support::Unknown => Some(self.not_sim(b, format!("{name}: no ncfact for this code"))),
        }
    }

    pub(crate) fn check_groups(&mut self, b: &Block, codes: &[Code]) -> Option<Flow> {
        let mut seen: Vec<(char, u32, Code)> = Vec::new();
        for &c in codes {
            let Some((g, cite)) = self.rules.group.get(&c).cloned() else {
                continue;
            };
            // Group 0 holds the non-modal codes; the facts for it name no
            // rule against two of them in one block that we model.
            if g == 0 {
                continue;
            }
            if let Some(&(_, _, other)) = seen
                .iter()
                .find(|(l, gg, o)| *l == c.0 && *gg == g && *o != c)
            {
                return Some(self.refuse(
                    b,
                    "NS-GROUP-CONFLICT",
                    format!("{} and {} in one block", code_name(other), code_name(c)),
                    format!("both are in modal group {g}; a block may hold one code of a group"),
                    Some(cite),
                ));
            }
            seen.push((c.0, g, c));
        }
        None
    }

    pub(crate) fn check_needs(&mut self, b: &Block, codes: &[Code]) -> Option<Flow> {
        for &c in codes {
            // Cycles and G10 check their own words in `execute`.
            if c.0 != 'G' || !matches!(c.1, 40 | 530) {
                continue;
            }
            let needs = self.rules.needs.get(&c).cloned().unwrap_or_default();
            for (n, cite) in needs {
                let ok = match n {
                    Need::Letter(l) => b.has(l),
                    Need::AnyAxis => AXES.iter().any(|a| b.has(*a)),
                };
                if !ok {
                    return Some(self.refuse(
                        b,
                        "NS-WORD-MISSING",
                        format!("{} without its required word", code_name(c)),
                        format!("{} needs {}", code_name(c), need_text(&n)),
                        Some(cite),
                    ));
                }
            }
        }
        None
    }
}

fn need_text(n: &Need) -> String {
    match n {
        Need::Letter(l) => format!("a {l} word"),
        Need::AnyAxis => "at least one axis word".to_string(),
    }
}
