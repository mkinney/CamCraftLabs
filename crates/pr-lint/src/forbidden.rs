//! The scan of new Rust lines for the APIs AGENTS.md forbids outside tests
//! (the unwrap, expect and panic calls) and the allow attributes the
//! shift-left council counts as findings (CamCraftLabs#5 idea 1, #114). The
//! patterns are held as two fragments each, so that this source never holds a
//! full pattern and pr-lint passes its own check. Original design.

/// The forbidden patterns and the names the findings use, as
/// (fragment, fragment, name). The fragments are stored apart, and the name of
/// the panic pattern avoids the pattern's own text, so that this source never
/// holds a full pattern and pr-lint passes its own check.
const UNWRAP: (&str, &str, &str) = (".unwrap", "(", "unwrap() call");
const EXPECT: (&str, &str, &str) = (".expect", "(", "expect() call");
const PANIC: (&str, &str, &str) = ("panic!", "(", "panic macro call");
const ALLOW: (&str, &str, &str) = ("#", "[allow", "allow attribute");
const ALLOW_INNER: (&str, &str, &str) = ("#!", "[allow", "inner allow attribute");

const ALL: [(&str, &str, &str); 5] = [UNWRAP, EXPECT, PANIC, ALLOW, ALLOW_INNER];

/// The names the findings use, in the order of `ALL`.
pub fn names() -> Vec<&'static str> {
    ALL.iter().map(|(_, _, n)| *n).collect()
}

/// The names of the patterns a line holds.
pub fn tokens_in(line: &str) -> Vec<&'static str> {
    ALL.iter()
        .filter(|(a, b, _)| holds(line, a, b))
        .map(|(_, _, n)| *n)
        .collect()
}

/// True when the line holds fragment `a` with fragment `b` right after it.
fn holds(line: &str, a: &str, b: &str) -> bool {
    let mut from = 0;
    while let Some(i) = line[from..].find(a) {
        let start = from + i;
        if line[start + a.len()..].starts_with(b) {
            return true;
        }
        from = start + a.len();
    }
    false
}

/// The state the scanner carries from one line to the next.
#[derive(Debug, Default)]
struct Lex {
    /// Nesting depth of block comments.
    block: usize,
    /// Hash count of the raw string that is open, when one is open.
    raw: Option<usize>,
    /// True while an ordinary (non-raw) string is open.
    in_string: bool,
}

/// The lines of a file as code only: comments removed and string and char
/// contents blanked (the quotes stay), so that neither a comment nor a string
/// can fake an attribute or hide a brace. Block comments, raw strings and
/// ordinary strings may span lines, so the scanner carries state across the
/// file.
fn code_view(lines: &[&str]) -> Vec<String> {
    let mut lex = Lex::default();
    lines.iter().map(|line| code_line(line, &mut lex)).collect()
}

fn code_line(line: &str, lex: &mut Lex) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    let mut in_string = lex.in_string;
    // A backslash at the end of a line escapes the line break itself, so an
    // escape never carries over to the next line's first character.
    let mut escape = false;
    while i < chars.len() {
        let c = chars[i];
        if let Some(hashes) = lex.raw {
            if c == '"' {
                let mut k = i + 1;
                let mut seen = 0;
                while chars.get(k) == Some(&'#') {
                    seen += 1;
                    k += 1;
                }
                if seen == hashes {
                    lex.raw = None;
                    i = k;
                    continue;
                }
            }
            i += 1;
            continue;
        }
        if lex.block > 0 {
            if c == '*' && chars.get(i + 1) == Some(&'/') {
                lex.block -= 1;
                i += 2;
            } else if c == '/' && chars.get(i + 1) == Some(&'*') {
                lex.block += 1;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if in_string {
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                in_string = false;
                out.push('"');
                i += 1;
                continue;
            }
            out.push(' ');
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            break;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            lex.block += 1;
            i += 2;
            continue;
        }
        if c == '"' {
            if let Some(hashes) = raw_at(&chars, i) {
                lex.raw = Some(hashes);
            } else {
                in_string = true;
            }
            out.push('"');
            i += 1;
            continue;
        }
        if c == '\'' {
            // A char literal is `'\…'` or `'<any one char>'`, punctuation
            // included (`'"'`, `'{'`); a lifetime or label has no closing
            // quote right after its first char.
            let next = chars.get(i + 1);
            let is_char = match next {
                Some('\\') => true,
                Some(n) if *n != '\'' => chars.get(i + 2) == Some(&'\''),
                _ => false,
            };
            out.push('\'');
            i += 1;
            if is_char {
                i = char_body(&chars, i, &mut out);
            }
            continue;
        }
        out.push(c);
        i += 1;
    }
    lex.in_string = in_string;
    out
}

/// Copies a char literal body up to its closing quote, blanking the content.
/// Returns the index after the closing quote.
fn char_body(chars: &[char], mut i: usize, out: &mut String) -> usize {
    let mut escape = false;
    while i < chars.len() {
        let c = chars[i];
        if escape {
            escape = false;
        } else if c == '\\' {
            escape = true;
        } else if c == '\'' {
            out.push('\'');
            return i + 1;
        }
        out.push(' ');
        i += 1;
    }
    i
}

/// The hash count of a raw string that starts at the quote `i`, or `None`
/// when the quote opens an ordinary string. The `r` (or `b` and `r`) before
/// the hashes marks a raw string.
fn raw_at(chars: &[char], i: usize) -> Option<usize> {
    let mut hashes = 0;
    let mut j = i;
    while j > 0 && chars[j - 1] == '#' {
        hashes += 1;
        j -= 1;
    }
    if j == 0 || chars[j - 1] != 'r' {
        return None;
    }
    let before = j - 1;
    if before > 0 {
        let p = chars[before - 1];
        if (p.is_alphanumeric() || p == '_') && p != 'b' {
            return None;
        }
    }
    Some(hashes)
}

/// The 1-based inclusive line ranges that are test code: the items marked with
/// a test attribute (a `#[cfg(test)]` module or a `#[test]` function) and all
/// their lines. A file whose path marks it as a test (a `tests/` directory, a
/// `*_tests.rs` name) is skipped by the caller, so a module declaration whose
/// body sits in another file needs no span here.
pub fn test_spans(content: &str) -> Vec<(usize, usize)> {
    let lines: Vec<&str> = content.lines().collect();
    let view = code_view(&lines);
    let mut spans = Vec::new();
    let mut attr: Option<usize> = None;
    for (idx, v) in view.iter().enumerate() {
        let t = v.trim();
        match attr {
            None => {
                if t.contains("#[cfg(test") || t.contains("#[test") {
                    // The item may sit on the same line, after the attribute.
                    let mut rest = t;
                    while let Some(x) = strip_attribute(rest) {
                        rest = x;
                    }
                    if rest.is_empty() {
                        attr = Some(idx);
                    } else {
                        spans.push((idx + 1, item_end(&view, idx) + 1));
                    }
                }
            }
            Some(start) => {
                if t.is_empty() || t.starts_with("//") || t.starts_with("#[") || t.starts_with("#!")
                {
                    continue;
                }
                spans.push((start + 1, item_end(&view, idx) + 1));
                attr = None;
            }
        }
    }
    spans
}

/// The line with one leading `#[...]` attribute removed, or `None` when the
/// line does not start with one.
fn strip_attribute(t: &str) -> Option<&str> {
    let rest = t.strip_prefix("#[")?;
    let end = rest.find(']')?;
    Some(rest[end + 1..].trim_start())
}

/// The 0-based last line of the item that starts at or after `from`: the line
/// of its first `{`, matched to its closing `}`, or, when the item has no body
/// (a module declaration), that line itself.
fn item_end(view: &[String], from: usize) -> usize {
    for (n, line) in view.iter().enumerate().skip(from) {
        if line.contains('{') {
            return block_end(view, n);
        }
        if line.contains(';') {
            return n;
        }
    }
    view.len().saturating_sub(1)
}

/// The 0-based line where the brace block opened at or after `from` closes.
fn block_end(view: &[String], from: usize) -> usize {
    let mut depth = 0i64;
    for (n, line) in view.iter().enumerate().skip(from) {
        for c in line.chars() {
            if c == '{' {
                depth += 1;
            } else if c == '}' {
                depth -= 1;
            }
        }
        if depth <= 0 {
            return n;
        }
    }
    view.len().saturating_sub(1)
}

#[cfg(test)]
#[path = "forbidden_tests.rs"]
mod forbidden_tests;
