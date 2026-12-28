//! How wide a text is in a panel: a Chinese, Japanese or Korean character takes about the room of two
//! Latin ones (review of CamCraftLabs#1418), so rows are broken by columns, not by characters.
//! Provenance: our own code; the ranges are the blocks that Unicode Standard Annex #11 (East Asian
//! Width, https://www.unicode.org/reports/tr11/) has as wide or full width.

/// The columns of one character: two for a wide one.
fn columns(c: char) -> usize {
    if c < '\u{1100}' {
        return 1;
    }
    let wide = matches!(u32::from(c),
        // Hangul Jamo, leading consonants.
        0x1100..=0x115F
        // Radicals, CJK symbols and punctuation; kana, Hangul compatibility Jamo, ideographs, Yi.
        | 0x2E80..=0x303E
        | 0x3041..=0xA4CF
        // Hangul Jamo Extended-A and syllables.
        | 0xA960..=0xA97F
        | 0xAC00..=0xD7A3
        // Compatibility ideographs and forms, full-width forms.
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE6F
        | 0xFF01..=0xFF60
        | 0xFFE0..=0xFFE6
        // Ideographs of the planes 2 and 3.
        | 0x20000..=0x3FFFD
    );
    if wide { 2 } else { 1 }
}

/// The columns of `text`. Plain ASCII is counted by its bytes: the `design.changed` listener breaks
/// its status here, on a small fixed fuel (CamCraftLabs#384).
pub fn of(text: &str) -> usize {
    if text.is_ascii() {
        return text.len();
    }
    text.chars().map(columns).sum()
}

/// `text` split after the characters that fit in `width` columns.
fn split(text: &str, width: usize) -> (&str, &str) {
    let mut used = 0;
    let end = text.char_indices().find(|(_, c)| {
        used += columns(*c);
        used > width
    });
    text.split_at(end.map_or(text.len(), |(k, _)| k))
}

/// The first row of a `word` that is too long for one, and the rest; at least one character goes
/// into the row.
pub(crate) fn cut(word: &str, width: usize) -> (&str, &str) {
    let first = word.chars().next().map_or(0, char::len_utf8);
    match split(word, width) {
        ("", _) => word.split_at(first),
        parts => parts,
    }
}
