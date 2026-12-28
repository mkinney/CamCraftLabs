//! Word checks outside the canned cycles: a word that a code needs in its block (the P of a G4, the
//! H of a G43), and a value that the control refuses (a negative S or T, an H that is not a tool
//! number). Each rule cites its control's fact; the words are those of RS-274/NGC (NIST IR 6556).
//! Our own code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code, Word, tokenize};
use serde::{Deserialize, Serialize};

use crate::binding::Rule;
use crate::io_words::has_exact_code;
use crate::known::{CALL_CODES, is_call};
use crate::run::{Ctx, fmt_num};
use crate::state::{State, is_cycle};

/// What a control asks of a word. The limits hold for each of the `letters` in the block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WordRule {
    /// The rule holds for a block with one of these codes; with none listed, for every block.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub codes: Vec<String>,
    /// The letters of the word. More than one: the control takes any of them.
    pub letters: String,
    /// The block must have one of the letters. It needs `codes`.
    #[serde(default)]
    pub needed: bool,
    /// A program path in parentheses right after the code, `(<path>/Onnnnn)`, takes the place of a
    /// needed word (Haas NGC mill manual 96-8210, PDF p. 486).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub or_path: bool,
    /// The control can keep the word from an earlier block of its canned cycles: the rule holds only
    /// where no such cycle is, or may be, active before the block, and where the cycle drills along Z.
    /// A block with nothing but G codes is out of it too: the words can come in the next one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kept: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// The value is a whole number.
    #[serde(default)]
    pub integer: bool,
}

/// The id of the check and the message of a finding.
type Fault = (&'static str, String);

impl WordRule {
    /// What the rule says about a block; `codes` are its own codes, parsed.
    fn fault(&self, b: &Block, codes: &[Code]) -> Option<Fault> {
        let code = codes.iter().find(|c| has_exact_code(b, **c));
        if code.is_none() && !codes.is_empty() {
            return None;
        }
        let name = code.map(|c| format!("{}{}", c.0, fmt_num(c.1)));
        let words: Vec<&Word> = self.letters.chars().filter_map(|l| b.word(l)).collect();
        if words.is_empty() {
            let name = name.filter(|_| self.needed)?;
            if self.or_path && code.is_some_and(|c| path_follows(&b.text, *c)) {
                return None;
            }
            let letters: Vec<String> = self.letters.chars().map(String::from).collect();
            let msg = format!("{name} with no {} word", letters.join(" or "));
            return Some(("word-needed", msg));
        }
        let lead = name.map_or_else(String::new, |n| format!("{n} "));
        words.into_iter().find_map(|w| self.limit(w, &lead))
    }

    /// What the limits say about one word. A word with an expression has no value: the walk lists
    /// its whole block as not evaluated.
    fn limit(&self, w: &Word, lead: &str) -> Option<Fault> {
        let v = w.value?;
        let what = match (self.min, self.max) {
            (Some(min), _) if v < min => format!("is below {min}"),
            (_, Some(max)) if v > max => format!("is above {max}"),
            _ if self.integer && v.fract() != 0.0 => "is not a whole number".into(),
            _ => return None,
        };
        Some(("word-value", format!("{lead}{} {what}", w.raw)))
    }
}

/// Whether the parenthesis right after `code` holds a program path. The tokenizer skips the comments
/// before the code; a comment between the code and the path is not skipped.
fn path_follows(text: &str, code: Code) -> bool {
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('(') {
        // Only tokenize disjoint text between comments, never the growing prefix.
        // A semicolon ends the block, including any apparent path after it.
        if before.contains(';') {
            return false;
        }
        let Some((inside, tail)) = after.split_once(')') else {
            return false;
        };
        let before = before.trim_end();
        if before.ends_with(|c: char| c.is_ascii_digit() || c == '.')
            && tokenize(before)
                .first()
                .and_then(|b| b.words.last().and_then(Word::code))
                == Some(code)
            && is_program_path(inside)
        {
            return true;
        }
        rest = tail;
    }
    false
}

/// `<path>/Onnnnn`, with or without `.nc`: the path is case sensitive and the number has its
/// leading zeros.
fn is_program_path(text: &str) -> bool {
    let Some((folder, file)) = text.trim().rsplit_once('/') else {
        return false;
    };
    let number = file.strip_suffix(".nc").unwrap_or(file).strip_prefix('O');
    !folder.trim().is_empty()
        && number.is_some_and(|n| n.len() == 5 && n.bytes().all(|c| c.is_ascii_digit()))
}

/// Whether a canned cycle is, or may be, active. The motion mode is not known after a cycle that the
/// walk does not follow (G74, G76 and G77 of Haas).
fn in_cycle(s: &State) -> bool {
    s.motion.is_unknown() || s.motion.get().is_some_and(is_cycle)
}

/// Whether a cycle of this block drills along Z. The plane code of the block itself counts: in G18
/// and G19 the depth is a different word. `s` is the state before the block.
fn drills_along_z(s: &State, b: &Block) -> bool {
    let mut after = s.clone();
    after.apply_modes(b);
    after.drill_axis() == Some(2)
}

/// Checks numeric words in one block, including an unfollowed call.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    let call = is_call(b);
    let bare = b.words.iter().all(|w| matches!(w.letter, 'G' | 'N'));
    let kept = bare || in_cycle(&cx.state);
    let hits: Vec<(&Rule, Fault)> = cx
        .rules()
        .filter_map(|(r, codes)| match r {
            Rule::Word { word, .. }
                if !(word.kept && kept)
                    && (!call
                        || codes
                            .iter()
                            .any(|c| CALL_CODES.contains(c) && b.has_code(*c))) =>
            {
                let fault = word.fault(b, codes)?;
                (!word.kept || drills_along_z(&cx.state, b)).then_some((r, fault))
            }
            _ => None,
        })
        .collect();
    for (r, (id, msg)) in hits {
        cx.emit(r, id, b.line, msg);
    }
    // The words of a call are arguments of the called program.
    if !call {
        crate::tool_number::check(cx, b);
    }
}
