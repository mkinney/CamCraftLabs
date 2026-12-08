// zlib and deflate decompression, written from the public specifications RFC 1950 and RFC 1951
// (CamCraftLabs#20); no code copied. PDF streams use it for /Filter /FlateDecode.

/// A decompressed stream larger than this is refused, so a corrupt or hostile stream cannot
/// exhaust memory. Text streams of real documents are far below it.
const MAX_OUTPUT: usize = 1 << 28;

/// Decompress a zlib stream (RFC 1950: two header bytes, deflate data, Adler-32 trailer).
pub fn inflate_zlib(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 2 {
        return Err("zlib stream is too short".into());
    }
    let (cmf, flg) = (data[0], data[1]);
    if cmf & 0x0F != 8 {
        return Err(format!(
            "unsupported compression method {cmf:#04x} (only deflate is supported)"
        ));
    }
    if cmf >> 4 > 7 {
        return Err("zlib window is larger than 32 KiB".into());
    }
    if !(((cmf as u16) << 8) | flg as u16).is_multiple_of(31) {
        return Err("zlib header check digits do not match".into());
    }
    if flg & 0x20 != 0 {
        return Err("a zlib preset dictionary is not supported".into());
    }
    let mut r = Bits::new(&data[2..]);
    let mut out = Vec::new();
    deflate(&mut r, &mut out)?;
    let want = u32::from_be_bytes(
        r.take(4)
            .and_then(|b| b.try_into().ok())
            .ok_or("zlib stream is truncated before its Adler-32 check")?,
    );
    if want != adler32(&out) {
        return Err("zlib Adler-32 check does not match".into());
    }
    Ok(out)
}

/// Decompress bare deflate data (RFC 1951), without the zlib wrapper.
pub fn inflate_deflate(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut r = Bits::new(data);
    let mut out = Vec::new();
    deflate(&mut r, &mut out)?;
    Ok(out)
}

fn push(out: &mut [u8], n: usize) -> Result<(), String> {
    if out.len().saturating_add(n) > MAX_OUTPUT {
        return Err(format!(
            "decompressed stream would exceed {MAX_OUTPUT} bytes"
        ));
    }
    Ok(())
}

fn deflate(r: &mut Bits<'_>, out: &mut Vec<u8>) -> Result<(), String> {
    loop {
        let last = r.bit()?;
        match r.bits(2)? {
            0 => stored(r, out)?,
            1 => {
                let (l, d) = fixed_tables()?;
                block(r, out, &l, &d, 29)?;
            }
            2 => {
                let (l, d, ndist) = dynamic_tables(r)?;
                block(r, out, &l, &d, ndist)?;
            }
            _ => return Err("invalid deflate block type 3".into()),
        }
        if last == 1 {
            return Ok(());
        }
    }
}

/// A stored block: align to a byte, then LEN bytes followed by their one's complement NLEN.
fn stored(r: &mut Bits<'_>, out: &mut Vec<u8>) -> Result<(), String> {
    r.align();
    let len = usize::from(r.bits(16)?);
    let nlen = usize::from(r.bits(16)?);
    if len != (!nlen & 0xFFFF) {
        return Err("stored block: LEN and NLEN do not match".into());
    }
    let bytes = r
        .take(len)
        .ok_or("stored block runs past the end of the stream")?;
    push(out, bytes.len())?;
    out.extend_from_slice(bytes);
    Ok(())
}

/// The symbol loop shared by fixed and dynamic blocks: literal bytes, end of block, or a
/// length/distance pair copied from earlier output.
fn block(
    r: &mut Bits<'_>,
    out: &mut Vec<u8>,
    lits: &Huffman,
    dists: &Huffman,
    max_dist: usize,
) -> Result<(), String> {
    loop {
        let sym = lits.decode(r)?;
        if sym < 256 {
            push(out, 1)?;
            out.push(sym as u8);
        } else if sym == 256 {
            return Ok(());
        } else {
            let Some(k) = sym.checked_sub(257) else {
                return Err("deflate length code 286 or 287 is not valid".into());
            };
            let k = k as usize;
            if k >= LBASE.len() {
                return Err(format!("deflate length code {sym} is not valid"));
            }
            let len = usize::from(LBASE[k]) + r.bits(LEXT[k] as u32)? as usize;
            let d = dists.decode(r)?;
            if d as usize >= dists.codes || d as usize > max_dist {
                return Err(format!("deflate distance code {d} is not valid"));
            }
            let dist = usize::from(DBASE[d as usize]) + r.bits(DEXT[d as usize] as u32)? as usize;
            if dist == 0 || dist > out.len() {
                return Err("deflate distance reaches before the start of the output".into());
            }
            push(out, len)?;
            let start = out.len() - dist;
            for i in 0..len {
                let b = out[start + i];
                out.push(b);
            }
        }
    }
}

fn fixed_tables() -> Result<(Huffman, Huffman), String> {
    let mut lits = [0u8; 288];
    for (i, l) in lits.iter_mut().enumerate() {
        *l = match i {
            0..=143 => 8,
            144..=255 => 9,
            256..=279 => 7,
            _ => 8,
        };
    }
    Ok((Huffman::build(&lits)?, Huffman::build(&[5u8; 30])?))
}

/// A dynamic block: the code-length code first, then the literal and distance code lengths.
fn dynamic_tables(r: &mut Bits<'_>) -> Result<(Huffman, Huffman, usize), String> {
    let hlit = usize::from(r.bits(5)?) + 257;
    let hdist = usize::from(r.bits(5)?) + 1;
    let hclen = usize::from(r.bits(4)?) + 4;
    const ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let mut cl_lengths = [0u8; 19];
    for slot in ORDER.iter().take(hclen) {
        cl_lengths[*slot] = r.bits(3)? as u8;
    }
    let cl = Huffman::build(&cl_lengths)?;
    let mut lengths = vec![0u8; hlit + hdist];
    let mut i = 0;
    while i < lengths.len() {
        let sym = cl.decode(r)?;
        match sym {
            0..=15 => {
                lengths[i] = sym as u8;
                i += 1;
            }
            16 => {
                if i == 0 {
                    return Err("a repeat of a code length has nothing to repeat".into());
                }
                let prev = lengths[i - 1];
                let rep = 3 + usize::from(r.bits(2)?);
                if i + rep > lengths.len() {
                    return Err("a repeat of a code length runs past the code length table".into());
                }
                for _ in 0..rep {
                    lengths[i] = prev;
                    i += 1;
                }
            }
            17 => {
                let rep = 3 + usize::from(r.bits(3)?);
                if i + rep > lengths.len() {
                    return Err("a run of zeros runs past the code length table".into());
                }
                i += rep;
            }
            18 => {
                let rep = 11 + usize::from(r.bits(7)?);
                if i + rep > lengths.len() {
                    return Err("a run of zeros runs past the code length table".into());
                }
                i += rep;
            }
            _ => return Err(format!("code length symbol {sym} is not valid")),
        }
    }
    Ok((
        Huffman::build(&lengths[..hlit])?,
        Huffman::build(&lengths[hlit..])?,
        hdist - 1,
    ))
}

/// A canonical Huffman code built from code lengths, decoded one bit at a time exactly as the
/// decoding algorithm of RFC 1951 section 3.2.3 describes.
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
    codes: usize,
}

impl Huffman {
    fn build(lengths: &[u8]) -> Result<Huffman, String> {
        let mut counts = [0u16; 16];
        for &l in lengths {
            if l as usize > 15 {
                return Err("a Huffman code longer than 15 bits".into());
            }
            counts[l as usize] += 1;
        }
        counts[0] = 0;
        let total: u32 = counts[1..].iter().map(|&c| u32::from(c)).sum();
        if total == 0 {
            return Err("an empty Huffman code".into());
        }
        // The Kraft sum of an over-subscribed code is larger than one; incomplete codes are
        // allowed (a code with a single symbol, for example).
        let kraft: u32 = counts
            .iter()
            .enumerate()
            .skip(1)
            .map(|(l, &c)| u32::from(c) << (15 - l))
            .sum();
        if kraft > 1 << 15 {
            return Err("an over-subscribed Huffman code".into());
        }
        let mut offsets = [0u16; 16];
        for i in 1..16 {
            offsets[i] = offsets[i - 1] + counts[i - 1];
        }
        let mut symbols = vec![0u16; lengths.len()];
        for (sym, &l) in lengths.iter().enumerate() {
            if l > 0 {
                symbols[offsets[l as usize] as usize] = sym as u16;
                offsets[l as usize] += 1;
            }
        }
        Ok(Huffman {
            counts,
            symbols,
            codes: lengths.len(),
        })
    }

    fn decode(&self, r: &mut Bits<'_>) -> Result<u16, String> {
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..=15 {
            code |= i32::from(r.bit()?);
            let count = i32::from(self.counts[len]);
            if code - first < count {
                let at = (index + (code - first)) as usize;
                return self
                    .symbols
                    .get(at)
                    .copied()
                    .ok_or_else(|| format!("Huffman symbol at index {at} is missing"));
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("no Huffman code of 15 bits or fewer matches".into())
    }
}

/// A little-endian, least-significant-bit-first reader over the deflate bit stream.
struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
    bit: u8,
}

impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Self {
        Bits {
            data,
            pos: 0,
            bit: 0,
        }
    }

    fn bit(&mut self) -> Result<u8, String> {
        let Some(b) = self.data.get(self.pos) else {
            return Err("the deflate stream ends in the middle of a code".into());
        };
        let v = (b >> self.bit) & 1;
        self.bit += 1;
        if self.bit == 8 {
            self.bit = 0;
            self.pos += 1;
        }
        Ok(v)
    }

    /// Up to 16 bits, least significant bit first, as RFC 1951 packs them.
    fn bits(&mut self, n: u32) -> Result<u16, String> {
        let mut v = 0u16;
        for i in 0..n {
            v |= u16::from(self.bit()?) << i;
        }
        Ok(v)
    }

    fn align(&mut self) {
        if self.bit != 0 {
            self.bit = 0;
            self.pos += 1;
        }
    }

    /// Whole bytes from the current byte boundary.
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        self.align();
        let s = self.data.get(self.pos..self.pos.checked_add(n)?)?;
        self.pos += n;
        Some(s)
    }
}

const LBASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEXT: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DBASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DEXT: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

fn adler32(data: &[u8]) -> u32 {
    let (mut s1, mut s2) = (1u32, 0u32);
    for &b in data {
        s1 = (s1 + u32::from(b)) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}
