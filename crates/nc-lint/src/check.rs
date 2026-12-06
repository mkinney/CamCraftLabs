//! Lint engine: applies the rules of a [`RuleSet`] to a program, block by
//! block, with the modal state of RS-274 / ISO 6983 mill controls.

use crate::advice::Advice;
use crate::rules::{Check, Rule, RuleSet, Scope, Severity, State, When, codes};
use crate::state::{Modal, MoveKind, is_cycle, letter_index, moves_axis};
use crate::token::{Block, Code, FormatIssue, tokenize};

/// One finding.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub line: usize,
    pub rule: String,
    pub severity: Severity,
    pub message: String,
    /// `doc p.N`
    pub source: String,
    /// The manual document of the rule's fact, and its page.
    pub doc: String,
    pub page: u32,
    /// The rule's fact, in our own words.
    pub fact: String,
    /// The block as written.
    pub block: String,
    /// Measured value and the limit, when the check measures one.
    pub measured: Option<(String, String)>,
    /// The rule's guidance for the user.
    pub advice: Advice,
}

/// Lints a program's text with a rule set.
pub fn lint(text: &str, set: &RuleSet) -> Vec<Finding> {
    let mut modal = Modal::default();
    let mut out = Vec::new();
    for block in tokenize(text) {
        if block.is_percent {
            continue;
        }
        for rule in &set.rules {
            if let Check::WordFormat {} = rule.check {
                for (issue, raw) in &block.format_issues {
                    let what = match issue {
                        FormatIssue::NoNumber => "address letter with no number",
                        FormatIssue::TwoDecimalPoints => "more than one decimal point",
                        FormatIssue::NoAddress => "number with no address letter",
                    };
                    push(&mut out, rule, &block, format!("{what}: `{raw}`"));
                }
            }
        }
        if block.is_macro {
            continue;
        }
        for rule in &set.rules {
            if let Check::ForbiddenWhile { codes: c, state } = &rule.check
                && let Some(code) = forbidden_now(&block, &modal, &codes(c), *state)
            {
                let msg = format!("{} while {}", show(code), state_name(*state));
                push(&mut out, rule, &block, msg);
            }
        }
        let step = modal.apply(&block);
        for rule in &set.rules {
            if let Some(msg) = check_after(rule, &block, &modal, step.as_ref()) {
                push(&mut out, rule, &block, msg);
            }
        }
    }
    out
}

fn push(out: &mut Vec<Finding>, rule: &Rule, block: &Block, message: String) {
    out.push(Finding {
        line: block.line,
        rule: rule.id.clone(),
        severity: rule.severity,
        message,
        source: format!("{} p.{}", rule.source.doc, rule.source.page),
        doc: rule.source.doc.clone(),
        page: rule.source.page,
        fact: rule.fact.clone(),
        block: block.text.clone(),
        measured: measure(&rule.check, block),
        advice: rule.advice.clone(),
    });
}

/// The measured value and the limit of a check that compares a number.
fn measure(check: &Check, block: &Block) -> Option<(String, String)> {
    match check {
        Check::WordRange { word, min, max, .. } => {
            let w = block.word(*word)?;
            Some((w.raw.clone(), format!("{min}..{max}")))
        }
        Check::MaxPerBlock { letter, max } => {
            let n = block.words.iter().filter(|w| w.letter == *letter).count();
            Some((format!("{n} {letter} words"), format!("at most {max}")))
        }
        _ => None,
    }
}

fn show(c: Code) -> String {
    if c.1 % 10 == 0 {
        format!("{}{:02}", c.0, c.1 / 10)
    } else {
        format!("{}{:02}.{}", c.0, c.1 / 10, c.1 % 10)
    }
}

fn state_name(s: State) -> &'static str {
    match s {
        State::CannedCycle => "a canned cycle is active",
        State::CutterComp => "cutter compensation is active",
        State::ArcMotion => "in arc mode (G02/G03)",
    }
}

/// A code of `list` that is commanded in a forbidden state (state before the block).
fn forbidden_now(block: &Block, modal: &Modal, list: &[Code], state: State) -> Option<Code> {
    let active = match state {
        State::CannedCycle => modal.motion.is_some_and(is_cycle) && !block.has_code(('G', 800)),
        State::CutterComp => modal.comp && !block.has_code(('G', 400)),
        State::ArcMotion => matches!(modal.effective_motion(block), Some(('G', 20 | 30))),
    };
    if !active {
        return None;
    }
    list.iter().copied().find(|c| block.has_code(*c))
}

/// The trigger applies to this block.
fn triggered(block: &Block, modal: &Modal, triggers: &[Code], when: When) -> Option<Code> {
    match when {
        When::InBlock => triggers.iter().copied().find(|c| block.has_code(*c)),
        When::Motion => {
            let m = modal.motion?;
            (triggers.contains(&m) && moves_axis(block)).then_some(m)
        }
    }
}

fn check_after(
    rule: &Rule,
    block: &Block,
    modal: &Modal,
    step: Option<&crate::state::Step>,
) -> Option<String> {
    match &rule.check {
        Check::DecimalPoint { words } => {
            let bad: Vec<&str> = block
                .words
                .iter()
                .filter(|w| words.contains(&w.letter) && !w.has_decimal)
                .filter(|w| w.value.is_some_and(|v| v != 0.0))
                .map(|w| w.raw.as_str())
                .collect();
            (!bad.is_empty()).then(|| format!("no decimal point: {}", bad.join(" ")))
        }
        Check::RequiresWord {
            triggers,
            when,
            any_of,
            scope,
            nonzero,
        } => {
            let code = triggered(block, modal, &codes(triggers), *when)?;
            let value = |l: char| match scope {
                Scope::Block => block.word(l).and_then(|w| w.value),
                Scope::Modal => letter_index(l).and_then(|i| modal.seen[i]),
            };
            let ok = any_of
                .iter()
                .any(|&l| value(l).is_some_and(|v| !*nonzero || v != 0.0));
            let words = any_of
                .iter()
                .map(char::to_string)
                .collect::<Vec<_>>()
                .join("/");
            let place = match scope {
                Scope::Block => "in the block",
                Scope::Modal => "in this or an earlier block",
            };
            let nz = if *nonzero { "non-zero " } else { "" };
            (!ok).then(|| format!("{} without a {nz}{words} word {place}", show(code)))
        }
        Check::WordsTogether {
            triggers,
            when,
            first,
            second,
        } => {
            let code = triggered(block, modal, &codes(triggers), *when)?;
            let a = first.iter().find(|&&l| block.has(l))?;
            let b = second.iter().find(|&&l| block.has(l))?;
            Some(format!("{} with both {a} and {b}", show(code)))
        }
        Check::WordRange {
            word,
            min,
            max,
            integer,
        } => {
            let w = block.word(*word)?;
            let v = w.value?;
            let bad = v < *min || v > *max || (*integer && (w.has_decimal || v.fract() != 0.0));
            bad.then(|| format!("`{}` outside {min}..{max}", w.raw))
        }
        Check::MaxPerBlock { letter, max } => {
            let n = block.words.iter().filter(|w| w.letter == *letter).count();
            (n > *max).then(|| format!("{n} {letter} words in one block (at most {max})"))
        }
        Check::SameGroup { groups } => groups.iter().find_map(|g| {
            let g = codes(g);
            let hits: Vec<String> = block
                .codes('G')
                .filter(|c| g.contains(c))
                .map(show)
                .collect();
            (hits.len() > 1).then(|| format!("one modal group twice: {}", hits.join(" ")))
        }),
        Check::AllowedCodes { letters, codes: c } => {
            let allowed = codes(c);
            let bad: Vec<String> = block
                .words
                .iter()
                .filter(|w| letters.contains(&w.letter))
                .filter_map(|w| w.code())
                .filter(|code| !allowed.contains(code))
                .map(show)
                .collect();
            (!bad.is_empty())
                .then(|| format!("code not supported by this control: {}", bad.join(" ")))
        }
        Check::FullCircleR {} => {
            let s = step?;
            if !matches!(s.kind, MoveKind::Arc { .. }) || s.radius.is_none() {
                return None;
            }
            let (a, b) = s.plane_axes();
            let same = |i: usize| match (s.start[i], s.end[i]) {
                (Some(p), Some(q)) => (p - q).abs() < 1e-6,
                _ => false,
            };
            (same(a) && same(b)).then(|| "full circle programmed with R".to_string())
        }
        Check::ForbiddenWhile { .. } | Check::WordFormat {} => None,
    }
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
