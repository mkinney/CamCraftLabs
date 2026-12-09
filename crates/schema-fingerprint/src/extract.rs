//! Extraction of serde type shapes from Rust source text. Our own design
//! (CamCraftLabs#116); it reads source, it does not compile or run it.

use sha2::{Digest, Sha256};

/// One saved type and the hash of its normalised shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeShape {
    pub file: String,
    pub name: String,
    pub kind: String,
    pub hash: String,
}

/// Extracts every top-level struct or enum that derives Serialize or
/// Deserialize from one Rust file.
pub fn extract_file(file: &str, text: &str) -> Vec<TypeShape> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index].trim();
        if line.is_empty() || line.starts_with("//") {
            index += 1;
            continue;
        }
        if line.starts_with("#[") {
            let (attrs, next) = attribute_block(&lines, index);
            if let Some((kind, name)) = item_header(lines.get(next).copied().unwrap_or(""))
                && attrs.iter().any(|attr| is_serde_derive(attr))
                && let Some(raw) = item_body(&lines, next)
            {
                let canonical = canonical_shape(&attrs, &raw);
                out.push(TypeShape {
                    file: file.to_string(),
                    name: name.clone(),
                    kind: kind.to_string(),
                    hash: sha256_hex(canonical.as_bytes()),
                });
            }
            index = next.max(index + 1);
            continue;
        }
        index += 1;
    }
    out
}

/// Hashes one canonical shape text.
pub fn shape_hash(text: &str) -> String {
    sha256_hex(text.as_bytes())
}

fn is_serde_derive(attr: &str) -> bool {
    let Some(start) = attr.find("derive(") else {
        return false;
    };
    let traits = &attr[start + "derive(".len()..];
    let Some(end) = traits.rfind(')') else {
        return false;
    };
    let traits = &traits[..end];
    traits.split(',').any(|trait_name| {
        matches!(
            trait_name.trim(),
            "Serialize" | "Deserialize" | "serde::Serialize" | "serde::Deserialize"
        )
    })
}

fn attribute_block(lines: &[&str], start: usize) -> (Vec<String>, usize) {
    let mut attrs = Vec::new();
    let mut incomplete = false;
    let mut index = start;
    while index < lines.len() {
        let line = lines[index].trim();
        if line.starts_with("#[") {
            attrs.push(line.to_string());
            index += 1;
            incomplete = !attribute_complete(&attrs.join("\n"));
            continue;
        }
        if incomplete && !line.is_empty() {
            // A continued attribute line is part of the block until its
            // closing bracket, even when rustfmt puts it on its own line.
            attrs.push(line.to_string());
            index += 1;
            incomplete = !attribute_complete(&attrs.join("\n"));
            continue;
        }
        if attrs.is_empty() {
            break;
        }
        break;
    }
    (attrs, index)
}

fn attribute_complete(text: &str) -> bool {
    let mut parens = 0_i32;
    let mut brackets = 0_i32;
    let mut braces = 0_i32;
    let mut in_string = false;
    let mut escaped = false;
    for ch in text.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '(' => parens += 1,
            ')' => parens -= 1,
            '[' => brackets += 1,
            ']' => brackets -= 1,
            '{' => braces += 1,
            '}' => braces -= 1,
            _ => {}
        }
    }
    parens <= 0 && brackets <= 0 && braces <= 0 && text.contains(']')
}

fn item_header(line: &str) -> Option<(&'static str, String)> {
    let line = strip_visibility(line.trim());
    for (keyword, kind) in [("struct ", "struct"), ("enum ", "enum")] {
        if let Some(rest) = line.strip_prefix(keyword) {
            let name: String = rest
                .chars()
                .take_while(|ch| !ch.is_whitespace() && !matches!(ch, '{' | '(' | ';' | '<'))
                .collect();
            if !name.is_empty() {
                return Some((kind, name));
            }
        }
    }
    None
}

fn strip_visibility(line: &str) -> &str {
    let mut line = line.trim();
    loop {
        let next = line
            .strip_prefix("pub(crate) ")
            .or_else(|| line.strip_prefix("pub(super) "))
            .or_else(|| line.strip_prefix("pub "))
            .map(str::trim_start);
        match next {
            Some(stripped) => line = stripped,
            None => return line,
        }
    }
}

fn item_body(lines: &[&str], start: usize) -> Option<String> {
    let header = lines.get(start)?.trim_end();
    if header.ends_with(';') {
        return Some(header.to_string());
    }
    if header.contains('{') && header.contains('}') {
        return Some(header.to_string());
    }
    let mut end = start + 1;
    while end < lines.len() && lines[end] != "}" {
        end += 1;
    }
    if end == lines.len() {
        return None;
    }
    let mut body = Vec::with_capacity(end - start + 1);
    body.push(strip_visibility(header));
    body.extend_from_slice(&lines[start + 1..=end]);
    Some(body.join("\n"))
}

fn canonical_shape(attrs: &[String], body: &str) -> String {
    let mut text = String::new();
    for attr in attrs {
        text.push_str(attr);
        text.push('\n');
    }
    let body = strip_comments(body);
    for line in body.lines() {
        text.push_str(strip_visibility(line.trim()));
        text.push('\n');
    }
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    remove_commas_before_close(&collapsed)
}

fn remove_commas_before_close(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    let mut escaped = false;
    while let Some(ch) = chars.next() {
        if in_string {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_string = true;
                out.push(ch);
            }
            ',' => {
                let mut next = chars.peek().copied();
                while next == Some(' ') {
                    chars.next();
                    next = chars.peek().copied();
                }
                if next != Some('}') {
                    out.push(ch);
                }
            }
            _ => out.push(ch),
        }
    }
    out
}

fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    let mut escaped = false;
    while let Some(ch) = chars.next() {
        if in_string {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_string = true;
                out.push(ch);
            }
            '/' => match chars.peek().copied() {
                Some('/') => {
                    for next in chars.by_ref() {
                        if next == '\n' {
                            out.push('\n');
                            break;
                        }
                    }
                }
                Some('*') => {
                    chars.next();
                    let mut previous = '\0';
                    for next in chars.by_ref() {
                        if previous == '*' && next == '/' {
                            break;
                        }
                        previous = next;
                    }
                    out.push(' ');
                }
                _ => out.push(ch),
            },
            _ => out.push(ch),
        }
    }
    out
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
