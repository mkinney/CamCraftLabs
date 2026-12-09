//! Extraction of serde type shapes from Rust source text. Our own design
//! (CamCraftLabs#116); it reads source, it does not compile or run it.

use serde::Serialize;
use sha2::{Digest, Sha256};

/// One saved type and the hash of its normalised shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeShape {
    pub file: String,
    pub name: String,
    pub kind: String,
    pub hash: String,
}

/// One serde item the extractor could not read. It is reported in the
/// comparison, never dropped silently.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkippedItem {
    pub file: String,
    pub line: usize,
    pub reason: String,
}

/// The shapes of one file and the items of it that could not be read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileShapes {
    pub shapes: Vec<TypeShape>,
    pub skipped: Vec<SkippedItem>,
}

/// Extracts every top-level struct or enum that derives Serialize or
/// Deserialize from one Rust file, and records what it could not read.
/// Only column-0 attributes mark a top-level item, so a serde type inside
/// an inner module is left to that module.
pub fn extract_items(file: &str, text: &str) -> FileShapes {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = FileShapes::default();
    let mut index = 0;
    while index < lines.len() {
        if !lines[index].starts_with("#[") {
            index += 1;
            continue;
        }
        let (attrs, next) = attribute_block(&lines, index);
        if !attrs.iter().any(|attr| is_serde_derive(attr)) {
            index = next.max(index + 1);
            continue;
        }
        // A doc comment or a blank line may sit between the attributes
        // and the item header; the header is the first real line after.
        let mut header_line = next;
        while header_line < lines.len() {
            let candidate = lines[header_line].trim();
            if candidate.is_empty() || candidate.starts_with("//") {
                header_line += 1;
                continue;
            }
            break;
        }
        let header = lines.get(header_line).copied().unwrap_or("");
        match item_header(header) {
            Some((kind, name)) => match item_body(&lines, header_line) {
                Some(raw) => {
                    let canonical = canonical_shape(&attrs, &raw);
                    out.shapes.push(TypeShape {
                        file: file.to_string(),
                        name: name.clone(),
                        kind: kind.to_string(),
                        hash: sha256_hex(canonical.as_bytes()),
                    });
                }
                None => out.skipped.push(SkippedItem {
                    file: file.to_string(),
                    line: index + 1,
                    reason: "serde derive with an item body that is never closed".to_string(),
                }),
            },
            None => out.skipped.push(SkippedItem {
                file: file.to_string(),
                line: index + 1,
                reason: "serde derive with no item header after it".to_string(),
            }),
        }
        index = header_line.max(index + 1);
    }
    out
}

/// Extracts every top-level struct or enum that derives Serialize or
/// Deserialize from one Rust file.
pub fn extract_file(file: &str, text: &str) -> Vec<TypeShape> {
    extract_items(file, text).shapes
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
    if header.contains('{') {
        if header.contains('}') {
            return Some(header.to_string());
        }
        return item_until(lines, start, |line| line == "}");
    }
    if header.contains('(') {
        // A tuple struct closed by `);`, possibly on its own line.
        return item_until(lines, start, |line| line.trim().ends_with(");"));
    }
    None
}

fn item_until(lines: &[&str], start: usize, closes: impl Fn(&str) -> bool) -> Option<String> {
    let header = lines.get(start)?.trim_end();
    let mut end = start + 1;
    while end < lines.len() && !closes(lines[end]) {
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
