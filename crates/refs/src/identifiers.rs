// Finding the identifiers a PDF cites - DOI, arXiv id and ISBN - in the document's metadata and
// text, with the check digits of the public ISBN standards (ISBN-10, ISBN-13); CamCraftLabs#20.
// Our own rules; docs/refs.md. No code copied.

/// The first DOI in the texts: `10.` then four to nine digits, a slash and a suffix.
pub(crate) fn find_doi(texts: &[&str]) -> Option<String> {
    texts.iter().find_map(|t| doi_in(t))
}

fn doi_in(text: &str) -> Option<String> {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let boundary = i == 0 || !b[i - 1].is_ascii_alphanumeric();
        if boundary
            && b[i..].starts_with(b"10.")
            && let Some(d) = doi_at(text, i)
        {
            return Some(d);
        }
        i += 1;
    }
    None
}

fn doi_at(text: &str, start: usize) -> Option<String> {
    let b = text.as_bytes();
    let mut j = start + 3;
    let digits = j;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    let reg = &text[digits..j];
    if !(4..=9).contains(&reg.len()) || b.get(j) != Some(&b'/') {
        return None;
    }
    j += 1;
    let suffix = j;
    while j < b.len() && doi_char(b[j]) {
        j += 1;
    }
    let mut s = &text[suffix..j];
    while let Some(c) = s.chars().last() {
        if ".,;:!?)]}>\"'".contains(c) {
            s = &s[..s.len() - c.len_utf8()];
        } else {
            break;
        }
    }
    if s.is_empty() {
        return None;
    }
    Some(format!("10.{reg}/{s}"))
}

fn doi_char(c: u8) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            b'.' | b'/'
                | b'_'
                | b'-'
                | b'('
                | b')'
                | b':'
                | b';'
                | b'*'
                | b'#'
                | b'&'
                | b'='
                | b'?'
                | b'%'
                | b'+'
                | b'~'
                | b'@'
                | b'!'
                | b'$'
                | b','
                | b'\''
                | b'['
                | b']'
        )
}

/// The first arXiv id: the word `arXiv`, then within 80 characters an id of the new style
/// (`2401.00001`, a version dropped) or the old style (`cs/0102001`).
pub(crate) fn find_arxiv(texts: &[&str]) -> Option<String> {
    texts.iter().find_map(|t| arxiv_in(t))
}

fn arxiv_in(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let mut from = 0;
    while let Some(p) = lower[from..].find("arxiv") {
        let p = from + p;
        // The window ends on a char boundary, so accented text after the word cannot panic.
        let end = lower.floor_char_boundary((p + 5 + 80).min(lower.len()));
        let window = &lower[p + 5..end];
        if let Some(id) = arxiv_id_in(window) {
            return Some(id);
        }
        from = p + 5;
    }
    None
}

fn arxiv_id_in(window: &str) -> Option<String> {
    let b = window.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            if let Some(end) = new_style_end(window, i) {
                return Some(window[i..end].to_string());
            }
            if i > 0
                && b[i - 1] == b'/'
                && i + 7 <= b.len()
                && b[i..i + 7].iter().all(|c| c.is_ascii_digit())
            {
                return Some(window[i..i + 7].to_string());
            }
        }
        i += 1;
    }
    None
}

/// Four digits, a dot, then four or five digits; the end offset of that run.
fn new_style_end(window: &str, start: usize) -> Option<usize> {
    let b = window.as_bytes();
    let mut j = start;
    let mut n = 0;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
        n += 1;
    }
    if n != 4 || b.get(j) != Some(&b'.') {
        return None;
    }
    j += 1;
    let mut m = 0;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
        m += 1;
    }
    (4..=5).contains(&m).then_some(j)
}

/// The first ISBN: after the word `ISBN`, or a bare 978/979 run whose check digit is right.
pub(crate) fn find_isbn(texts: &[&str]) -> Option<String> {
    texts.iter().find_map(|t| isbn_in(t))
}

fn isbn_in(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let mut from = 0;
    while let Some(p) = lower[from..].find("isbn") {
        // `p` is relative to `from`, so it must be moved to an absolute offset; the window is
        // taken from the lower-cased text at its own offsets (a lower-casing can change the
        // byte length), and ends on a char boundary, so accented text cannot panic.
        let p = from + p;
        let start = p + 4;
        let end = lower.floor_char_boundary((start + 40).min(lower.len()));
        if let Some(s) = isbn_candidate(&lower[start..end]) {
            return Some(s);
        }
        from = start;
    }
    isbn_bare(text)
}

fn isbn_bare(text: &str) -> Option<String> {
    let b = text.as_bytes();
    let mut i = 0;
    while i + 3 <= b.len() {
        if (b[i..i + 3] == *b"978" || b[i..i + 3] == *b"979")
            && (i == 0 || !b[i - 1].is_ascii_alphanumeric())
            && let Some(s) = isbn_candidate(&text[i..])
        {
            return Some(s);
        }
        i += 1;
    }
    None
}

/// From a digit run: digits with `-` and ` ` separators and a final `X`, as an ISBN-13 (978 or
/// 979 prefix, check digit right) or an ISBN-10; kept as written, spaces turned into hyphens.
fn isbn_candidate(window: &str) -> Option<String> {
    let b = window.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit()
            && let Some(s) = isbn_at(window, i)
        {
            return Some(s);
        }
        i += 1;
    }
    None
}

fn isbn_at(window: &str, start: usize) -> Option<String> {
    let b = window.as_bytes();
    let mut j = start;
    let mut token = String::new();
    let mut plain = String::new();
    while j < b.len() && token.len() < 25 {
        let c = b[j] as char;
        if c.is_ascii_digit() {
            token.push(c);
            plain.push(c);
            j += 1;
        } else if c == '-' || c == ' ' {
            let next_digit = b.get(j + 1).is_some_and(|k| k.is_ascii_digit());
            if plain.is_empty() || !next_digit {
                break;
            }
            token.push('-');
            j += 1;
        } else if plain.len() == 9 && matches!(c, 'X' | 'x') {
            token.push('X');
            plain.push('X');
            break;
        } else {
            break;
        }
    }
    let token = token.trim_end_matches('-').to_string();
    if plain.len() == 13
        && (plain.starts_with("978") || plain.starts_with("979"))
        && plain.bytes().all(|c| c.is_ascii_digit())
        && isbn13_ok(&plain)
    {
        return Some(token);
    }
    if plain.len() == 10
        && plain.bytes().all(|c| c.is_ascii_digit() || c == b'X')
        && isbn10_ok(&plain)
    {
        return Some(token);
    }
    None
}

fn isbn13_ok(plain: &str) -> bool {
    plain.bytes().enumerate().fold(0u32, |sum, (i, c)| {
        sum + u32::from(c - b'0') * if i % 2 == 0 { 1 } else { 3 }
    }) % 10
        == 0
}

fn isbn10_ok(plain: &str) -> bool {
    plain.bytes().enumerate().fold(0u32, |sum, (i, c)| {
        let v = if c == b'X' { 10 } else { u32::from(c - b'0') };
        sum + v * (10 - i as u32)
    }) % 11
        == 0
}

#[cfg(test)]
mod tests {
    use super::{find_arxiv, find_isbn};

    #[test]
    fn two_isbn_words_without_a_number_terminate() {
        // The keyword offset used to be read as an absolute one, so the scan bounced
        // between two matches forever; it must now end with no ISBN.
        assert_eq!(find_isbn(&["ISBN ISBN none"]), None);
        assert_eq!(find_isbn(&["isbn isbn isbn isbn none"]), None);
    }

    #[test]
    fn the_keyword_window_starts_at_the_number_after_a_length_change() {
        // 'İ' lowercases to two characters, so the offset of the keyword in the lower-cased
        // text is longer than in the original; the window must still start at the number.
        // The bare scan cannot save it here: the 'x' before 978 is not a word boundary.
        let text = "İİİİİ ISBN x978-3-16-148410-0";
        assert_eq!(find_isbn(&[text]).as_deref(), Some("978-3-16-148410-0"));
    }

    #[test]
    fn accented_text_after_a_keyword_does_not_panic() {
        // A window cut inside a multi-byte character used to panic; it now stops at a
        // boundary and finds nothing.
        let arxiv = format!("arXiv {}", "é".repeat(60));
        assert_eq!(find_arxiv(&[arxiv.as_str()]), None);
        let isbn = format!("ISBN {}", "é".repeat(30));
        assert_eq!(find_isbn(&[isbn.as_str()]), None);
        // Accented text before the id does not stop the find.
        let ok = "arXiv café 2401.00001 v2".to_string();
        assert_eq!(find_arxiv(&[ok.as_str()]).as_deref(), Some("2401.00001"));
    }

    #[test]
    fn a_wrong_check_digit_is_not_an_isbn() {
        // 978-3-030-12345-1 and 0-306-40615-2 are valid; a changed digit or a wrong X is not.
        assert_eq!(
            find_isbn(&["ISBN 978-3-030-12345-1"]).as_deref(),
            Some("978-3-030-12345-1")
        );
        assert_eq!(find_isbn(&["ISBN 978-3-030-12345-2"]), None);
        assert_eq!(find_isbn(&["Call 978-3-030-12345-2 any time"]), None);
        assert_eq!(
            find_isbn(&["ISBN 0-306-40615-2"]).as_deref(),
            Some("0-306-40615-2")
        );
        assert_eq!(find_isbn(&["ISBN 0-306-40615X"]), None);
        assert_eq!(
            find_isbn(&["ISBN 0-306-40611X"]).as_deref(),
            Some("0-306-40611X")
        );
    }
}
