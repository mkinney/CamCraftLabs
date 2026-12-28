//! The structure of O-word subroutines, branches and loops: each end and each `else` has its start,
//! each start has its end, and a label names one block. Structure from the cited facts of each
//! control; our own code (CamCraftLabs#663).

use std::collections::{HashMap, HashSet};

use camcraft_nclint::token::Block;
use serde::{Deserialize, Serialize};

use crate::binding::Rule;
use crate::blocks::{Ends, ends};
use crate::flow::{o_key, squeeze};
use crate::run::Ctx;

/// The keyword of an O-word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OKey {
    Sub,
    EndSub,
    Return,
    Call,
    If,
    ElseIf,
    Else,
    EndIf,
    Do,
    While,
    EndWhile,
    Repeat,
    EndRepeat,
    Break,
    Continue,
}

const KEYS: [(OKey, &str); 15] = [
    (OKey::Sub, "sub"),
    (OKey::EndSub, "endsub"),
    (OKey::Return, "return"),
    (OKey::Call, "call"),
    (OKey::If, "if"),
    (OKey::ElseIf, "elseif"),
    (OKey::Else, "else"),
    (OKey::EndIf, "endif"),
    (OKey::Do, "do"),
    (OKey::While, "while"),
    (OKey::EndWhile, "endwhile"),
    (OKey::Repeat, "repeat"),
    (OKey::EndRepeat, "endrepeat"),
    (OKey::Break, "break"),
    (OKey::Continue, "continue"),
];

impl OKey {
    fn name(self) -> &'static str {
        KEYS.iter().find(|(k, _)| *k == self).map_or("", |(_, n)| n)
    }

    /// What closes a block that this keyword opens.
    fn end(self) -> &'static str {
        match self {
            Self::Sub => "endsub",
            Self::If => "endif",
            Self::Do => "while",
            Self::While => "endwhile",
            _ => "endrepeat",
        }
    }
}

/// What is wrong with an O-word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OFault {
    /// An `endsub` or `return` that is in no subroutine definition.
    OutsideSub,
    /// No open block has the label: an `else`, an end, a `break` or a `continue`.
    NoMatch,
    /// A `break` or `continue` with the label of an open `if`.
    InBranch,
    /// A branch or loop with the label of an earlier one of the same subroutine or main program.
    UsedLabel,
    /// Any other block with the label of an earlier block of the file.
    ReusedLabel,
    /// A block with no end.
    NotClosed,
    /// A call above the definition of its subroutine, and the control comes to that definition.
    CallFirst,
    /// A call of a subroutine that is defined below the M2 or M30 of the main program.
    CallBelowEnd,
    /// A call with `depth` calls inside each other, itself counted.
    TooDeep,
}

/// The fault that a rule reports, and the keywords for which it does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OForm {
    pub fault: OFault,
    pub keywords: Vec<OKey>,
    /// For `too_deep`, which needs it: the number of calls inside each other that the control
    /// refuses, from 1 to 100. The check of a program refuses a binding with any other number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<usize>,
}

/// Where a line stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// In the program: the control comes to it.
    Program,
    /// Below the M2 or M30 of the main program: only a call can lead there.
    BelowEnd,
    /// Below the second `%` line, where the file ends for the control.
    BelowPercent,
}

/// An O-word with a keyword: its line, its label, its keyword and its place.
pub(crate) type Word = (usize, String, OKey, Place);

/// One fault, with its line and its keyword.
#[derive(Debug, PartialEq)]
struct Hit(usize, OFault, OKey, String);

/// A block that is open: its label, its keyword and its line.
struct Open<'a>(&'a str, OKey, usize);

/// More open blocks than any program has. The rest of such a file is not read, so that each step
/// stays short.
const MAX_OPEN: usize = 1000;

/// Each O-word with a keyword, and the line from which they are not read, if there is one: the first
/// one below a line that may end the program. Or the line of a label that comes from an expression,
/// or of a keyword that is not known: the structure is not certain then. Below the end of the
/// program such a line is only text.
pub(crate) fn read(blocks: &[Block]) -> Result<(Vec<Word>, Option<usize>), usize> {
    let mut out: Vec<Word> = Vec::new();
    // Whether the last `do` or `while` of a label is a `do`: the next `while` closes it.
    let mut is_do: HashMap<String, bool> = HashMap::new();
    let mut depth = 0usize;
    let (mut seen, mut place) = (false, Place::Program);
    let mut may_end = false;
    for b in blocks {
        if b.is_percent {
            if seen {
                place = Place::BelowPercent;
            }
            seen = true;
            continue;
        }
        seen |= b.is_macro || !b.words.is_empty();
        let text = squeeze(&b.text);
        let word = text.strip_prefix('O').filter(|_| b.is_macro);
        // One letter is an address: a program number with other words.
        let word = word.and_then(o_key).filter(|(_, key)| key.len() > 1);
        let Some((label, key)) = word else {
            if depth == 0 && place == Place::Program {
                match ends(&text) {
                    Some(Ends::Yes) => place = Place::BelowEnd,
                    Some(Ends::Maybe) => may_end = true,
                    None => {}
                }
            }
            continue;
        };
        if may_end && place == Place::Program {
            return Ok((out, Some(b.line)));
        }
        let Some((key, _)) = KEYS.iter().find(|(_, n)| key.eq_ignore_ascii_case(n)) else {
            if place == Place::Program {
                return Err(b.line);
            }
            continue;
        };
        if label.starts_with(['[', '#']) {
            if *key == OKey::Call || place != Place::Program {
                continue;
            }
            return Err(b.line);
        }
        let number = label.bytes().all(|c| c.is_ascii_digit());
        let label = match label.trim_start_matches('0') {
            "" if number => "0".to_string(),
            short if number => short.to_string(),
            _ => label.to_ascii_lowercase(),
        };
        let of_do = matches!(key, OKey::Do | OKey::While)
            && is_do.insert(label.clone(), *key == OKey::Do) == Some(true);
        match key {
            OKey::Sub | OKey::If | OKey::Do | OKey::Repeat => depth += 1,
            OKey::While if !of_do => depth += 1,
            OKey::While | OKey::EndSub | OKey::EndIf | OKey::EndWhile | OKey::EndRepeat => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
        out.push((b.line, label, *key, place));
    }
    Ok((out, None))
}

/// The index of the open block with this label, inside the subroutine that is being defined.
fn find(open: &[Open<'_>], label: &str, keys: &[OKey]) -> Option<usize> {
    let from = open
        .iter()
        .rposition(|o| o.1 == OKey::Sub)
        .map_or(0, |i| i + 1);
    open.iter()
        .rposition(|o| o.0 == label && keys.contains(&o.1))
        .filter(|i| *i >= from)
}

/// The faults, and the line from which the structure is not read, if there is one.
fn faults(words: &[Word]) -> (Vec<Hit>, Option<usize>) {
    let mut hits = calls(words);
    let mut stop = None;
    let mut open: Vec<Open<'_>> = Vec::new();
    // The line of the first block of each label, in the file and in each scope.
    let mut used: HashMap<&str, usize> = HashMap::new();
    let mut in_scope: HashMap<(usize, &str), usize> = HashMap::new();
    for (line, label, key, _) in words.iter().filter(|w| w.3 == Place::Program) {
        if open.len() >= MAX_OPEN {
            stop = Some(*line);
            break;
        }
        let (line, key, label) = (*line, *key, label.as_str());
        let at = |keys: &[OKey]| find(&open, label, keys);
        let name = key.name();
        let mut no_match = |what: &str| {
            let msg = format!("o{label} {name}: no open {what} has this label");
            hits.push(Hit(line, OFault::NoMatch, key, msg));
        };
        match key {
            OKey::Call => {}
            OKey::Return | OKey::EndSub => {
                let Some(last) = open.iter().rposition(|o| o.1 == OKey::Sub) else {
                    let msg = format!("o{label} {name}: not in a subroutine definition");
                    hits.push(Hit(line, OFault::OutsideSub, key, msg));
                    continue;
                };
                if key == OKey::EndSub {
                    // Its own subroutine, or with another label the one that is being defined.
                    let own = open.iter().rposition(|o| o.0 == label && o.1 == OKey::Sub);
                    let rest = open.split_off(own.unwrap_or(last));
                    let ended = usize::from(own.is_some());
                    hits.extend(rest.iter().skip(ended).map(not_closed));
                }
            }
            OKey::ElseIf | OKey::Else if at(&[OKey::If]).is_none() => no_match("if"),
            OKey::Break | OKey::Continue => {
                if at(&[OKey::While, OKey::Do]).is_some() {
                    continue;
                }
                if at(&[OKey::If]).is_none() {
                    no_match("while or do");
                    continue;
                }
                // A page of Tormach allows a break here: a fault of its own.
                let msg =
                    format!("o{label} {name}: this is the label of an if, not of a while or do");
                hits.push(Hit(line, OFault::InBranch, key, msg));
            }
            OKey::EndIf | OKey::EndWhile | OKey::EndRepeat => {
                let start = match key {
                    OKey::EndIf => OKey::If,
                    OKey::EndWhile => OKey::While,
                    _ => OKey::Repeat,
                };
                match at(&[start]) {
                    Some(i) => drop(open.remove(i)),
                    None => no_match(start.name()),
                }
            }
            OKey::ElseIf | OKey::Else => {}
            OKey::Sub | OKey::If | OKey::Do | OKey::While | OKey::Repeat => {
                if key == OKey::While
                    && let Some(i) = at(&[OKey::Do])
                {
                    open.remove(i);
                    continue;
                }
                let scope = open.iter().rfind(|o| o.1 == OKey::Sub).map_or(0, |o| o.2);
                let alarm = matches!(key, OKey::If | OKey::While | OKey::Repeat);
                let same = in_scope.get(&(scope, label)).filter(|_| alarm);
                if let Some(first) = same.or(used.get(label)) {
                    let fault = match same {
                        Some(_) => OFault::UsedLabel,
                        None => OFault::ReusedLabel,
                    };
                    let msg = format!("o{label} {name}: line {first} has a block with this label");
                    hits.push(Hit(line, fault, key, msg));
                }
                used.entry(label).or_insert(line);
                if key != OKey::Sub {
                    in_scope.entry((scope, label)).or_insert(line);
                }
                open.push(Open(label, key, line));
            }
        }
    }
    hits.extend(open.iter().map(not_closed));
    (hits, stop)
}

fn not_closed(o: &Open<'_>) -> Hit {
    let Open(label, key, line) = o;
    let (name, end) = (key.name(), key.end());
    let msg = format!("o{label} {name}: no o{label} {end} closes it");
    Hit(*line, OFault::NotClosed, *key, msg)
}

/// The first call of each subroutine that the main program calls above its definition.
fn calls(words: &[Word]) -> Vec<Hit> {
    let mut defined: HashSet<&str> = HashSet::new();
    let mut waits: HashMap<&str, usize> = HashMap::new();
    let mut hits = Vec::new();
    let mut in_sub = false;
    for (line, label, key, place) in words {
        match key {
            OKey::Sub => {
                in_sub = true;
                defined.insert(label);
                if let Some(call) = waits.remove(label.as_str()) {
                    let (fault, below) = match place {
                        Place::BelowEnd => (OFault::CallBelowEnd, "below the end of the program"),
                        _ => (OFault::CallFirst, "below"),
                    };
                    let msg =
                        format!("o{label} call: the subroutine is defined {below}, on line {line}");
                    hits.push(Hit(call, fault, OKey::Call, msg));
                }
            }
            OKey::EndSub => in_sub = false,
            // A call in a definition runs later, when the subroutine is called.
            OKey::Call
                if !in_sub && *place == Place::Program && !defined.contains(label.as_str()) =>
            {
                waits.entry(label).or_insert(*line);
            }
            _ => {}
        }
    }
    hits
}

/// Checks the O-words of a program. A fault with no rule of the control is not reported.
pub(crate) fn check(cx: &mut Ctx<'_>, blocks: &[Block]) {
    if !cx.rules().any(|(r, _)| matches!(r, Rule::OWords { .. })) {
        return;
    }
    let (hits, stop) = match read(blocks) {
        Ok((words, end)) => {
            let (mut hits, stop) = faults(&words);
            let depth = cx.rules().find_map(|(r, _)| match r {
                Rule::OWords { form, .. } => form.depth,
                _ => None,
            });
            let deep = depth.and_then(|n| crate::call_depth::too_deep(blocks, &words, n));
            hits.extend(deep.map(|(line, msg)| Hit(line, OFault::TooDeep, OKey::Call, msg)));
            (hits, stop.or(end))
        }
        Err(line) => (Vec::new(), Some(line)),
    };
    if let Some(line) = stop {
        let why = "O-word structure not checked: this line cannot be followed";
        cx.report.skip(line, why);
    }
    for Hit(line, what, key, msg) in hits {
        let rule = cx.rules().find_map(|(r, _)| match r {
            Rule::OWords { form, .. } if form.fault == what && form.keywords.contains(&key) => {
                Some(r)
            }
            _ => None,
        });
        if let Some(r) = rule {
            cx.emit(r, "o-words", line, msg);
        }
    }
}
