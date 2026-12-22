//! Codes whose block must have, or must not have, certain words or codes: the splines G5 and G5.1,
//! the added tool length offset G43.2, the wait on an input M66, and FANUC cycles that a group 01
//! code cancels. Each rule cites its control's fact; the block format is that of RS-274/NGC (NIST
//! IR 6556). Our own code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code, parse_code};
use serde::{Deserialize, Serialize};

use crate::binding::Rule;
use crate::known::{Mode, has_geometry, is_setting};
use crate::run::{Ctx, fmt_num};
use crate::state::{Effects, State, g, value};

/// What the words of a block must be. A string is a set of address letters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WordForm {
    /// Each of these words.
    All(String),
    /// At least one of these words.
    Any(String),
    /// None of these words.
    None(String),
    /// Each of these words, or none of them.
    Together(String),
    /// Each of these words, in the first block of a series of the code.
    AllOnFirst(String),
    /// At least one of these words with a value other than zero.
    AnyNonZero(String),
    /// No word of the first set together with a word of the second.
    NotBoth(String, String),
    /// When the second word is not zero, the first is there and is not zero.
    NonZeroWith(char, char),
    /// When the second word is there, the first is not there or is zero.
    ZeroWith(char, char),
    /// The active plane is XY (G17).
    XyPlane,
    /// None of these G or M codes in the same block.
    NoCode(Codes),
}

/// G or M codes as a binding names them, parsed when the binding is read, so that a code that
/// does not parse refuses the binding instead of never matching.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<String>", into = "Vec<String>")]
pub struct Codes {
    names: Vec<String>,
    codes: Vec<Code>,
}

impl TryFrom<Vec<String>> for Codes {
    type Error = String;

    fn try_from(names: Vec<String>) -> Result<Self, String> {
        if names.is_empty() {
            return Err("a code list is empty".into());
        }
        let codes = names
            .iter()
            .map(|n| code_name(n))
            .collect::<Result<_, _>>()?;
        Ok(Self { names, codes })
    }
}

/// One G or M code of a list: the letter, one to four digits, and at most one decimal digit
/// (`G0`, `G01`, `G43.4`, `M66`). Anything else (another letter, a sign, an exponent, `NaN`)
/// refuses the binding, so a bad name never turns into a code that does match.
fn code_name(name: &str) -> Result<Code, String> {
    let bad = || format!("bad code `{name}` in a code list: expected G or M, then a number");
    let s = name.trim();
    let mut chars = s.chars();
    if !matches!(chars.next(), Some('G' | 'g' | 'M' | 'm')) {
        return Err(bad());
    }
    let (whole, frac) = match chars.as_str().split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (chars.as_str(), None),
    };
    let digits =
        |d: &str, max: usize| (1..=max).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole, 4) || frac.is_some_and(|f| !digits(f, 1)) {
        return Err(bad());
    }
    parse_code(s)
}

impl From<Codes> for Vec<String> {
    fn from(c: Codes) -> Self {
        c.names
    }
}

/// The cubic spline code, the only one that the walk keeps a series of.
const CUBIC: Code = g(50);
/// The quadratic spline code: a motion that the walk knows, so it ends a series of G5.
const QUADRATIC: Code = g(51);
/// The added tool length offset: with no axis words it is not a motion (LinuxCNC, p. 953).
const ADDED_LENGTH: Code = g(432);

/// Checks one block against each `block-words` rule, after its modes are applied.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, fx: &Effects) {
    let hits: Vec<(&Rule, String)> = cx
        .rules()
        .filter_map(|(r, codes)| {
            let Rule::BlockWords { form, .. } = r else {
                return None;
            };
            let code = codes.iter().find(|c| b.has_code(**c))?;
            let fault = fault(form, b, &cx.state)?;
            Some((r, format!("{}{} {fault}", code.0, fmt_num(code.1))))
        })
        .collect();
    for (r, msg) in hits {
        cx.emit(r, "block-words", b.line, msg);
    }
    cx.state.note_spline(b, fx);
}

/// What is wrong with the words of `b`, if anything. A word with no known value is never a fault
/// of its value.
fn fault(form: &WordForm, b: &Block, s: &State) -> Option<String> {
    let here = |set: &str| -> Vec<char> { set.chars().filter(|l| b.has(*l)).collect() };
    let missing = |set: &str| -> Vec<char> { set.chars().filter(|l| !b.has(*l)).collect() };
    let zero = |l: char| value(b, l) == Some(0.0);
    let not_zero = |l: char| value(b, l).is_some_and(|v| v != 0.0);
    match form {
        WordForm::All(set) => {
            let m = missing(set);
            (!m.is_empty()).then(|| format!("with no {} word", list(&m, "and")))
        }
        WordForm::Any(set) => here(set).is_empty().then(|| {
            let all: Vec<char> = set.chars().collect();
            format!("with no {} word", list(&all, "or"))
        }),
        WordForm::None(set) => {
            let h = here(set);
            (!h.is_empty()).then(|| format!("with a word for {}", list(&h, "and")))
        }
        WordForm::Together(set) => {
            let (h, m) = (here(set), missing(set));
            (!h.is_empty() && !m.is_empty())
                .then(|| format!("with {} but no {}", list(&h, "and"), list(&m, "and")))
        }
        WordForm::AllOnFirst(set) => {
            let m = missing(set);
            let first = matches!(s.spline, Mode::Unset | Mode::Set(false));
            (first && !m.is_empty())
                .then(|| format!("is the first of a series, with no {}", list(&m, "and")))
        }
        WordForm::AnyNonZero(set) => set.chars().all(|l| !b.has(l) || zero(l)).then(|| {
            let all: Vec<char> = set.chars().collect();
            format!("with no {} other than zero", list(&all, "or"))
        }),
        WordForm::NotBoth(one, other) => {
            let (x, y) = (here(one), here(other));
            (!x.is_empty() && !y.is_empty())
                .then(|| format!("with both {} and {}", list(&x, "and"), list(&y, "and")))
        }
        WordForm::NonZeroWith(word, mode) => (not_zero(*mode) && (!b.has(*word) || zero(*word)))
            .then(|| format!("with {mode} other than zero needs a {word} other than zero")),
        WordForm::ZeroWith(word, with) => (b.has(*with) && not_zero(*word))
            .then(|| format!("with {with} and a {word} other than zero")),
        WordForm::XyPlane => match s.plane_code {
            Mode::Set(c) if c != g(170) => {
                Some(format!("in {}{}: the plane must be G17", c.0, fmt_num(c.1)))
            }
            _ => None,
        },
        WordForm::NoCode(set) => {
            let h: Vec<String> = set
                .codes
                .iter()
                .filter(|c| b.has_code(**c))
                .map(|c| format!("{}{}", c.0, fmt_num(c.1)))
                .collect();
            (!h.is_empty()).then(|| format!("with {} in the same block", h.join(" and ")))
        }
    }
}

/// `P`, `P and Q`, `H, X or Y`.
fn list(letters: &[char], last: &str) -> String {
    let names: Vec<String> = letters.iter().map(char::to_string).collect();
    match names.split_last() {
        Some((end, rest)) if !rest.is_empty() => format!("{} {last} {end}", rest.join(", ")),
        Some((end, _)) => end.clone(),
        None => String::new(),
    }
}

impl State {
    /// Keeps whether the motion before the next block is a G5. After a code that the walk does not
    /// follow it is not known, so the next G5 is not called the first. A G5.1 is a known motion
    /// that is not a G5, so it ends the series. A G43.2 with no axis words is not a motion, so it
    /// keeps what was known.
    pub(crate) fn note_spline(&mut self, b: &Block, fx: &Effects) {
        let offset_only = |c: Code| c == ADDED_LENGTH && !has_geometry(b);
        if b.has_code(CUBIC) {
            self.spline = Mode::Set(true);
        } else if b.has_code(QUADRATIC) {
            self.spline = Mode::Set(false);
        } else if fx.unread.is_some_and(|c| !is_setting(c) && !offset_only(c)) {
            self.spline = Mode::Unknown;
        } else if fx.motion_code.is_some() {
            self.spline = Mode::Set(false);
        }
    }
}
