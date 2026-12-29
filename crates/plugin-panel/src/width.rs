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

/// The words of `text`, as `split_whitespace` gives them, each with its columns. A text without a
/// character that can be wide or a space other than the ASCII ones is read by its bytes, not decoded: the
/// `design.changed` listener breaks a page of texts on a small fixed fuel (CamCraftLabs#1515).
pub(crate) fn words(text: &str) -> impl Iterator<Item = (&str, usize)> {
    // The first byte of a character (RFC 3629): 0xC2 starts the spaces U+0085 and U+00A0, and 0xE1 and
    // up all the other ones and every wide character.
    let plain = text.bytes().all(|b| b < 0xE1 && b != 0xC2);
    let mut left = text;
    let mut by_bytes = move || {
        let space = |b: u8| b == b' ' || (b'\t'..=b'\r').contains(&b);
        let start = left.bytes().position(|b| !space(b))?;
        let (mut end, mut wide) = (start, 0);
        for b in left.bytes().skip(start) {
            if space(b) {
                break;
            }
            end += 1;
            // A byte 0b10xxxxxx is not the first of its character.
            wide += usize::from(b & 0xC0 != 0x80);
        }
        let word = left.get(start..end)?;
        left = left.get(end..)?;
        Some((word, wide))
    };
    let mut others = text.split_whitespace().map(|word| (word, of(word)));
    std::iter::from_fn(move || if plain { by_bytes() } else { others.next() })
}

/// A `word` of `wide` columns cut into the rows of `width` columns that it fills, then what is left of it,
/// with the columns of that. A row takes at least one character, also one that is wider than the row.
pub(crate) fn cut(word: &str, wide: usize, width: usize) -> (Vec<&str>, &str, usize) {
    if wide <= width {
        return (Vec::new(), word, wide);
    }
    let (mut heads, mut start, mut used) = (Vec::new(), 0, 0);
    for (at, c) in word.char_indices() {
        let wide = columns(c);
        if used > 0 && used + wide > width {
            heads.push(word.get(start..at).unwrap_or_default());
            (start, used) = (at, 0);
        }
        used += wide;
    }
    (heads, word.get(start..).unwrap_or_default(), used)
}

#[cfg(test)]
mod tests {
    use super::{cut, of, words};

    /// The words and their columns are those of `split_whitespace` and `of`, whichever way they are read.
    #[test]
    fn the_words_are_those_of_split_whitespace() {
        let texts = [
            "",
            " \t\n",
            "  a wall\u{b}of\u{c}3 mm\r\n",
            "Öffnungsschräge él",
            "Стенка слишком тонкая",
            "4\u{a0}mm \u{85}x",
            "a\u{1680}b\u{2003}c\u{2028}d\u{202f}e\u{205f}f\u{3000}g",
            "a\u{1c}b \u{fff}\u{1000} \u{1100}",
            "型の壁 a壁é",
        ];
        for text in texts {
            let want: Vec<_> = text.split_whitespace().map(|w| (w, of(w))).collect();
            assert_eq!(words(text).collect::<Vec<_>>(), want, "{text:?}");
        }
    }

    /// Every space of Unicode is one that `words` ends a word at.
    #[test]
    fn every_space_ends_a_word() {
        for c in ('\0'..=char::MAX).filter(|c| c.is_whitespace()) {
            let text = format!("é{c}б");
            assert_eq!(words(&text).count(), 2, "{c:?}");
        }
    }

    #[test]
    fn a_word_is_cut_only_when_it_is_wider_than_the_row() {
        for word in ["wall", "él", "проверка", "\u{1100}", "型の壁", "a壁é"] {
            let wide = of(word);
            assert_eq!(cut(word, wide, wide), (vec![], word, wide), "{word}");
            let (heads, tail, left) = cut(word, wide, wide - 1);
            assert_eq!(heads.concat() + tail, word);
            assert_eq!(left, of(tail), "{word}");
            assert_eq!(heads.is_empty(), word.chars().count() == 1, "{word}");
        }
    }
}
