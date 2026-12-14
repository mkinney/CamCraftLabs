//! The move cache of one operation in a `.camproj`, plain or packed.
//! CamCraft writes a large cache as `operation.cache_gz` in place of
//! `operation.cache`: the same JSON object, compressed with gzip and written
//! as base64 (read from CamCraft's `crates/app/src/project/cache_codec.rs`,
//! main `04b481e25`; gzip per RFC 1952 through flate2, base64 per RFC 4648).
//! A cache that cannot be read whole is an error, never an empty one.

use std::borrow::Cow;
use std::io::{Read, Write};

use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde_json::Value;

/// The largest unpacked cache that is read (CamCraft refuses above the same
/// size), so a crafted file cannot fill the memory.
const MAX_UNPACKED: usize = 64 * 1024 * 1024;

/// The cache object of an `operation` value; `Null` when it has none.
pub fn cache(operation: &Value) -> Result<Cow<'_, Value>, String> {
    let plain = &operation["cache"];
    let packed = match &operation["cache_gz"] {
        Value::Null => return Ok(Cow::Borrowed(plain)),
        Value::String(s) => s,
        _ => return Err("camproj: cache_gz is not a string".into()),
    };
    if !plain.is_null() {
        return Err("camproj: operation has both cache and cache_gz".into());
    }
    unpack(packed, MAX_UNPACKED).map(Cow::Owned)
}

fn unpack(text: &str, limit: usize) -> Result<Value, String> {
    let gz = base64(text).ok_or("camproj: cache_gz is not base64")?;
    let mut raw = Vec::new();
    GzDecoder::new(gz.as_slice())
        .take(limit as u64 + 1)
        .read_to_end(&mut raw)
        .map_err(|e| format!("camproj: cache_gz is not gzip: {e}"))?;
    if raw.len() > limit {
        return Err(format!(
            "camproj: cache_gz unpacks to more than {limit} bytes"
        ));
    }
    serde_json::from_slice(&raw).map_err(|e| format!("camproj: cache_gz: {e}"))
}

/// The `cache_gz` text of a cache object, written as CamCraft writes it: for
/// the tests of the readers.
pub fn pack(cache: &Value) -> Result<String, String> {
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(cache.to_string().as_bytes())
        .and_then(|()| gz.finish())
        .map(|bytes| encode(&bytes))
        .map_err(|e| format!("camproj: cache_gz: {e}"))
}

fn encode(bytes: &[u8]) -> String {
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let at = |i: usize| u32::from(c.get(i).copied().unwrap_or(0));
        let n = (at(0) << 16) | (at(1) << 8) | at(2);
        for i in 0..4 {
            if i <= c.len() {
                out.push(ABC[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Decodes padded base64 of the standard alphabet (RFC 4648, section 4).
/// White space is skipped; `None` for any other fault.
fn base64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut held, mut digits, mut pad) = (0u32, 0u32, 0usize, 0usize);
    for b in text.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let value = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                pad += 1;
                continue;
            }
            _ => return None,
        };
        if pad > 0 {
            return None;
        }
        digits += 1;
        bits = (bits << 6) | u32::from(value);
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((bits >> held) as u8);
            bits &= (1 << held) - 1;
        }
    }
    let whole = (digits + pad).is_multiple_of(4) && pad <= 2;
    (whole && bits == 0).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn base64_reads_the_rfc_4648_test_vectors() {
        for (text, bytes) in [
            ("", ""),
            ("Zg==", "f"),
            ("Zm8=", "fo"),
            ("Zm9v", "foo"),
            ("Zm9vYg==", "foob"),
            ("Zm9vYmE=", "fooba"),
            ("Zm9v\nYmFy", "foobar"),
        ] {
            assert_eq!(base64(text).as_deref(), Some(bytes.as_bytes()), "{text}");
        }
        for bad in ["Zg", "Zg=", "Zg==Zg==", "Z===", "Zm9v!", "Zh=="] {
            assert!(base64(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_packed_cache_reads_as_the_plain_one() {
        let c = json!({ "moves": [{ "kind": "rapid" }], "warnings": [] });
        let op = json!({ "cache_gz": pack(&c).expect("packs") });
        assert_eq!(cache(&op).expect("unpacks").as_ref(), &c);
        let op = json!({ "cache": c.clone() });
        assert_eq!(cache(&op).expect("plain").as_ref(), &c);
        assert!(cache(&json!({})).expect("none").is_null());
    }

    #[test]
    fn a_packed_cache_that_cannot_be_read_whole_is_an_error() {
        let c = json!({ "moves": [] });
        let good = pack(&c).expect("packs");
        for bad in [
            json!({ "cache_gz": 7 }),
            json!({ "cache_gz": "not base64!" }),
            json!({ "cache_gz": encode(b"not gzip") }),
            json!({ "cache_gz": &good[..good.len() - 8] }),
            json!({ "cache_gz": good.clone(), "cache": c.clone() }),
        ] {
            assert!(cache(&bad).is_err(), "{bad}");
        }
        let n = c.to_string().len();
        assert!(unpack(&good, n).is_ok());
        assert!(unpack(&good, n - 1).is_err());
    }
}
