//! The word-address lexer of posted programs (RS-274 / ISO 6983): comment
//! splitting and block tokens, shared by the multi-axis program reader and
//! by the checks. Source: our own design; the word syntax is RS-274.

use crate::error::Error;

/// Splits a block into its code and its `( )` / `;` comments.
pub fn split_comments(raw: &str) -> (String, Vec<String>) {
    let mut code = String::new();
    let mut comments = Vec::new();
    let mut cur: Option<String> = None;
    for (k, ch) in raw.char_indices() {
        match (&mut cur, ch) {
            (None, '(') => cur = Some(String::new()),
            (Some(c), ')') => {
                comments.push(std::mem::take(c));
                cur = None;
            }
            (Some(c), _) => c.push(ch),
            (None, ';') => {
                comments.push(raw[k + 1..].to_string());
                break;
            }
            (None, _) => code.push(ch),
        }
    }
    (code, comments)
}

/// Word-address tokens of a block (letter, value). `%`, `/` and spaces are
/// skipped; O and N words are returned like any word.
pub fn words(code: &str) -> Result<Vec<(char, f64)>, Error> {
    let mut out = Vec::new();
    let mut chars = code.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() || c == '%' || c == '/' {
            continue;
        }
        if !c.is_ascii_alphabetic() {
            return Err(Error::Program(format!("unexpected character {c:?}")));
        }
        let mut num = String::new();
        while let Some(&n) = chars.peek() {
            if n.is_ascii_digit() || n == '.' || n == '-' || n == '+' {
                num.push(n);
                chars.next();
            } else if n == ' ' && num.is_empty() {
                chars.next();
            } else {
                break;
            }
        }
        let v: f64 = num
            .parse()
            .map_err(|_| Error::Program(format!("bad number {num:?} after {c}")))?;
        out.push((c.to_ascii_uppercase(), v));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "nc_tests.rs"]
mod tests;
