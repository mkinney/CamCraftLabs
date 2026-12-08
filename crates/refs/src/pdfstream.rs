// Decoding of PDF stream bytes: the /Filter chain (FlateDecode, ASCIIHexDecode, ASCII85Decode)
// and the PNG predictors of /DecodeParms; written from the public PDF specification
// (ISO 32000-1, section 7.4) and RFC 1950/1951; CamCraftLabs#20. No code copied.

use crate::inflate::inflate_zlib;
use crate::pdf::{Dict, Obj, resolve_dict};
use std::collections::BTreeMap;

/// Decode one stream: apply its filters in order, then the predictor of its /DecodeParms.
pub fn decode_stream(
    dict: &Dict,
    data: &[u8],
    objects: &BTreeMap<u32, Obj>,
) -> Result<Vec<u8>, String> {
    let mut cur = data.to_vec();
    for filter in filter_names(dict) {
        cur = match filter.as_str() {
            "FlateDecode" | "Fl" => inflate_zlib(&cur)?,
            "ASCIIHexDecode" | "AHx" => ascii_hex(&cur)?,
            "ASCII85Decode" | "A85" => ascii_85(&cur)?,
            "LZWDecode" | "LZW" => {
                return Err(
                    "the LZWDecode filter is not supported (it is rare for text streams)".into(),
                );
            }
            "DCTDecode" | "JPXDecode" | "JBIG2Decode" | "CCITTFaxDecode" => {
                return Err(format!(
                    "the {filter} filter holds an image and is not supported"
                ));
            }
            other => return Err(format!("the stream filter {other} is not supported")),
        };
    }
    if let Some(parms) = decode_parms(dict, objects)
        && let Some(Obj::Num(p)) = parms.get("Predictor")
    {
        let pred = *p;
        if (10.0..15.0).contains(&pred) {
            let columns = parms
                .get("Columns")
                .and_then(Obj::as_num)
                .map(|n| n as usize)
                .ok_or("a PNG predictor stream has no /Columns")?;
            let colors = parms.get("Colors").and_then(Obj::as_num).unwrap_or(1.0) as usize;
            let bpc = parms
                .get("BitsPerComponent")
                .and_then(Obj::as_num)
                .unwrap_or(8.0) as usize;
            let rpc = colors * bpc.div_ceil(8);
            cur = png_unfilter(&cur, columns, rpc)?;
        }
    }
    Ok(cur)
}

fn filter_names(dict: &Dict) -> Vec<String> {
    match dict.get("Filter") {
        Some(Obj::Name(n)) => vec![n.clone()],
        Some(Obj::Arr(arr)) => arr
            .iter()
            .filter_map(|o| o.type_name().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

/// The /DecodeParms of a stream: a dictionary, or the last dictionary of an array.
fn decode_parms<'a>(dict: &'a Dict, objects: &'a BTreeMap<u32, Obj>) -> Option<&'a Dict> {
    match dict.get("DecodeParms") {
        Some(Obj::Arr(arr)) => arr
            .iter()
            .rev()
            .find_map(|o| resolve_dict(objects, Some(o))),
        other => resolve_dict(objects, other),
    }
}

impl Obj {
    pub(crate) fn as_num(&self) -> Option<f64> {
        match self {
            Obj::Num(n) => Some(*n),
            _ => None,
        }
    }
}

fn ascii_hex(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut nibble: Option<u8> = None;
    for &c in data {
        match c {
            b'>' => break,
            b if b.is_ascii_whitespace() => continue,
            _ => {
                let d = match c {
                    b'0'..=b'9' => c - b'0',
                    b'a'..=b'f' => c - b'a' + 10,
                    b'A'..=b'F' => c - b'A' + 10,
                    _ => {
                        return Err(format!(
                            "the ASCII hex stream holds {c:#04x}, not a hex digit"
                        ));
                    }
                };
                match nibble {
                    None => nibble = Some(d),
                    Some(h) => {
                        out.push(h << 4 | d);
                        nibble = None;
                    }
                }
            }
        }
    }
    if let Some(h) = nibble {
        out.push(h << 4);
    }
    Ok(out)
}

/// ASCII85 (base 85 with `z` for four zero bytes), between `<~` and `~>`.
fn ascii_85(data: &[u8]) -> Result<Vec<u8>, String> {
    let start = data
        .windows(2)
        .position(|w| w == b"<~")
        .map(|p| p + 2)
        .unwrap_or(0);
    let end = data[start..]
        .windows(2)
        .position(|w| w == b"~>")
        .map(|p| start + p)
        .unwrap_or(data.len());
    let mut out = Vec::new();
    let mut group: [u32; 5] = [0; 5];
    let mut n = 0usize;
    for &c in &data[start..end] {
        match c {
            b'z' if n == 0 => out.extend_from_slice(&[0, 0, 0, 0]),
            b'\n' | b'\r' | b' ' | b'\t' => continue,
            c if (33..=117).contains(&c) => {
                group[n] = u32::from(c) - 33;
                n += 1;
                if n == 5 {
                    let mut v = 0u32;
                    for &g in &group {
                        v = v * 85 + g;
                    }
                    out.extend_from_slice(&v.to_be_bytes());
                    n = 0;
                }
            }
            _ => {
                return Err(format!(
                    "the ASCII85 stream holds {c:#04x}, which is not a base-85 digit"
                ));
            }
        }
    }
    if n > 0 {
        if n == 1 {
            return Err("an ASCII85 stream ends with a single character".into());
        }
        for g in group.iter_mut().skip(n) {
            *g = 84;
        }
        let mut v = 0u32;
        for &g in &group {
            v = v * 85 + g;
        }
        let bytes = v.to_be_bytes();
        out.extend_from_slice(&bytes[..n - 1]);
    }
    Ok(out)
}

/// Undo the PNG predictors (ISO 32000-1, table 10, values 10 to 14): each row starts with its
/// filter type, then the row is rebuilt from the left, above and upper-left neighbours.
fn png_unfilter(data: &[u8], columns: usize, rpc: usize) -> Result<Vec<u8>, String> {
    if columns == 0 || rpc == 0 {
        return Err("a PNG predictor stream has an empty row".into());
    }
    let row_len = columns * rpc;
    let stride = row_len + 1;
    let mut out = Vec::with_capacity(data.len() / stride * row_len);
    let mut prev = vec![0u8; row_len];
    let mut i = 0;
    while i < data.len() {
        let Some(&filter) = data.get(i) else { break };
        let Some(row) = data.get(i + 1..i + stride) else {
            return Err("a PNG predictor row is truncated".into());
        };
        i += stride;
        let mut cur = vec![0u8; row_len];
        for x in 0..row_len {
            let a = if x >= rpc { cur[x - rpc] } else { 0 };
            let b = prev[x];
            let c = if x >= rpc { prev[x - rpc] } else { 0 };
            cur[x] = match filter {
                0 => row[x],
                1 => row[x].wrapping_add(a),
                2 => row[x].wrapping_add(b),
                3 => row[x].wrapping_add(((u16::from(a) + u16::from(b)) / 2) as u8),
                4 => row[x].wrapping_add(paeth(a, b, c)),
                f => return Err(format!("the PNG predictor row filter {f} is not valid")),
            };
        }
        out.extend_from_slice(&cur);
        prev = cur;
    }
    Ok(out)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let (a, b, c) = (i32::from(a), i32::from(b), i32::from(c));
    let p = a + b - c;
    let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
    if pa <= pb && pa <= pc {
        a as u8
    } else if pb <= pc {
        b as u8
    } else {
        c as u8
    }
}
