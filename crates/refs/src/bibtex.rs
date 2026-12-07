// BibTeX reader for the fields a citation needs; written from the public BibTeX format description (Patashnik, "BibTeXing", 1988).
use std::collections::BTreeMap;

/// One BibTeX entry: type (lower case), cite key, fields (names lower case).
#[derive(Debug, PartialEq)]
pub struct Entry {
    pub kind: String,
    pub key: String,
    pub fields: BTreeMap<String, String>,
}

/// Parse a `.bib` text. `@string`, `@comment` and `@preamble` are skipped. Text outside entries is ignored.
pub fn parse(text: &str) -> Result<Vec<Entry>, String> {
    let c: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    let mut macros: BTreeMap<String, String> = BTreeMap::new();
    while i < c.len() {
        if c[i] != '@' {
            i += 1;
            continue;
        }
        i += 1;
        let start = i;
        while i < c.len() && c[i].is_ascii_alphabetic() {
            i += 1;
        }
        let kind: String = c[start..i].iter().collect::<String>().to_lowercase();
        skip_ws(&c, &mut i);
        let close = match c.get(i) {
            Some('{') => '}',
            Some('(') => ')',
            // An '@' that opens no entry (an e-mail address in a comment, say) is text outside entries.
            _ => continue,
        };
        i += 1;
        if kind == "string" {
            // @string{name = value}: remember the value so that a bare word in a later field expands to it.
            let ns = i;
            while i < c.len() && c[i] != '=' && c[i] != close {
                i += 1;
            }
            let name: String = c[ns..i].iter().collect::<String>().trim().to_lowercase();
            if c.get(i) != Some(&'=') {
                return Err(format!("@string {name}: no '='"));
            }
            i += 1;
            let v = value(&c, &mut i, close, &name, &macros)?;
            macros.insert(name, v);
            skip_balanced(&c, &mut i)?;
            continue;
        }
        if matches!(kind.as_str(), "comment" | "preamble") {
            skip_balanced(&c, &mut i)?;
            continue;
        }
        let ks = i;
        while i < c.len() && c[i] != ',' && c[i] != close {
            i += 1;
        }
        let key: String = c[ks..i].iter().collect::<String>().trim().to_string();
        let mut fields = BTreeMap::new();
        loop {
            skip_ws(&c, &mut i);
            match c.get(i) {
                None => return Err(format!("entry {key}: unexpected end of file")),
                Some(',') => i += 1,
                Some(&ch) if ch == close => {
                    i += 1;
                    break;
                }
                Some(_) => {
                    let ns = i;
                    while i < c.len() && c[i] != '=' && c[i] != ',' && c[i] != close {
                        i += 1;
                    }
                    let name: String = c[ns..i].iter().collect::<String>().trim().to_lowercase();
                    if c.get(i) != Some(&'=') {
                        return Err(format!("entry {key}: field '{name}' has no '='"));
                    }
                    i += 1;
                    let v = value(&c, &mut i, close, &key, &macros)?;
                    fields.insert(name, v);
                }
            }
        }
        out.push(Entry { kind, key, fields });
    }
    Ok(out)
}

fn skip_ws(c: &[char], i: &mut usize) {
    while *i < c.len() && c[*i].is_whitespace() {
        *i += 1;
    }
}

/// Skip to the end of a `@string(...)`-style block, counting braces only.
fn skip_balanced(c: &[char], i: &mut usize) -> Result<(), String> {
    let mut depth = 1;
    while *i < c.len() {
        let ch = c[*i];
        *i += 1;
        if ch == '{' {
            depth += 1;
        } else if ch == '}' || ch == ')' && depth == 1 {
            depth -= 1;
            if depth == 0 {
                return Ok(());
            }
        }
    }
    Err("unbalanced braces".to_string())
}

/// A field value: pieces joined by '#': braced, quoted, or a bare word (a number or a macro name).
fn value(
    c: &[char],
    i: &mut usize,
    close: char,
    key: &str,
    macros: &BTreeMap<String, String>,
) -> Result<String, String> {
    let mut out = String::new();
    loop {
        skip_ws(c, i);
        match c.get(*i) {
            Some('{') => {
                *i += 1;
                let mut depth = 1;
                while *i < c.len() {
                    let ch = c[*i];
                    *i += 1;
                    if ch == '\\' && *i < c.len() {
                        out.push(ch);
                        out.push(c[*i]);
                        *i += 1;
                        continue;
                    }
                    if ch == '{' {
                        depth += 1;
                    } else if ch == '}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    out.push(ch);
                }
                if depth != 0 {
                    return Err(format!("entry {key}: unbalanced braces in a value"));
                }
            }
            Some('"') => {
                *i += 1;
                let mut depth = 0;
                loop {
                    let Some(&ch) = c.get(*i) else {
                        return Err(format!("entry {key}: unterminated quoted value"));
                    };
                    *i += 1;
                    if ch == '\\' && *i < c.len() {
                        out.push(ch);
                        out.push(c[*i]);
                        *i += 1;
                        continue;
                    }
                    if ch == '"' && depth == 0 {
                        break;
                    }
                    if ch == '{' {
                        depth += 1;
                    } else if ch == '}' {
                        depth -= 1;
                    }
                    out.push(ch);
                }
            }
            Some(_) => {
                let mut word = String::new();
                while *i < c.len()
                    && !matches!(c[*i], ',' | '#')
                    && c[*i] != close
                    && !c[*i].is_whitespace()
                {
                    word.push(c[*i]);
                    *i += 1;
                }
                match macros.get(&word.to_lowercase()) {
                    Some(m) => out.push_str(m),
                    None => out.push_str(&word),
                }
            }
            None => return Err(format!("entry {key}: unexpected end of file")),
        }
        skip_ws(c, i);
        if c.get(*i) == Some(&'#') {
            *i += 1;
        } else {
            return Ok(out);
        }
    }
}

/// Remove BibTeX markup from a value: braces, escaped `& % _ # $ { }`, and runs of white space.
pub fn clean(s: &str) -> String {
    let t = s
        .replace("\\{", "\u{1}")
        .replace("\\}", "\u{2}")
        .replace("\\&", "&")
        .replace("\\%", "%")
        .replace("\\_", "_")
        .replace("\\#", "#")
        .replace("\\$", "$")
        .replace(['{', '}'], "")
        .replace('\u{1}', "{")
        .replace('\u{2}', "}");
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}
