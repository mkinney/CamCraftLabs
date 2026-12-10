//! A small writer and reader for zip archives with stored (uncompressed)
//! entries: local headers, central directory, end record, CRC-32 with the
//! reflected polynomial 0xEDB88320. Deterministic: fixed date 1980-01-01,
//! entries in the given order. Original code; the output is checked by reading
//! it back here and, in CI, by `unzip -t`, Python's `zipfile` and SolidCraft's
//! own `plugin check`.

use crate::{Error, fail};

const LOCAL_SIG: u32 = 0x0403_4b50;
const CENTRAL_SIG: u32 = 0x0201_4b50;
const END_SIG: u32 = 0x0605_4b50;
const VERSION: u16 = 20;
/// Made by: Unix (3) in the high byte, so the external attributes carry a mode.
const MADE_BY: u16 = (3 << 8) | VERSION;
/// 1980-01-01 in MS-DOS date form, time 00:00.
const DOS_DATE: u16 = (1 << 5) | 1;
/// A regular file, mode 0644, in the high 16 bits.
const FILE_ATTR: u32 = 0o100_644 << 16;

/// CRC-32 as zip uses it.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn put16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn put32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn size32(n: usize, what: &str) -> Result<u32, Error> {
    u32::try_from(n).map_err(|_| Error(format!("{what} is too large for a zip without zip64")))
}

/// Writes the entries, in order, as one zip archive.
pub fn write(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>, Error> {
    let count =
        u16::try_from(entries.len()).map_err(|_| Error("too many entries for one zip".into()))?;
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        if name.is_empty() || !name.is_ascii() {
            return fail(format!("entry name `{name}` must be non-empty ASCII"));
        }
        let name_len = u16::try_from(name.len())
            .map_err(|_| Error(format!("entry name `{name}` is too long")))?;
        let offset = size32(out.len(), "the archive")?;
        let size = size32(data.len(), name)?;
        let crc = crc32(data);

        put32(&mut out, LOCAL_SIG);
        put16(&mut out, VERSION);
        put16(&mut out, 0); // flags
        put16(&mut out, 0); // stored
        put16(&mut out, 0); // time
        put16(&mut out, DOS_DATE);
        put32(&mut out, crc);
        put32(&mut out, size);
        put32(&mut out, size);
        put16(&mut out, name_len);
        put16(&mut out, 0); // extra
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        put32(&mut central, CENTRAL_SIG);
        put16(&mut central, MADE_BY);
        put16(&mut central, VERSION);
        put16(&mut central, 0);
        put16(&mut central, 0);
        put16(&mut central, 0);
        put16(&mut central, DOS_DATE);
        put32(&mut central, crc);
        put32(&mut central, size);
        put32(&mut central, size);
        put16(&mut central, name_len);
        put16(&mut central, 0); // extra
        put16(&mut central, 0); // comment
        put16(&mut central, 0); // disk
        put16(&mut central, 0); // internal attributes
        put32(&mut central, FILE_ATTR);
        put32(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let central_offset = size32(out.len(), "the archive")?;
    let central_size = size32(central.len(), "the central directory")?;
    out.extend_from_slice(&central);
    put32(&mut out, END_SIG);
    put16(&mut out, 0);
    put16(&mut out, 0);
    put16(&mut out, count);
    put16(&mut out, count);
    put32(&mut out, central_size);
    put32(&mut out, central_offset);
    put16(&mut out, 0); // comment
    size32(out.len(), "the archive")?;
    Ok(out)
}

fn get16(b: &[u8], at: usize) -> Result<u16, Error> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or_else(|| Error("zip is cut short".into()))
}

fn get32(b: &[u8], at: usize) -> Result<u32, Error> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| Error("zip is cut short".into()))
}

fn slice(b: &[u8], at: usize, len: usize) -> Result<&[u8], Error> {
    b.get(at..at.saturating_add(len))
        .ok_or_else(|| Error("zip is cut short".into()))
}

/// Reads an archive this module wrote (stored entries, no comment), checking
/// each entry's CRC and that local and central headers agree.
pub fn read(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, Error> {
    let end = bytes
        .len()
        .checked_sub(22)
        .ok_or_else(|| Error("zip is cut short".into()))?;
    if get32(bytes, end)? != END_SIG {
        return fail("no zip end record (or the zip has a comment)");
    }
    let count = usize::from(get16(bytes, end + 10)?);
    let mut at = get32(bytes, end + 16)? as usize;
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        if get32(bytes, at)? != CENTRAL_SIG {
            return fail("bad central directory header");
        }
        if get16(bytes, at + 10)? != 0 {
            return fail("only stored entries are read");
        }
        let crc = get32(bytes, at + 16)?;
        let size = get32(bytes, at + 20)? as usize;
        let name_len = usize::from(get16(bytes, at + 28)?);
        let skip = usize::from(get16(bytes, at + 30)?) + usize::from(get16(bytes, at + 32)?);
        let local = get32(bytes, at + 42)? as usize;
        let name = String::from_utf8(slice(bytes, at + 46, name_len)?.to_vec())
            .map_err(|_| Error("entry name is not UTF-8".into()))?;
        at += 46 + name_len + skip;

        if get32(bytes, local)? != LOCAL_SIG
            || get32(bytes, local + 14)? != crc
            || get32(bytes, local + 22)? as usize != size
            || slice(bytes, local + 30, name_len)? != name.as_bytes()
        {
            return fail(format!("local header of `{name}` does not match"));
        }
        let extra = usize::from(get16(bytes, local + 28)?);
        let data = slice(bytes, local + 30 + name_len + extra, size)?.to_vec();
        if crc32(&data) != crc {
            return fail(format!("CRC of `{name}` does not match"));
        }
        entries.push((name, data));
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_check_value() {
        // The standard CRC-32 check value for the nine ASCII digits.
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn round_trip_and_deterministic() {
        let entries = vec![
            ("plugin.json".to_string(), b"{\"id\":\"x\"}".to_vec()),
            ("icons/a.svg".to_string(), vec![0u8, 1, 2, 255]),
            ("empty".to_string(), Vec::new()),
        ];
        let a = write(&entries).unwrap();
        let b = write(&entries).unwrap();
        assert_eq!(a, b);
        assert_eq!(read(&a).unwrap(), entries);
    }

    #[test]
    fn a_changed_byte_is_caught() {
        let entries = vec![("f".to_string(), b"hello".to_vec())];
        let mut z = write(&entries).unwrap();
        // The data starts after the 30-byte local header and the 1-byte name.
        z[31] ^= 1;
        assert!(read(&z).unwrap_err().0.contains("CRC"));
        assert!(read(&z[..10]).is_err());
    }

    #[test]
    fn refuses_names_it_cannot_write() {
        assert!(write(&[(String::new(), vec![])]).is_err());
        assert!(write(&[("é".to_string(), vec![])]).is_err());
    }
}
