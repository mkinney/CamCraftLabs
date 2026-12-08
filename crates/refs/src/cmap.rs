// The ToUnicode CMap reader: the bfchar and bfrange sections that map font codes to Unicode;
// written from the public PDF specification (ISO 32000-1) and the public CMap syntax;
// CamCraftLabs#20. No code copied.

use std::collections::BTreeMap;

use crate::pdf::Obj;
use crate::pdfparse::{find_bytes, parse_hex_string, skip_ws};

/// A ToUnicode CMap: font codes to Unicode strings, from its bfchar and bfrange sections.
pub struct CMap {
    map: BTreeMap<u16, String>,
}

impl CMap {
    pub fn get(&self, code: u16) -> Option<&str> {
        self.map.get(&code).map(String::as_str)
    }

    /// Parse a CMap stream; sections it does not know are skipped, codes it cannot read are left out.
    pub fn parse(data: &[u8]) -> Result<CMap, String> {
        let mut map = BTreeMap::new();
        let mut i = 0;
        while let Some(p) = find_bytes(data, b"beginbfchar", i) {
            let inner = p + "beginbfchar".len();
            let Some(end) = find_bytes(data, b"endbfchar", inner) else {
                break;
            };
            let mut j = inner;
            loop {
                skip_ws(data, &mut j);
                if data[j..].starts_with(b"endbfchar") {
                    break;
                }
                let src = hex_at(data, &mut j)?;
                let dst = hex_at(data, &mut j)?;
                if let (Some(code), Some(s)) = (code_of(&src), utf16be_str(&dst)) {
                    map.insert(code, s);
                }
            }
            i = end + "endbfchar".len();
        }
        while let Some(p) = find_bytes(data, b"beginbfrange", i) {
            let inner = p + "beginbfrange".len();
            let Some(end) = find_bytes(data, b"endbfrange", inner) else {
                break;
            };
            let mut j = inner;
            loop {
                skip_ws(data, &mut j);
                if data[j..].starts_with(b"endbfrange") {
                    break;
                }
                let lo = hex_at(data, &mut j)?;
                let hi = hex_at(data, &mut j)?;
                skip_ws(data, &mut j);
                let (Some(lo), Some(hi)) = (code_of(&lo), code_of(&hi)) else {
                    // one bad bound: move to the next hex string and carry on
                    while j < data.len() && data[j] != b'<' {
                        j += 1;
                    }
                    continue;
                };
                if data.get(j) == Some(&b'[') {
                    j += 1;
                    let mut code = lo;
                    loop {
                        skip_ws(data, &mut j);
                        if data.get(j) == Some(&b']') {
                            j += 1;
                            break;
                        }
                        let dst = hex_at(data, &mut j)?;
                        if let Some(s) = utf16be_str(&dst) {
                            if code <= hi {
                                map.insert(code, s);
                            }
                            code = code.wrapping_add(1);
                        }
                    }
                } else {
                    let dst = hex_at(data, &mut j)?;
                    range_to_map(&mut map, lo, hi, &dst);
                }
            }
            i = end + "endbfrange".len();
        }
        Ok(CMap { map })
    }
}

/// One bfrange destination: a single code unit counts up from the range start, a list is taken in order.
fn range_to_map(map: &mut BTreeMap<u16, String>, lo: u16, hi: u16, dst: &[u8]) {
    let units = utf16be_units(dst);
    if units.is_empty() || lo > hi {
        return;
    }
    let span = u32::from(hi) - u32::from(lo) + 1;
    for k in 0..span {
        let code = u32::from(lo) + k;
        if code > u32::from(u16::MAX) {
            break;
        }
        let s = if units.len() == 1 {
            match char::from_u32(u32::from(units[0]).wrapping_add(k)) {
                Some(c) => c.to_string(),
                None => continue,
            }
        } else {
            match units.get(k as usize) {
                Some(&u) => String::from_utf16_lossy(&[u]),
                None => continue,
            }
        };
        map.insert(code as u16, s);
    }
}

/// A code from one to two hex bytes, as the CMap sections write codes.
fn code_of(bytes: &[u8]) -> Option<u16> {
    match bytes {
        [b] => Some(u16::from(*b)),
        [a, b] => Some(u16::from_be_bytes([*a, *b])),
        _ => None,
    }
}

pub(crate) fn utf16be_units(bytes: &[u8]) -> Vec<u16> {
    bytes
        .chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect()
}

fn utf16be_str(bytes: &[u8]) -> Option<String> {
    let units = utf16be_units(bytes);
    (!units.is_empty()).then(|| String::from_utf16_lossy(&units))
}

fn hex_at(data: &[u8], i: &mut usize) -> Result<Vec<u8>, String> {
    match parse_hex_string(data, i)? {
        Obj::Str(s) => Ok(s),
        _ => Err("expected a hex string in a CMap".into()),
    }
}
