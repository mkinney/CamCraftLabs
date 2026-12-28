//! How many O-word calls stand inside each other: a call that is deeper than the control takes. Only
//! calls that surely run count. LinuxCNC Documentation 2.9.7, p. 990, and Tormach Programming 1100MX,
//! p. 26; our own code (CamCraftLabs#663).

use std::collections::{HashMap, HashSet};

use camcraft_nclint::token::Block;

use crate::blocks::ends;
use crate::flow::{o_key, squeeze};
use crate::o_words::{OFault, OForm, OKey, Place, Word};

/// The largest `depth` that a rule can have. The walk calls itself one time for each call inside
/// another one, so this is also the bound of its stack.
const MAX_DEPTH: usize = 100;

/// Refuses a rule with a depth that the walk does not support, and one for calls that are too deep
/// with no depth.
pub(crate) fn check_form(form: &OForm) -> Result<(), String> {
    match form.depth {
        Some(n) if !(1..=MAX_DEPTH).contains(&n) => Err(format!(
            "o-words: depth {n} is not in the range 1 to {MAX_DEPTH}"
        )),
        None if form.fault == OFault::TooDeep => Err("o-words: too_deep needs a depth".into()),
        _ => Ok(()),
    }
}

/// One step of a body that surely runs, when the steps above it came back.
enum Step<'a> {
    /// The line of a call, and its label.
    Call(usize, &'a str),
    /// The program ends here, or may end.
    End,
}

/// The steps of the main program or of one subroutine.
#[derive(Default)]
struct Body<'a> {
    steps: Vec<Step<'a>>,
    /// The branches and loops that are open: a call in one of them may not run.
    open: Vec<(&'a str, OKey)>,
    /// A line above may have left the body: nothing below it is certain.
    left: bool,
}

impl<'a> Body<'a> {
    fn word(&mut self, line: usize, label: &'a str, key: OKey) {
        match key {
            OKey::Call if self.open.is_empty() && !self.left => {
                self.steps.push(Step::Call(line, label));
            }
            OKey::Return => self.left = true,
            OKey::While if self.open.last() == Some(&(label, OKey::Do)) => drop(self.open.pop()),
            OKey::If | OKey::Do | OKey::While | OKey::Repeat => self.open.push((label, key)),
            OKey::EndIf | OKey::EndWhile | OKey::EndRepeat => drop(self.open.pop()),
            _ => {}
        }
    }

    fn end(&mut self) {
        if !self.left {
            self.steps.push(Step::End);
        }
        self.left = true;
    }
}

/// The bodies of a file. A label with two definitions has none: which one runs is not certain.
#[derive(Default)]
struct Bodies<'a> {
    main: Body<'a>,
    subs: HashMap<&'a str, Option<Body<'a>>>,
}

/// The lines that end the program, or may end it. An O-word is not one.
fn end_lines(blocks: &[Block]) -> Vec<usize> {
    let is_end = |b: &&Block| {
        // Most lines have no M: do not read those.
        if !b.text.contains(['M', 'm']) {
            return false;
        }
        let text = squeeze(&b.text);
        let o_word = text.strip_prefix('O').and_then(o_key);
        o_word.is_none_or(|(_, key)| key.len() < 2) && ends(&text).is_some()
    };
    blocks.iter().filter(is_end).map(|b| b.line).collect()
}

/// `None` when a subroutine is defined inside another one.
fn bodies<'a>(words: &'a [Word], ends: &[usize]) -> Option<Bodies<'a>> {
    let mut all = Bodies::default();
    let mut sub: Option<(&'a str, Body<'a>)> = None;
    let mut ends = ends.iter().peekable();
    for (line, label, key, _) in words.iter().filter(|w| w.3 != Place::BelowPercent) {
        while ends.next_if(|end| *end < line).is_some() {
            sub.as_mut().map_or(&mut all.main, |(_, body)| body).end();
        }
        match key {
            OKey::Sub if sub.is_some() => return None,
            OKey::Sub => sub = Some((label, Body::default())),
            OKey::EndSub => {
                if let Some((label, body)) = sub.take() {
                    all.subs
                        .entry(label)
                        .and_modify(|twice| *twice = None)
                        .or_insert(Some(body));
                }
            }
            _ => {
                let body = sub.as_mut().map_or(&mut all.main, |(_, body)| body);
                body.word(*line, label, *key);
            }
        }
    }
    Some(all)
}

/// How the walk of a body ends.
enum Way {
    Back,
    /// The program ends in it, or may end.
    Ends,
    /// The line and the label of the call that is too deep.
    TooDeep(usize, String),
}

struct Walk<'a> {
    subs: &'a HashMap<&'a str, Option<Body<'a>>>,
    limit: usize,
    /// The subroutines that came back, each with its depth: a second walk would be the same.
    seen: HashSet<(&'a str, usize)>,
}

impl<'a> Walk<'a> {
    /// Walks a body that has `depth` calls around it. It goes at most `limit` bodies down,
    /// and `check_form` keeps `limit` at or below [`MAX_DEPTH`].
    fn body(&mut self, body: &'a Body<'a>, depth: usize) -> Way {
        for step in &body.steps {
            let Step::Call(line, label) = step else {
                return Way::Ends;
            };
            let depth = depth + 1;
            if depth >= self.limit {
                return Way::TooDeep(*line, (*label).to_string());
            }
            // A subroutine in a file of its own is not read: it is taken to come back.
            let Some(Some(next)) = self.subs.get(label) else {
                continue;
            };
            if !self.seen.insert((*label, depth)) {
                continue;
            }
            match self.body(next, depth) {
                Way::Back => {}
                stop => return stop,
            }
        }
        Way::Back
    }
}

/// The first call that the control comes to with `limit` calls inside each other, itself counted:
/// its line and the message.
pub(crate) fn too_deep(blocks: &[Block], words: &[Word], limit: usize) -> Option<(usize, String)> {
    let all = bodies(words, &end_lines(blocks))?;
    let mut walk = Walk {
        subs: &all.subs,
        limit,
        seen: HashSet::new(),
    };
    match walk.body(&all.main, 0) {
        Way::TooDeep(line, label) => Some((
            line,
            format!("o{label} call: {limit} calls inside each other"),
        )),
        _ => None,
    }
}
