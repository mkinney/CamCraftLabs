//! Blocks with text that cannot be read: an address with no number, a number with two decimal
//! points, a number with no address, an address given twice, or a comment that is not closed. Word
//! and block format from RS-274/NGC (NIST IR 6556, section 3.3) and ISO 6983; our own code.

use camcraft_nclint::token::{Block, FormatIssue, Word};

use crate::blocks::open_comment;
use crate::run::Ctx;

/// The first address letter, other than G and M, that the words have more than once.
pub(crate) fn repeated(words: &[Word]) -> Option<char> {
    let mut seen = words.iter().enumerate();
    seen.find_map(|(i, w)| {
        let again = words[..i].iter().any(|p| p.letter == w.letter);
        (again && !matches!(w.letter, 'G' | 'M')).then_some(w.letter)
    })
}

/// The block has a G word whose number cannot be read: it can be any code.
pub(crate) fn unread_g(b: &Block) -> bool {
    b.format_issues.iter().any(|(_, raw)| raw.starts_with('G'))
}

/// Why the words of the block cannot be read, if they cannot.
fn reason(b: &Block) -> Option<String> {
    if let Some((issue, raw)) = b.format_issues.first() {
        let what = match issue {
            FormatIssue::NoNumber => "has no number",
            FormatIssue::TwoDecimalPoints => "has two decimal points",
            FormatIssue::NoAddress => "has no address letter",
        };
        return Some(format!("\"{raw}\" {what}: block not checked"));
    }
    if let Some(l) = repeated(&b.words) {
        return Some(format!("{l} is given twice: block not checked"));
    }
    open_comment(&b.text).map(|(_, rest)| {
        let rest = rest.trim_end();
        format!("the comment \"({rest}\" is not closed: block not checked")
    })
}

/// A tape mark or a program number (`:1234`, `%O1234`), also after a byte order mark: it changes no
/// state.
fn is_heading(b: &Block) -> bool {
    let mark = |raw: &str| {
        let raw = raw.trim_start_matches('\u{feff}');
        raw.is_empty() || raw.starts_with(['%', ':'])
    };
    !b.format_issues.is_empty()
        && b.format_issues.iter().all(|(_, raw)| mark(raw))
        && b.words.iter().all(|w| w.letter == 'O')
        && open_comment(&b.text).is_none()
}

impl Ctx<'_> {
    /// Lists a block that has text that cannot be read. The control may refuse it or read it in
    /// another way, so what it can change is not known after it. Returns whether it was one.
    /// Macro statements have their own reader (`flow.rs`), which lists all of them.
    pub(crate) fn unreadable(&mut self, b: &Block) -> bool {
        if b.is_macro {
            return false;
        }
        let Some(why) = reason(b) else {
            return false;
        };
        self.report.blocks += 1;
        self.report.skip(b.line, why);
        if !is_heading(b) {
            self.state.forget_all();
        }
        true
    }
}
