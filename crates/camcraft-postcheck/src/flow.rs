//! Lines that the walk does not evaluate: parameter assignments, words with an expression, O-word
//! flow and calls (LinuxCNC O-codes), and the GOTO, IF and WHILE statements of custom macros.
//! Each one leaves unknown what it can change. White space is not significant (RS-274/NGC, NIST
//! IR 6556, section 3.3); our own parser.

use camcraft_nclint::token::{Block, Word};
use camcraft_nclint::unread::repeated;

use crate::blocks::{open_comment, with_open_comment};
use crate::known::{Mode, is_probe};
use crate::run::Ctx;
use crate::state::{g, m};

/// The block numbers that a GOTO of the program can reach.
#[derive(Debug, Default)]
pub(crate) struct Jumps {
    targets: Vec<i64>,
    /// A GOTO with an expression: it can reach every block number.
    any: bool,
}

impl Jumps {
    pub fn of(blocks: &[Block]) -> Self {
        let mut j = Self::default();
        let may_jump = |b: &&Block| b.is_macro || open_comment(&b.text).is_some();
        for b in blocks.iter().filter(may_jump) {
            let t = squeeze(&with_open_comment(&b.text));
            let Some((_, to)) = t.split_once("GOTO") else {
                continue;
            };
            match to.parse() {
                Ok(n) => j.targets.push(n),
                Err(_) => j.any = true,
            }
        }
        j
    }

    /// A GOTO can arrive at this block.
    pub fn reach(&self, b: &Block) -> bool {
        let n = b.word('N').and_then(|w| w.value);
        n.is_some_and(|n| self.any || self.targets.contains(&(n.round() as i64)))
    }
}

/// What a line that is not evaluated can do.
#[derive(Debug, PartialEq)]
enum Line {
    /// An O-word: its label and its keyword.
    O(String, String),
    /// Nothing that the walk follows (a local parameter, a jump, an output statement).
    Quiet,
    /// It writes a system parameter, where the work offsets are.
    Offsets,
    /// Words, some with an expression.
    Words(Vec<Word>),
    /// Anything.
    Other,
}

impl Ctx<'_> {
    /// Takes one macro statement: follows the flow, and forgets what the line can change.
    pub(crate) fn unevaluated(&mut self, b: &Block) {
        let text = squeeze(&b.text);
        match classify(&text) {
            Line::O(label, key) => self.o_word(label, &key),
            Line::Quiet => {}
            Line::Offsets => {
                self.state.pos = [None; 3];
                self.state.transforms.assign(&text);
                self.state.frame.assign(&text);
            }
            // An address given twice: which of the two the control takes is not known.
            Line::Words(words) if repeated(&words).is_some() => self.state.forget_all(),
            Line::Words(words) => {
                let words = Block {
                    line: b.line,
                    words,
                    ..Block::default()
                };
                // The words of a skip move are there, also when their values are expressions.
                if self.flow.is_empty() && words.has_code(g(310)) {
                    crate::skip::check(self, &words);
                }
                self.follow(&words);
            }
            Line::Other => self.state.forget_all(),
        }
        // The text after the `(` may be more words.
        if open_comment(&b.text).is_some() {
            self.state.forget_all();
        }
    }

    /// Applies a line that is not checked. In an O-word branch it may not run at all.
    pub(crate) fn follow(&mut self, b: &Block) {
        let mut ran = self.state.clone();
        ran.follow(b);
        self.state = if self.flow.is_empty() {
            ran
        } else {
            self.state.merge(&ran)
        };
        if b.has_code(m(60)) {
            self.spindle_reported = false;
            self.tool_probed = false;
        }
        self.tool_probed |= is_probe(b);
    }

    /// Follows the nesting of O-word `if`, `while`, `do` and `repeat`, and subroutines.
    fn o_word(&mut self, label: String, key: &str) {
        let open_do = self
            .flow
            .last()
            .is_some_and(|(l, is_do)| *is_do && *l == label);
        match key {
            // `oN while` closes the `oN do` above it; otherwise it opens a loop.
            "WHILE" if open_do => {
                self.flow.pop();
            }
            "IF" | "WHILE" | "REPEAT" => self.flow.push((label, false)),
            "DO" => self.flow.push((label, true)),
            "ENDIF" | "ENDWHILE" | "ENDREPEAT" => {
                self.flow.pop();
            }
            "ELSE" | "ELSEIF" | "BREAK" | "CONTINUE" | "RETURN" => {}
            // A definition does not run where it stands: its body starts from the state of an
            // unknown caller, and the program goes on with the state from before it.
            "SUB" => {
                self.before_sub = Some(self.state.clone());
                self.state.forget_all();
                self.state.saved = Mode::Unset;
            }
            "ENDSUB" => match self.before_sub.take() {
                Some(s) => self.state = s,
                None => self.state.forget_all(),
            },
            "CALL" => self.state.after_call(),
            _ => self.state.forget_all(),
        }
    }
}

/// The line in upper case with no comments, white space, block delete or block number.
pub(crate) fn squeeze(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut comment = false;
    for c in text.chars() {
        match c {
            ')' if comment => comment = false,
            _ if comment => {}
            '(' => comment = true,
            ';' => break,
            c if c.is_whitespace() => {}
            c => out.push(c.to_ascii_uppercase()),
        }
    }
    let t = out.trim_start_matches('/');
    match t.strip_prefix('N') {
        Some(r) if r.starts_with(|c: char| c.is_ascii_digit()) => r
            .trim_start_matches(|c: char| c.is_ascii_digit())
            .to_string(),
        _ => t.to_string(),
    }
}

fn classify(t: &str) -> Line {
    let starts = |k: &[&str]| k.iter().any(|k| t.starts_with(k));
    if t.starts_with('#') {
        return assignment(t);
    }
    if let Some(rest) = t.strip_prefix('O')
        && let Some((label, key)) = o_key(rest)
    {
        return Line::O(label, key);
    }
    if starts(&["GOTO", "DPRNT", "BPRNT", "POPEN", "PCLOS"]) {
        return Line::Quiet;
    }
    if t.starts_with("IF[") {
        return match t.split_once("THEN") {
            Some((_, then)) => assignment(then),
            None if t.contains("GOTO") => Line::Quiet,
            None => Line::Other,
        };
    }
    words(t).map_or(Line::Other, Line::Words)
}

/// The label and the keyword of an O-word, after its `O`.
pub(crate) fn o_key(rest: &str) -> Option<(String, String)> {
    let mut depth = 0i32;
    let at = rest.char_indices().find_map(|(i, c)| {
        match c {
            '[' | '<' => depth += 1,
            ']' | '>' => depth -= 1,
            _ => {}
        }
        (depth == 0 && c.is_ascii_alphabetic()).then_some(i)
    })?;
    let key: String = rest[at..]
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect();
    Some((rest[..at].to_string(), key))
}

/// A line of parameter assignments. One that also has words (`#1=2 G1 X#1`) can do anything.
fn assignment(t: &str) -> Line {
    let mut depth = 0i32;
    let mut run = 0usize;
    for c in t.chars().chain(std::iter::once(' ')) {
        match c {
            '[' | '<' => depth += 1,
            ']' | '>' => depth -= 1,
            _ => {}
        }
        if depth == 0 && c.is_ascii_alphabetic() {
            run += 1;
        } else {
            // One letter is an address; a longer run is a function or an operator.
            if run == 1 {
                return Line::Other;
            }
            run = 0;
        }
    }
    let mut parts: Vec<&str> = t.split('=').collect();
    if parts.len() < 2 {
        return Line::Other;
    }
    parts.pop();
    // Parameters under 1000 and named ones belong to the program; the rest hold offsets.
    let own = |p: &&str| {
        let name = p.rsplit('#').next().unwrap_or("");
        let indirect = p.ends_with(&format!("##{name}"));
        !indirect && (name.starts_with('<') || name.parse::<u32>().is_ok_and(|n| n < 1000))
    };
    if parts.iter().all(own) {
        Line::Quiet
    } else {
        Line::Offsets
    }
}

/// The words of a line, with no value where the number is an expression. `None` when the line
/// has anything else.
pub(crate) fn words(t: &str) -> Option<Vec<Word>> {
    let c: Vec<char> = t.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let letter = c[i];
        if !letter.is_ascii_alphabetic() {
            return None;
        }
        let from = i + 1;
        i = from;
        if matches!(c.get(i), Some('+' | '-')) {
            i += 1;
        }
        let expression = matches!(c.get(i), Some('#' | '['));
        if expression {
            i = expression_end(&c, i)?;
        } else {
            while c.get(i).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
                i += 1;
            }
            if i == from {
                return None;
            }
        }
        let number: String = c[from..i].iter().collect();
        out.push(Word {
            letter,
            value: number.parse().ok(),
            has_decimal: !expression && number.contains('.'),
            raw: format!("{letter}{number}"),
            param: None,
        });
    }
    (!out.is_empty()).then_some(out)
}

/// The index after the parameter or bracket expression at `i`.
fn expression_end(c: &[char], mut i: usize) -> Option<usize> {
    while c.get(i) == Some(&'#') {
        i += 1;
    }
    let (open, close) = match c.get(i)? {
        '[' => ('[', ']'),
        '<' => ('<', '>'),
        d if d.is_ascii_digit() => {
            while c.get(i).is_some_and(char::is_ascii_digit) {
                i += 1;
            }
            return Some(i);
        }
        _ => return None,
    };
    let mut depth = 0i32;
    while let Some(&x) = c.get(i) {
        depth += i32::from(x == open) - i32::from(x == close);
        i += 1;
        if depth == 0 {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use camcraft_nclint::token::tokenize;

    fn line(s: &str) -> Line {
        classify(&squeeze(s))
    }

    #[test]
    fn o_words_with_and_without_spaces() {
        let o = |l: &str, k: &str| Line::O(l.into(), k.into());
        assert_eq!(line("o100 if [#1 EQ 1]"), o("100", "IF"));
        assert_eq!(line("o100 if[#1 EQ 1]"), o("100", "IF"));
        assert_eq!(line("N5 O100WHILE[#1 LT 2] (go on)"), o("100", "WHILE"));
        assert_eq!(line("o<probe x> call [1] [2]"), o("<PROBEX>", "CALL"));
    }

    #[test]
    fn assignments() {
        assert_eq!(line("#1 = [#2 + 1]"), Line::Quiet);
        assert_eq!(line("#<depth> = ABS[#3]"), Line::Quiet);
        assert_eq!(line("IF [#1 GT 2] THEN #3 = 1"), Line::Quiet);
        assert_eq!(line("#5221 = 2."), Line::Offsets);
        assert_eq!(line("##1 = 2."), Line::Offsets);
        assert_eq!(line("#1=2 G1 X#1"), Line::Other);
    }

    #[test]
    fn words_with_expressions() {
        let Line::Words(w) = line("G1 X#1 Y-3.5 Z[#2-[1]] F#<feed>") else {
            panic!("words");
        };
        let got: Vec<(char, Option<f64>)> = w.iter().map(|w| (w.letter, w.value)).collect();
        assert_eq!(
            got,
            [
                ('G', Some(1.0)),
                ('X', None),
                ('Y', Some(-3.5)),
                ('Z', None),
                ('F', None)
            ]
        );
        assert_eq!(line("WHILE [#1 LT 2] DO1"), Line::Other);
    }

    #[test]
    fn jump_targets() {
        let blocks = tokenize("IF [#1 EQ 1] GOTO 20\nN10 G1 X1\nN20 G1 X2\n");
        let j = Jumps::of(&blocks);
        assert!(!j.reach(&blocks[1]) && j.reach(&blocks[2]));
        let blocks = tokenize("GOTO #1\nN10 G1 X1\n");
        assert!(Jumps::of(&blocks).reach(&blocks[1]));
    }
}
