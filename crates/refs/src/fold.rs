// The text-fold seam of the clean-room scan: the folds a PDF extraction leaves and the
// word-boundary term match that uses them, in the shape the ncfacts audit folds; CamCraftLabs#20.
// Our own patterns, from the AGENTS.md rules. No code copied.

/// The text forms a PDF extraction leaves where the terms are plain ASCII: soft hyphens and
/// zero-width characters out, curly quotes and the hyphens U+2010 and U+2011 folded to their
/// ASCII forms, the forms the ncfacts audit folds for its word checks.
pub(super) fn fold_pdf_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\u{ad}' | '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{feff}' => {}
            '\u{2018}' | '\u{2019}' | '\u{201b}' | '\u{2032}' | '\u{bc}' => out.push('\''),
            '\u{2010}' | '\u{2011}' => out.push('-'),
            _ => out.push(c),
        }
    }
    out
}

/// A term at a word boundary, in any case: the neighbouring characters are not letters or digits.
/// A hyphen counts as a space on both sides, and a run of whitespace is one space, so
/// `probe  macro` matches as `probe macro` does (the ncfacts audit's `[ -]+`).
pub(super) fn contains_term_ci(haystack: &str, term: &str) -> bool {
    let h = fold_ci(haystack);
    let t = fold_ci(term);
    if t.is_empty() || t.len() > h.len() {
        return false;
    }
    h.windows(t.len()).enumerate().any(|(i, w)| {
        w == t.as_slice()
            && (i == 0 || !h[i - 1].is_alphanumeric())
            && (i + t.len() >= h.len() || !h[i + t.len()].is_alphanumeric())
    })
}

/// Lower-cased, with every hyphen and every whitespace character (a tab, a no-break space) a
/// space, and every run of spaces one space.
pub(super) fn fold_ci(s: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        let c = if c == '-' || c.is_whitespace() {
            ' '
        } else {
            c
        };
        if c == ' ' && out.last() == Some(&' ') {
            continue;
        }
        out.push(c);
    }
    out
}
