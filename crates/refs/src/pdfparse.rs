// Parsing of PDF syntax - numbers, names, strings, arrays, dictionaries, references and
// indirect objects with streams - written from the public PDF specification (ISO 32000-1,
// the syntax chapter); CamCraftLabs#20. No code copied.

use crate::pdf::{Dict, Obj};

/// Nesting deeper than this is refused, so a corrupt file cannot exhaust the stack.
const MAX_DEPTH: usize = 64;

/// Skip whitespace and `%` comments.
pub fn skip_ws(b: &[u8], i: &mut usize) {
    loop {
        while b
            .get(*i)
            .is_some_and(|&c| matches!(c, b' ' | b'\t' | b'\r' | b'\n' | 0x0C))
        {
            *i += 1;
        }
        if b.get(*i) != Some(&b'%') {
            return;
        }
        while b.get(*i).is_some_and(|&c| c != b'\n' && c != b'\r') {
            *i += 1;
        }
    }
}

/// True when `c` cannot be part of a number, name or string: a delimiter or whitespace.
pub fn is_delim(c: u8) -> bool {
    matches!(
        c,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    ) || c.is_ascii_whitespace()
        || c == 0
}

/// The first occurrence of `needle` at or after `from`.
pub fn find_bytes(b: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || from > b.len() {
        return None;
    }
    b[from..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| from + p)
}

/// A keyword at `i`, followed by a delimiter or the end of the file.
pub fn keyword(b: &[u8], i: usize, kw: &[u8]) -> bool {
    b.len() >= i + kw.len()
        && b[i..i + kw.len()] == *kw
        && b.get(i + kw.len())
            .is_none_or(|&c| !c.is_ascii_alphanumeric())
}

/// One PDF object value, at `*i`, which is moved past it.
pub fn parse_value(b: &[u8], i: &mut usize, depth: usize) -> Result<Obj, String> {
    if depth > MAX_DEPTH {
        return Err("PDF objects are nested too deeply".into());
    }
    skip_ws(b, i);
    let Some(&c) = b.get(*i) else {
        return Err("the file ends inside a PDF object".into());
    };
    match c {
        b'<' if b.get(*i + 1) == Some(&b'<') => parse_dict(b, i, depth),
        b'<' => parse_hex_string(b, i),
        b'(' => parse_literal_string(b, i),
        b'/' => parse_name(b, i),
        b'[' => parse_array(b, i, depth),
        b'+' | b'-' | b'.' | b'0'..=b'9' => parse_number_or_ref(b, i),
        _ => {
            for (word, val) in [
                ("true", Obj::Bool(true)),
                ("false", Obj::Bool(false)),
                ("null", Obj::Null),
            ] {
                if keyword(b, *i, word.as_bytes()) {
                    *i += word.len();
                    return Ok(val);
                }
            }
            Err(format!(
                "unexpected byte {c:#04x} at offset {i} in a PDF object"
            ))
        }
    }
}

fn parse_number_or_ref(b: &[u8], i: &mut usize) -> Result<Obj, String> {
    let num = parse_number(b, i)?;
    let save = *i;
    skip_ws(b, i);
    if let Ok(second) = parse_number(b, i) {
        skip_ws(b, i);
        if keyword(b, *i, b"R") {
            *i += 1;
            let _ = second;
            return Ok(Obj::Ref(num as u32));
        }
    }
    *i = save;
    Ok(Obj::Num(num))
}

fn parse_number(b: &[u8], i: &mut usize) -> Result<f64, String> {
    let start = *i;
    let mut j = *i;
    if matches!(b.get(j), Some(&c) if c == b'+' || c == b'-') {
        j += 1;
    }
    let mut dots = 0;
    while let Some(&c) = b.get(j) {
        if c.is_ascii_digit() {
            j += 1;
        } else if c == b'.' {
            dots += 1;
            if dots > 1 {
                break;
            }
            j += 1;
        } else {
            break;
        }
    }
    if j == start {
        return Err(format!("no number at offset {start}"));
    }
    let mut s = String::from_utf8_lossy(&b[start..j]).into_owned();
    if s.starts_with('.') {
        s.insert(0, '0');
    }
    if s.ends_with('.') {
        s.push('0');
    }
    let v: f64 = s
        .parse()
        .map_err(|_| format!("the number {s} at offset {start} is not valid"))?;
    *i = j;
    Ok(v)
}

/// A name: `/` then bytes until a delimiter, with `#XX` hex escapes.
pub(crate) fn parse_name(b: &[u8], i: &mut usize) -> Result<Obj, String> {
    *i += 1;
    let start = *i;
    let mut j = *i;
    while let Some(&c) = b.get(j) {
        if is_delim(c) {
            break;
        }
        j += 1;
    }
    let raw = &b[start..j];
    let mut name = Vec::with_capacity(raw.len());
    let mut k = 0;
    while k < raw.len() {
        if raw[k] == b'#' && k + 2 < raw.len() {
            let hex = &raw[k + 1..k + 3];
            if let Some(byte) = parse_hex_pair(hex) {
                name.push(byte);
                k += 3;
                continue;
            }
        }
        name.push(raw[k]);
        k += 1;
    }
    *i = j;
    Ok(Obj::Name(String::from_utf8_lossy(&name).into_owned()))
}

fn parse_hex_pair(hex: &[u8]) -> Option<u8> {
    let d = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    Some(d(hex[0])? << 4 | d(hex[1])?)
}

/// A literal string: `( )` with nesting, `\` escapes, octal bytes and line continuations.
pub(crate) fn parse_literal_string(b: &[u8], i: &mut usize) -> Result<Obj, String> {
    *i += 1;
    let mut out = Vec::new();
    let mut depth = 1i32;
    while *i < b.len() {
        let c = b[*i];
        *i += 1;
        match c {
            b'(' => {
                depth += 1;
                out.push(c);
            }
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(Obj::Str(out));
                }
                out.push(c);
            }
            b'\\' => {
                let Some(&e) = b.get(*i) else {
                    return Err("a literal string ends with a backslash".into());
                };
                *i += 1;
                match e {
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'b' => out.push(0x08),
                    b'f' => out.push(0x0C),
                    b'(' | b')' | b'\\' => out.push(e),
                    b'0'..=b'7' => {
                        let mut v = e - b'0';
                        for _ in 0..2 {
                            match b.get(*i) {
                                Some(&o @ b'0'..=b'7') => {
                                    v = v * 8 + (o - b'0');
                                    *i += 1;
                                }
                                _ => break,
                            }
                        }
                        out.push(v);
                    }
                    b'\n' | b'\r' => {
                        if e == b'\r' && b.get(*i) == Some(&b'\n') {
                            *i += 1;
                        }
                    }
                    other => out.push(other),
                }
            }
            _ => out.push(c),
        }
    }
    Err("a literal string is not closed before the end of the file".into())
}

/// A hex string: `< >`, whitespace allowed inside, an odd digit count padded with a zero.
pub(crate) fn parse_hex_string(b: &[u8], i: &mut usize) -> Result<Obj, String> {
    *i += 1;
    let mut out = Vec::new();
    let mut nibble: Option<u8> = None;
    loop {
        match b.get(*i) {
            None => return Err("a hex string is not closed before the end of the file".into()),
            Some(b'>') => {
                *i += 1;
                if let Some(h) = nibble {
                    out.push(h << 4);
                }
                return Ok(Obj::Str(out));
            }
            Some(&c) if c.is_ascii_whitespace() => *i += 1,
            Some(&c) => {
                let Some(d) = parse_hex_pair(&[c, b'0']) else {
                    return Err(format!(
                        "the hex string at offset {i} holds {c:#04x}, not a hex digit"
                    ));
                };
                match nibble {
                    None => nibble = Some(d),
                    Some(h) => {
                        out.push(h << 4 | d);
                        nibble = None;
                    }
                }
                *i += 1;
            }
        }
    }
}

fn parse_array(b: &[u8], i: &mut usize, depth: usize) -> Result<Obj, String> {
    *i += 1;
    let mut out = Vec::new();
    loop {
        skip_ws(b, i);
        if b.get(*i) == Some(&b']') {
            *i += 1;
            return Ok(Obj::Arr(out));
        }
        if b.get(*i).is_none() {
            return Err("an array is not closed before the end of the file".into());
        }
        out.push(parse_value(b, i, depth + 1)?);
    }
}

fn parse_dict(b: &[u8], i: &mut usize, depth: usize) -> Result<Obj, String> {
    *i += 2;
    let mut dict = Dict::new();
    loop {
        skip_ws(b, i);
        if b.len() >= *i + 2 && &b[*i..*i + 2] == b">>" {
            *i += 2;
            return Ok(Obj::Dict(dict));
        }
        if b.get(*i).is_none() {
            return Err("a dictionary is not closed before the end of the file".into());
        }
        let key = parse_value(b, i, depth + 1)?;
        let Obj::Name(name) = key else {
            return Err(format!("the dictionary key at offset {} is not a name", *i));
        };
        let value = parse_value(b, i, depth + 1)?;
        dict.insert(name, value);
    }
}

/// One indirect object: `number generation obj ... endobj`, or a stream object whose bytes
/// run from after the `stream` keyword to `endstream`. Returns the object number, the object
/// and the offset just past it.
pub fn parse_object(b: &[u8], i: &mut usize) -> Result<(u32, Obj, usize), String> {
    let mut j = *i;
    let num = parse_number(b, &mut j)?;
    skip_ws(b, &mut j);
    let _gen = parse_number(b, &mut j)?;
    skip_ws(b, &mut j);
    if !keyword(b, j, b"obj") {
        return Err(format!(
            "offset {j} holds a number pair, not an object header"
        ));
    }
    j += 3;
    let mut body = parse_value(b, &mut j, 0)?;
    if let Obj::Dict(dict) = &body {
        let save = j;
        skip_ws(b, &mut j);
        if keyword(b, j, b"stream") {
            j += 6;
            if b.get(j) == Some(&b'\r') {
                j += 1;
                if b.get(j) == Some(&b'\n') {
                    j += 1;
                }
            } else if b.get(j) == Some(&b'\n') {
                j += 1;
            }
            let start = j;
            let mut end = None;
            if let Some(Obj::Num(len)) = dict.get("Length")
                && *len >= 0.0
                && *len <= usize::MAX as f64
            {
                let n = *len as usize;
                if start.saturating_add(n) <= b.len() && ends_at_endstream(b, start + n) {
                    end = Some(start + n);
                }
            }
            let end = end
                .or_else(|| find_bytes(b, b"endstream", start))
                .ok_or("a stream has no endstream before the end of the file")?;
            let mut data = b[start..end].to_vec();
            if data.ends_with(b"\r\n") {
                data.truncate(data.len() - 2);
            } else if matches!(data.last(), Some(b'\n') | Some(b'\r')) {
                data.truncate(data.len() - 1);
            }
            body = Obj::Stream {
                dict: dict.clone(),
                data,
            };
            j = end + "endstream".len();
        } else {
            j = save;
        }
    }
    skip_ws(b, &mut j);
    if keyword(b, j, b"endobj") {
        j += "endobj".len();
    }
    *i = j;
    Ok((num as u32, body, j))
}

/// True when `endstream` starts at `at`, allowing the one optional end-of-line before it.
fn ends_at_endstream(b: &[u8], at: usize) -> bool {
    if b.len() >= at + "endstream".len() && &b[at..at + 9] == b"endstream" {
        return true;
    }
    for skip in [1, 2] {
        if b.len() >= at + skip + 9
            && &b[at + skip..at + skip + 9] == b"endstream"
            && b[at..at + skip].iter().all(|&c| c == b'\r' || c == b'\n')
        {
            return true;
        }
    }
    false
}
