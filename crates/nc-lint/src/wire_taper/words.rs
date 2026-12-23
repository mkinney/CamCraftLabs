//! Reads the taper angles of a wire EDM program, and the places where the wire leans in a way
//! that no angle word gives (CamCraftLabs#1086). Provenance: the verified claims of
//! `data/ncfacts/charmilles-wedm.jsonl` and `data/ncfacts/sodick-edm.jsonl`; our own code.
//!
//! The tokenizer of the lint engine stops a block at the first name of two letters or at an
//! expression. A Sodick block such as `TP0.5 TN0 G51 A12.` would then lose its angle, so this
//! reader goes on to the end of the line.

use crate::wire_limits::TaperWord;

/// How a programmed angle can be read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Angle {
    /// The angle, in degrees either way from vertical.
    Deg(f64),
    /// Written with no decimal point, on a control where we have no source for its scale: at
    /// most this many degrees (an implied decimal point only makes the angle smaller).
    AtMost(f64),
    /// A variable, an expression or no number: the program text does not give the angle.
    Unread,
}

/// One taper angle word.
#[derive(Debug, Clone, PartialEq)]
pub struct AngleWord {
    /// 1-based line in the file.
    pub line: usize,
    pub block: String,
    /// The word as written, for example `T30.`.
    pub raw: String,
    pub angle: Angle,
}

/// A place where the wire leans, or can lean, in a way that no angle word gives.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenPlace {
    pub line: usize,
    pub block: String,
    pub kind: OpenKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenKind {
    /// The upper guide is moved on its own (U and V words, K and L of an arc, 4-axis cutting,
    /// twist).
    UpperGuide,
    /// G48 or G49 of the ROBOFIL 190 to 510P: the wire leans to cut the attachment of the slug.
    Slug,
    /// G29 or G30 of the ROBOFIL 190 to 510P: more lean in a corner than programmed.
    Corner,
}

/// What a program says about the lean of the wire.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scan {
    pub angles: Vec<AngleWord>,
    pub open: Vec<OpenPlace>,
}

/// One word: its name in capitals and its number.
#[derive(Debug, PartialEq)]
struct Word {
    name: String,
    /// The number as written, or `None` for an expression or no number.
    number: Option<String>,
}

impl Word {
    fn value(&self) -> Option<f64> {
        self.number.as_deref().and_then(|n| n.parse().ok())
    }

    fn is_code(&self, letter: &str, code: f64) -> bool {
        self.name == letter && self.value() == Some(code)
    }

    fn raw(&self) -> String {
        match &self.number {
            Some(n) => format!("{}{n}", self.name),
            None => format!("{} with no plain number", self.name),
        }
    }
}

/// Reads a program for a machine that gives the taper angle by `word`.
pub fn scan(text: &str, word: TaperWord) -> Scan {
    let mut out = Scan::default();
    // G02 and G03 stay active until the next move code (the T controls, PDF p. 27).
    let mut arc = false;
    for (i, line) in text.lines().enumerate() {
        let words = split(line);
        let (line, block) = (i + 1, line.trim());
        for w in words.iter().filter(|w| w.name == "G") {
            match w.value() {
                Some(0.0 | 1.0) => arc = false,
                Some(2.0 | 3.0) => arc = true,
                _ => {}
            }
        }
        for kind in open_kinds(&words, word, arc) {
            out.open.push(OpenPlace {
                line,
                block: block.to_string(),
                kind,
            });
        }
        if is_other_use(&words, word) {
            continue;
        }
        let macro_call = word == TaperWord::RobofilT
            && words
                .iter()
                .any(|w| w.is_code("G", 65.0) || w.is_code("G", 66.0));
        for w in words.iter().filter(|w| w.name == word.letter()) {
            out.angles.push(AngleWord {
                line,
                block: block.to_string(),
                raw: w.raw(),
                // A macro does with its argument what it likes.
                angle: if macro_call {
                    Angle::Unread
                } else {
                    angle(w, word)
                },
            });
        }
    }
    out
}

impl TaperWord {
    /// The address letter of the angle.
    pub fn letter(self) -> &'static str {
        match self {
            TaperWord::RobofilT => "T",
            TaperWord::RobofilA | TaperWord::SodickA => "A",
        }
    }
}

fn angle(w: &Word, word: TaperWord) -> Angle {
    let (Some(v), Some(n)) = (w.value(), &w.number) else {
        return Angle::Unread;
    };
    let v = v.abs();
    match word {
        _ if n.contains('.') || v == 0.0 => Angle::Deg(v),
        // Three implied decimals (NC manual 205 952 110, PDF p. 129 of parts 2 and 3).
        TaperWord::RobofilA => Angle::Deg(v / 1000.0),
        TaperWord::RobofilT | TaperWord::SodickA => Angle::AtMost(v),
    }
}

/// The letter of the angle has another meaning in this block.
fn is_other_use(words: &[Word], word: TaperWord) -> bool {
    match word {
        // The T of a pallet exchange is the pallet.
        TaperWord::RobofilT => words.iter().any(|w| w.is_code("G", 912.0)),
        // A command line (`GAJ`, `TRE`, ...) starts with a name of more than one letter.
        TaperWord::RobofilA => words.first().is_some_and(|w| w.name.len() > 1),
        TaperWord::SodickA => false,
    }
}

/// The ways in which a block leans the wire with no angle that this reader knows. `arc` says that
/// G02 or G03 is active.
fn open_kinds(words: &[Word], word: TaperWord, arc: bool) -> Vec<OpenKind> {
    let g = |c: f64| words.iter().any(|w| w.is_code("G", c));
    let moves = |name: &str| {
        words
            .iter()
            .any(|w| w.name == name && w.value() != Some(0.0))
    };
    let mut out = Vec::new();
    let upper = match word {
        // The V of G13 is the speed stop SVO (programming manual 205 976 110, PDF p. 52).
        TaperWord::RobofilT => {
            moves("U") || (moves("V") && !g(13.0)) || (arc && other_centre(words))
        }
        TaperWord::RobofilA if is_other_use(words, word) => false,
        TaperWord::RobofilA => moves("U") || moves("V") || g(32.0),
        // V is a power setting, and U and V move on their own only in 4-axis cutting: G74, with
        // its wire offsets G141 and G142.
        TaperWord::SodickA => g(74.0) || g(141.0) || g(142.0),
    };
    if upper {
        out.push(OpenKind::UpperGuide);
    }
    if word == TaperWord::RobofilA {
        // On the T controls G48 and G49 are the corner rounding.
        if g(48.0) || g(49.0) {
            out.push(OpenKind::Slug);
        }
        if g(29.0) || g(30.0) {
            out.push(OpenKind::Corner);
        }
    }
    out
}

/// An arc block of a T control gives the other surface a centre of its own: K and L are the way
/// from one centre to the other (programming manual 205 976 110, PDF pp. 111 and 117). K beside R
/// is a corner radius (p. 110), and some codes have a K or L of their own: G13, the macro calls,
/// G70, M98 (which the manual keeps out of these arc blocks, pp. 111 and 120) and the pallet codes.
/// M99 can end an arc block (p. 89). It has no K, and its L is a repeat count (p. 92), so L counts
/// beside it only when the block also moves.
fn other_centre(words: &[Word]) -> bool {
    let has = |letter: &str, codes: &[f64]| {
        words
            .iter()
            .any(|w| codes.iter().any(|&c| w.is_code(letter, c)))
    };
    if has("G", &[13.0, 65.0, 66.0, 70.0]) || has("M", &[98.0, 920.0, 921.0]) {
        return false;
    }
    let named = |names: &[&str]| words.iter().any(|w| names.contains(&w.name.as_str()));
    let corner = named(&["R"]);
    let repeat = has("M", &[99.0]) && !named(&["X", "Y", "I", "J"]);
    words
        .iter()
        .filter(|w| (w.name == "L" && !repeat) || (w.name == "K" && !corner))
        .any(|w| w.value() != Some(0.0))
}

/// The words of a line, with no comments. An expression or a variable is a word with no number.
fn split(line: &str) -> Vec<Word> {
    let chars: Vec<char> = line.to_ascii_uppercase().chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            ';' => break,
            '(' => i = after(&chars, i, '(', ')'),
            '[' => i = after(&chars, i, '[', ']'),
            c if c.is_ascii_alphabetic() => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let name = chars[start..i].iter().collect();
                let from = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || " \t+-.".contains(chars[i]))
                {
                    i += 1;
                }
                let n: String = chars[from..i]
                    .iter()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                let number = n.parse::<f64>().is_ok().then_some(n);
                out.push(Word { name, number });
            }
            _ => i += 1,
        }
    }
    out
}

/// The index after the bracket that closes the one at `i`, or the end of the line.
fn after(chars: &[char], i: usize, open: char, close: char) -> usize {
    let mut depth = 0;
    for (j, &c) in chars.iter().enumerate().skip(i) {
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return j + 1;
            }
        }
    }
    chars.len()
}
