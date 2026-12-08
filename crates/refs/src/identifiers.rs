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
        let window = &lower[p + 5..(p + 5 + 80).min(lower.len())];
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
        let window = &text[p + 4..(p + 4 + 40).min(text.len())];
        if let Some(s) = isbn_candidate(window) {
            return Some(s);
        }
        from = p + 4;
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
