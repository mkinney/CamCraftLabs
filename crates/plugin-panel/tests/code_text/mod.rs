//! Finds user-visible text in a plugin's Rust source (CamCraftLabs#711), for the test of each
//! plugin that has a text catalog: every string literal that reads as words must be a text of
//! the catalog, not of the code. A plugin's test takes this file with `#[path]`.
//!
//! What it cannot see: one word in lower case (`"face"`), which looks the same as a key.
//! Provenance: our own code.

use std::path::{Path, PathBuf};

/// The string literals of `source` outside comments, each with its line number. Escapes stay as
/// they are written, except that `\"` does not end a literal.
pub fn literals(source: &str) -> Vec<(usize, String)> {
    let c: Vec<char> = source.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let mut out = Vec::new();
    let (mut i, mut line) = (0, 1);
    while i < c.len() {
        let start = i;
        match (c[i], at(i + 1)) {
            ('/', '/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            ('/', '*') => {
                i += 2;
                let mut depth = 1;
                while i < c.len() && depth > 0 {
                    match (c[i], at(i + 1)) {
                        ('/', '*') => {
                            depth += 1;
                            i += 2;
                        }
                        ('*', '/') => {
                            depth -= 1;
                            i += 2;
                        }
                        _ => i += 1,
                    }
                }
            }
            // A char literal; a lifetime (`'a`) has no closing quote there.
            ('\'', '\\') => {
                i += 3;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
                i += 1;
            }
            ('\'', _) if at(i + 2) == '\'' => i += 3,
            // A raw string (also byte/C prefixes br and cr): r"..." or r#"..."#; a name that ends in r is not one.
            ('r', '"' | '#')
                if i == 0
                    || !(c[i - 1].is_alphanumeric() || c[i - 1] == '_')
                    || (matches!(c[i - 1], 'b' | 'c')
                        && (i == 1 || !(c[i - 2].is_alphanumeric() || c[i - 2] == '_'))) =>
            {
                let hashes = c[i + 1..].iter().take_while(|h| **h == '#').count();
                i += 1 + hashes;
                if at(i) == '"' {
                    i += 1;
                    let from = i;
                    let closes = |k: usize| c[k] == '"' && (1..=hashes).all(|h| at(k + h) == '#');
                    while i < c.len() && !closes(i) {
                        i += 1;
                    }
                    out.push((line, c[from..i].iter().collect()));
                    i += 1 + hashes;
                }
            }
            ('"', _) => {
                i += 1;
                let from = i;
                while i < c.len() && c[i] != '"' {
                    i += if c[i] == '\\' { 2 } else { 1 };
                }
                out.push((line, c[from..i.min(c.len())].iter().collect()));
                i += 1;
            }
            _ => i += 1,
        }
        line += c[start..i.min(c.len())]
            .iter()
            .filter(|x| **x == '\n')
            .count();
    }
    out
}

/// True when `literal`, without its `{...}` placeholders, reads as words: two letters in a row
/// and a space, or a first letter that is a capital with a small one after it.
pub fn reads_as_text(literal: &str) -> bool {
    let mut bare = String::new();
    let mut depth = 0usize;
    let mut chars = literal.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if depth == 0 && chars.peek() == Some(&'{') => {
                chars.next();
            }
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => bare.push(c),
            _ => {}
        }
    }
    let letters: Vec<char> = bare.chars().collect();
    let word = letters
        .windows(2)
        .any(|w| w[0].is_alphabetic() && w[1].is_alphabetic());
    let title = matches!(letters.as_slice(), [a, b, ..] if a.is_uppercase() && b.is_lowercase());
    title || (word && bare.contains(' '))
}

/// The Rust files under `dir`, without the catalogs (`text/`) and the packaging programs (`bin/`).
pub fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for entry in std::fs::read_dir(&d).expect("source folder") {
            let path = entry.expect("entry").path();
            let name = path.file_name().unwrap_or_default();
            if path.is_dir() && name != "text" && name != "bin" {
                todo.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::literals;

    #[test]
    fn nested_comments_cannot_invent_or_hide_catalog_text() {
        let source = concat!(
            "/* outer\n",
            "   /* nested /* deeper */ end */\n",
            "   \"Ignored words\" and an unmatched quote: \"\n",
            "*/\n",
            "say(\"Visible words\");\n",
            "/* another /* nested */ \"Ignored again\" */\n",
            "say(r#\"Another visible text\"#);\n",
        );
        assert_eq!(
            literals(source),
            vec![
                (5, "Visible words".into()),
                (7, "Another visible text".into())
            ]
        );
    }
}
