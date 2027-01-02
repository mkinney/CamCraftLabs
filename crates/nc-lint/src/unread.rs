//! What the lint engine does not check, as a result of its own: macro statements, an address
//! given twice, line ends whose reading is not known, and a program with no block. A macro
//! statement still changes the modal state: its G and M codes count, and a word with an
//! expression is given with an unknown value. Word and block format from RS-274/NGC (NIST IR
//! 6556, section 3.3) and ISO 6983; our own parser.

use crate::check::Finding;
use crate::state::{AXES, Modal, Plane, letter_index};
use crate::token::{Block, Code, FormatIssue, Word};

/// The value of a word that is given, but whose number is not known: a rule that asks for the
/// word is content, also when it asks for a positive one.
pub(crate) const GIVEN: f64 = f64::INFINITY;

/// A part of the program that the rules did not check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unchecked {
    /// 1-based line number in the file.
    pub line: usize,
    /// Why, for example `macro statement`.
    pub reason: String,
    /// The block as written.
    pub block: String,
}

/// The result of one lint run. It is clean only when both lists are empty.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LintReport {
    pub findings: Vec<Finding>,
    pub unchecked: Vec<Unchecked>,
}

/// The modes that a line may have changed in a way that is not known.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Unknown {
    pub plane: bool,
    pub comp: bool,
    pub distance: bool,
}

/// The first address, other than G and M, that the words have more than once (a parameter word
/// such as `Q200=` counts with its number).
pub fn repeated(words: &[Word]) -> Option<char> {
    let mut seen = words.iter().enumerate();
    seen.find_map(|(i, w)| {
        let again = |p: &Word| p.letter == w.letter && p.param == w.param;
        (!matches!(w.letter, 'G' | 'M') && words[..i].iter().any(again)).then_some(w.letter)
    })
}

/// Why a block that is no macro statement is not checked in full, if so: a word that cannot be
/// read, when no rule reports it, or an address given twice. The arguments of a macro call (G65,
/// G66) may repeat I, J and K, and `,R` and `,C` are addresses of their own beside R and C. Only
/// the code counts: a comment excuses nothing.
fn doubt(block: &Block, format_rule: bool) -> Option<String> {
    let bad = block.format_issues.iter().find(|i| !no_word(block, i));
    if let (false, Some((_, raw))) = (format_rule, bad) {
        return Some(format!("`{raw}` cannot be read as a word"));
    }
    let call = block.codes('G').any(|c| matches!(c.1, 650 | 660 | 661));
    let code: String = code_of(&block.text).into_iter().collect();
    let after_comma = |letter: char| {
        let parts = code.split(',').skip(1);
        parts.filter(|p| p.trim_start().starts_with(letter)).count()
    };
    let twice = |w: &&Word| {
        let same = |p: &&Word| p.letter == w.letter && p.param == w.param;
        let all = block.words.iter().filter(same).count();
        let own = match w.letter {
            'R' | 'C' => after_comma(w.letter),
            _ => 0,
        };
        let argument = call && matches!(w.letter, 'I'..='K');
        let two = own > 1 || all.saturating_sub(own) > 1;
        !matches!(w.letter, 'G' | 'M') && !argument && two
    };
    let letter = block.words.iter().find(twice)?.letter;
    Some(format!(
        "{letter} is given twice; which one the control takes is not known"
    ))
}

/// Text that is right without an address: the number of a block delete (`/2`), and a tape mark or
/// a program number (`%O1000`, `:1000`), also after a byte order mark.
fn no_word(block: &Block, (issue, raw): &(FormatIssue, String)) -> bool {
    let mark = raw.trim_start_matches('\u{feff}');
    let heading = mark.is_empty() || mark.starts_with(['%', ':']);
    let number = block.text.strip_prefix('/').map(str::trim_start);
    let digit = raw.len() == 1 && raw.starts_with(|c| matches!(c, '1'..='9'));
    let delete = digit && number.is_some_and(|n| n.starts_with(raw.as_str()));
    *issue == FormatIssue::NoAddress
        && (delete || heading && block.words.iter().all(|w| w.letter == 'O'))
}

/// Lists what the rules do not check in `blocks`, the blocks of the program `text`. `format_rule`:
/// the rule set reports the words that cannot be read.
pub(crate) fn unchecked(text: &str, blocks: &[Block], format_rule: bool) -> Vec<Unchecked> {
    let mut out = Vec::new();
    let mut add = |b: &Block, reason: String| {
        out.push(Unchecked {
            line: b.line.max(1),
            reason,
            block: b.text.clone(),
        });
    };
    if lone_return(text)
        && let Some(b) = blocks.first()
    {
        add(b, LINE_ENDS.to_string());
    }
    for b in blocks {
        if b.is_macro {
            add(b, "macro statement".to_string());
        } else if let Some(why) = doubt(b, format_rule) {
            add(b, why);
        }
    }
    let read = |b: &Block| b.is_macro || !(b.is_percent || b.words.is_empty());
    if !blocks.iter().any(read) {
        let first = blocks.first().cloned().unwrap_or_default();
        add(&first, "the program has no block with a word".to_string());
    }
    out
}

/// Said of a program with a CR that no LF follows.
pub const LINE_ENDS: &str = "a line ends with CR and no LF: it is read here as the end of the \
     block, and how the control reads it is not known";

/// The text has a CR that ends a line with no LF after it.
pub fn lone_return(text: &str) -> bool {
    text.lines()
        .any(|l| l.trim_end_matches('\r').contains('\r'))
        || (text.contains('\r') && !text.contains('\n'))
}

/// The words of a macro statement.
#[derive(Debug, Default, PartialEq)]
struct Scan {
    /// The words before any text that is no word.
    words: Vec<Word>,
    /// The words after such text: they may belong to it, or may not run.
    later: Vec<Word>,
    /// The line writes a parameter (`#5221=`), which may hold a work offset.
    assigns: bool,
    /// The line has a word inside an assignment: it can do anything.
    mixed: bool,
}

impl Modal {
    /// The code changes the active plane; false when that plane is not known.
    pub fn changes_plane(&self, code: Code, start: Plane) -> bool {
        !self.unknown.plane && code != self.active_plane(start)
    }

    /// The active plane is known, and it is not the XY plane.
    pub fn off_xy(&self) -> bool {
        !self.unknown.plane && self.plane != 170
    }

    /// Takes the G and M codes and the words of a macro statement. A code whose number is an
    /// expression can be any code, and one after a keyword (`IF`, `CALL`) may not run: the modal
    /// state is not known after them, and no rule fires on it.
    pub(crate) fn follow(&mut self, block: &Block, keywords: &[String]) {
        let s = scan(&block.text, keywords);
        let is_code = |w: &&Word| matches!(w.letter, 'G' | 'M');
        let unknown_code = s.words.iter().filter(is_code).any(|w| w.value.is_none());
        if unknown_code || s.mixed || s.later.iter().any(|w| is_code(&w)) {
            self.forget();
        } else {
            let read = Block {
                line: block.line,
                text: block.text.clone(),
                words: s.words.clone(),
                ..Block::default()
            };
            self.apply(&read);
        }
        for w in &s.words {
            if let (None, Some(i)) = (w.value, letter_index(w.letter)) {
                self.seen[i] = Some(GIVEN);
            }
        }
        for i in s.later.iter().filter_map(|w| letter_index(w.letter)) {
            self.seen[i] = Some(GIVEN);
        }
        for (p, a) in self.pos.iter_mut().zip(AXES) {
            if s.assigns || s.words.iter().chain(&s.later).any(|w| w.letter == a) {
                *p = None;
            }
        }
    }

    /// After a line that can change any mode. Every mode that a rule asks for is off, and the
    /// ones with no quiet value are marked as unknown.
    fn forget(&mut self) {
        *self = Modal {
            // With G43 on, a P is not read as an arc radius.
            g43: true,
            seen: [Some(GIVEN); 26],
            unknown: Unknown {
                plane: true,
                comp: true,
                distance: true,
            },
            ..Modal::for_control(
                std::mem::take(&mut self.cycles),
                std::mem::take(&mut self.motions),
                self.cycle_wins_in_block,
            )
        };
    }
}

/// Reads the words of a macro statement: letter and number, or letter and expression.
fn scan(text: &str, keywords: &[String]) -> Scan {
    let c = code_of(text);
    let mut out = Scan::default();
    let mut after_text = false;
    let mut i = 0;
    while i < c.len() {
        if c[i] == '#' {
            out.assigns = true;
            out.mixed = has_word(&c[i..]);
            break;
        }
        if c[i] == '[' {
            i = expression_end(&c, i);
            continue;
        }
        if !c[i].is_ascii_alphabetic() {
            i += 1;
            continue;
        }
        let end = end_of(&c, i, |x| x.is_ascii_alphabetic());
        if end > i + 1 {
            let run: String = c[i..end].iter().collect();
            i = end;
            if keywords.iter().any(|k| k.eq_ignore_ascii_case(&run)) && c.get(i) != Some(&'=') {
                continue;
            }
            after_text = true;
            i = value_end(&c, end_of(&c, i, |x| x.is_ascii_digit() || x == '_'));
            continue;
        }
        let (word, next) = read_word(&c, i);
        i = next;
        if after_text {
            out.later.push(word);
        } else {
            out.words.push(word);
        }
    }
    out
}

/// The line in upper case, without comments and block delete.
fn code_of(text: &str) -> Vec<char> {
    let mut out = Vec::new();
    let mut comment = false;
    for c in text.chars() {
        match c {
            ')' if comment => comment = false,
            _ if comment => {}
            '(' => comment = true,
            ';' => break,
            c => out.push(c.to_ascii_uppercase()),
        }
    }
    out
}

/// The word at `i`, and the index after it. Its value is `None` for an expression (`X#1`, `X[..]`,
/// `X=..`) and for an extended address (`S2=..`).
fn read_word(c: &[char], i: usize) -> (Word, usize) {
    let from = end_of(c, i + 1, |x| x == ' ');
    let signed = from + usize::from(matches!(c.get(from), Some('+' | '-')));
    let end = end_of(c, signed, |x| x.is_ascii_digit() || x == '.');
    let number: String = c[from..end].iter().collect();
    let next = match c.get(end) {
        Some('#' | '[') if end == signed => expression_end(c, end),
        _ => value_end(c, end),
    };
    let word = Word {
        letter: c[i],
        value: number.parse().ok().filter(|_| next == end),
        has_decimal: number.contains('.'),
        raw: format!("{}{number}", c[i]),
        param: None,
    };
    (word, next)
}

/// The index after `=` and its expression at `i` (up to a space outside brackets), or `i`.
fn value_end(c: &[char], i: usize) -> usize {
    let at = end_of(c, i, |x| x == ' ');
    if c.get(at) != Some(&'=') {
        return i;
    }
    let mut i = end_of(c, at + 1, |x| x == ' ');
    while i < c.len() && c[i] != ' ' {
        i = if c[i] == '[' {
            expression_end(c, i)
        } else {
            i + 1
        };
    }
    i
}

/// The index after the parameter (`#1`, `##1`, `#[..]`, `#<name>`) or bracket group at `i`.
fn expression_end(c: &[char], i: usize) -> usize {
    let mut i = end_of(c, i, |x| x == '#');
    let (open, close) = match c.get(i) {
        Some('[') => ('[', ']'),
        Some('<') => ('<', '>'),
        _ => return end_of(c, i, |x| x.is_ascii_digit()),
    };
    let mut depth = 0i32;
    while let Some(&x) = c.get(i) {
        depth += i32::from(x == open) - i32::from(x == close);
        i += 1;
        if depth == 0 {
            break;
        }
    }
    i
}

/// A single letter outside brackets: an address, not a function or an operator.
fn has_word(c: &[char]) -> bool {
    let (mut depth, mut run) = (0i32, 0usize);
    for &x in c.iter().chain(std::iter::once(&' ')) {
        depth += i32::from(matches!(x, '[' | '<')) - i32::from(matches!(x, ']' | '>'));
        if depth == 0 && x.is_ascii_alphabetic() {
            run += 1;
        } else if run == 1 {
            return true;
        } else {
            run = 0;
        }
    }
    false
}

fn end_of(c: &[char], i: usize, keep: impl Fn(char) -> bool) -> usize {
    let n = c.iter().skip(i).take_while(|x| keep(**x)).count();
    i + n
}

#[cfg(test)]
#[path = "unread_tests.rs"]
mod tests;
