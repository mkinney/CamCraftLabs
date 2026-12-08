// PDF text extraction: the content-stream operators that show text (Tj, TJ, ' and "), the
// font's ToUnicode CMap where the PDF has one, and the cp1252 and UTF decodings of the bytes;
// written from the public PDF specification (ISO 32000-1) and the public cp1252 and Unicode
// code tables; CamCraftLabs#20. No code copied.

use std::collections::BTreeMap;

use crate::cmap::CMap;
use crate::cmap::utf16be_units;
use crate::pdf::Obj;
use crate::pdfparse::{is_delim, parse_hex_string, parse_literal_string, parse_name, skip_ws};

/// A font of a page: composite (Type0) fonts hold two-byte codes, simple fonts one byte.
pub struct Font {
    pub type0: bool,
    pub tounicode: Option<CMap>,
}

/// Decode text bytes: a UTF-16 byte order mark, else UTF-8 when it is valid, else cp1252.
pub fn decode_text_bytes(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return String::from_utf16_lossy(&utf16be_units(rest));
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = utf16be_units(rest)
            .into_iter()
            .map(|u| u.swap_bytes())
            .collect();
        return String::from_utf16_lossy(&units);
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|&b| cp1252(b)).collect(),
    }
}

/// The text of one content stream: every shown string, a newline for each move to a new line.
pub fn text_of_stream(content: &[u8], fonts: &BTreeMap<String, Font>) -> String {
    let mut ex = Extractor {
        fonts,
        font: None,
        out: String::new(),
        pending_space: false,
    };
    let mut ops: Vec<Item> = Vec::new();
    let mut i = 0;
    while i < content.len() {
        skip_ws(content, &mut i);
        if i >= content.len() {
            break;
        }
        let c = content[i];
        match c {
            b'%' => {
                while i < content.len() && content[i] != b'\n' && content[i] != b'\r' {
                    i += 1;
                }
            }
            b'(' => {
                if let Ok(Obj::Str(s)) = parse_literal_string(content, &mut i) {
                    ops.push(Item::Str(s));
                }
            }
            b'<' if content.get(i + 1) == Some(&b'<') => {
                let mut j = i;
                if crate::pdfparse::parse_value(content, &mut j, 0).is_ok() {
                    i = j;
                } else {
                    i += 2;
                }
            }
            b'<' => {
                if let Ok(Obj::Str(s)) = parse_hex_string(content, &mut i) {
                    ops.push(Item::Str(s));
                }
            }
            b'[' => ops.push(parse_item_array(content, &mut i)),
            b'/' => {
                if let Ok(Obj::Name(n)) = parse_name(content, &mut i) {
                    ops.push(Item::Name(n));
                }
            }
            b'0'..=b'9' | b'+' | b'-' | b'.' => {
                if let Ok(Obj::Num(n)) = crate::pdfparse::parse_value(content, &mut i, 0) {
                    ops.push(Item::Num(n));
                } else {
                    // A lone sign or dot is not a number: skip the byte, never spin on it.
                    i += 1;
                }
            }
            b'B' if content[i..].starts_with(b"BI")
                && content.get(i + 2).is_none_or(|&d| is_delim(d)) =>
            {
                if !skip_inline_image(content, &mut i) {
                    break;
                }
            }
            _ => {
                let start = i;
                while i < content.len()
                    && (content[i].is_ascii_alphanumeric()
                        || matches!(content[i], b'*' | b'\'' | b'"'))
                {
                    i += 1;
                }
                if i > start {
                    let op = String::from_utf8_lossy(&content[start..i]).into_owned();
                    execute(&op, &ops, &mut ex);
                    ops.clear();
                } else {
                    i += 1;
                }
            }
        }
    }
    ex.out
}

enum Item {
    Num(f64),
    Str(Vec<u8>),
    Name(String),
    Arr(Vec<Item>),
}

fn parse_item_array(content: &[u8], i: &mut usize) -> Item {
    *i += 1;
    let mut out = Vec::new();
    loop {
        skip_ws(content, i);
        match content.get(*i) {
            None => break,
            Some(b']') => {
                *i += 1;
                break;
            }
            Some(b'(') => {
                if let Ok(Obj::Str(s)) = parse_literal_string(content, i) {
                    out.push(Item::Str(s));
                }
            }
            Some(b'<') => {
                if let Ok(Obj::Str(s)) = parse_hex_string(content, i) {
                    out.push(Item::Str(s));
                }
            }
            Some(c) if c.is_ascii_digit() || *c == b'.' || *c == b'-' || *c == b'+' => {
                if let Ok(Obj::Num(n)) = crate::pdfparse::parse_value(content, i, 0) {
                    out.push(Item::Num(n));
                } else {
                    // A lone sign or dot is not a number: skip the byte, never spin on it.
                    *i += 1;
                }
            }
            _ => *i += 1,
        }
    }
    Item::Arr(out)
}

/// Skip an inline image, from its `BI` to the `EI` that ends it; false when neither is found.
fn skip_inline_image(content: &[u8], i: &mut usize) -> bool {
    let Some(id) = find_word(content, b"ID", *i + 2) else {
        return false;
    };
    let mut k = id + 2;
    while k < content.len() && content[k] != b'\n' && content[k] != b'\r' {
        k += 1;
    }
    let Some(ei) = find_word(content, b"EI", k) else {
        return false;
    };
    *i = ei + 2;
    true
}

/// The offset of `w` at or after `from`, between delimiters.
fn find_word(content: &[u8], w: &[u8], from: usize) -> Option<usize> {
    (from..content.len().saturating_sub(w.len())).find(|&p| {
        content[p..].starts_with(w)
            && content.get(p.wrapping_sub(1)).is_none_or(|&d| is_delim(d))
            && content.get(p + w.len()).is_none_or(|&d| is_delim(d))
    })
}

struct Extractor<'f> {
    fonts: &'f BTreeMap<String, Font>,
    font: Option<&'f Font>,
    out: String,
    pending_space: bool,
}

impl Extractor<'_> {
    fn newline(&mut self) {
        if !self.out.is_empty() && !self.out.ends_with('\n') {
            self.out.push('\n');
        }
    }

    fn show(&mut self, bytes: &[u8]) {
        if self.pending_space {
            self.out.push(' ');
            self.pending_space = false;
        }
        if bytes.is_empty() {
            return;
        }
        match self.font {
            Some(f) if f.type0 => {
                for chunk in bytes.chunks(2) {
                    if chunk.len() < 2 {
                        break;
                    }
                    let code = u16::from_be_bytes([chunk[0], chunk[1]]);
                    match &f.tounicode {
                        Some(cm) => {
                            if let Some(s) = cm.get(code) {
                                self.out.push_str(s);
                            }
                        }
                        None => self.out.push_str(&String::from_utf16_lossy(&[code])),
                    }
                }
            }
            Some(f) => {
                for &b in bytes {
                    match &f.tounicode {
                        Some(cm) => {
                            if let Some(s) = cm.get(u16::from(b)) {
                                self.out.push_str(s);
                            }
                        }
                        None => self.out.push(cp1252(b)),
                    }
                }
            }
            None => self.out.push_str(&decode_text_bytes(bytes)),
        }
    }
}

fn execute(op: &str, ops: &[Item], ex: &mut Extractor<'_>) {
    match op {
        "Tf" => {
            let fonts = ex.fonts;
            ex.font = ops.iter().rev().find_map(|o| match o {
                Item::Name(n) => fonts.get(n.as_str()),
                _ => None,
            });
        }
        "Td" | "TD" | "Tm" | "T*" => ex.newline(),
        "Tj" => {
            if let Some(Item::Str(s)) = ops.last() {
                let s = s.clone();
                ex.show(&s);
            }
        }
        "'" | "\"" => {
            ex.newline();
            if let Some(Item::Str(s)) = ops.last() {
                let s = s.clone();
                ex.show(&s);
            }
        }
        "TJ" => {
            if let Some(Item::Arr(items)) = ops.last() {
                for it in items {
                    match it {
                        Item::Str(s) => ex.show(s),
                        Item::Num(n) if *n <= -100.0 => ex.pending_space = true,
                        _ => {}
                    }
                }
            }
        }
        _ => {}
    }
}

/// The cp1252 table for 0x80 to 0x9F; an undefined byte becomes the replacement character.
/// The table is the public one from the Unicode and Microsoft cp1252 mappings.
const CP1252_HIGH: &[u16; 32] = &[
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0, 0x017D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC,
    0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
];

fn cp1252(b: u8) -> char {
    match b {
        0x80..=0x9F => {
            char::from_u32(u32::from(CP1252_HIGH[(b - 0x80) as usize])).unwrap_or('\u{FFFD}')
        }
        _ => char::from(b),
    }
}

/// Trim, and one space for each run of whitespace.
pub(crate) fn clean_text(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
