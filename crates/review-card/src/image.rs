//! PNG toolpath images (CamCraftLabs#182): the before and after XY feed path
//! of `crate::plot`, drawn as greyscale PNG files so that a terminal with an
//! image protocol can show them. Our own code. The file layout (signature,
//! IHDR, IDAT, IEND chunks, CRC-32) follows the public PNG specification;
//! the image data is a zlib stream (RFC 1950) of stored, uncompressed
//! deflate blocks (RFC 1951), so no compressor is needed. The bytes are
//! checked against Python's zlib (docs/decisions/182-inline-images.md).

use std::path::Path;

use crate::card::{Card, Kind, Status, Tree};
use crate::plot;

/// The image size in pixels (width, height). Each dot of the raster is a
/// 2 x 2 pixel square, so a path is two pixels wide.
pub const PIXELS: (usize, usize) = (plot::CELLS.0 * 8, plot::CELLS.1 * 16);
const DOT: usize = 2;
const BACKGROUND: u8 = 0x20;
const INK: u8 = 0xf0;

/// The `pictures.status` of a card with PNG pairs.
pub const STATUS: &str = "image";

/// Bytes of an 8-bit greyscale PNG, `pixels` row by row from the top.
pub fn encode_gray(width: usize, height: usize, pixels: &[u8]) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 || pixels.len() != width * height {
        return Err(format!(
            "png: {} pixels do not fill {width} x {height}",
            pixels.len()
        ));
    }
    let (w, h) = (
        u32::try_from(width).map_err(|e| format!("png width: {e}"))?,
        u32::try_from(height).map_err(|e| format!("png height: {e}"))?,
    );
    // Each scanline starts with filter type 0 (none).
    let mut raw = Vec::with_capacity((width + 1) * height);
    for row in pixels.chunks(width) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    // Bit depth 8, colour type 0 (greyscale), compression 0, filter 0, no interlace.
    ihdr.extend_from_slice(&[8, 0, 0, 0, 0]);
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &zlib_stored(&raw));
    chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    // A chunk is far below 4 GiB here (one image of PIXELS).
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// A zlib stream of stored deflate blocks (at most 65535 bytes each).
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    // CMF 0x78 (deflate, 32K window), FLG 0x01: 0x7801 is a multiple of 31.
    let mut out = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = if data.is_empty() {
        vec![&[]]
    } else {
        data.chunks(0xffff).collect()
    };
    for (i, b) in blocks.iter().enumerate() {
        out.push(u8::from(i + 1 == blocks.len()));
        let len = b.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(b);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

/// CRC-32 with the reflected polynomial 0xEDB88320, as PNG uses.
pub fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 == 1 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + u32::from(x)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// The PNG of one side: the plot raster at `PIXELS / DOT` dots.
fn draw(segs: &[plot::Seg], bx: (f64, f64, f64, f64)) -> Result<Vec<u8>, String> {
    let (w, h) = PIXELS;
    let dots = plot::raster(segs, bx, (w / DOT, h / DOT));
    let mut px = vec![BACKGROUND; w * h];
    for (y, row) in dots.iter().enumerate() {
        for (x, &on) in row.iter().enumerate() {
            if on {
                for dy in 0..DOT {
                    let start = (y * DOT + dy) * w + x * DOT;
                    px[start..start + DOT].fill(INK);
                }
            }
        }
    }
    encode_gray(w, h, &px)
}

/// The before and after images of one program on one shared scale, like
/// [`plot::pair`]. A missing side is an empty image.
pub fn pair(before: Option<&str>, after: Option<&str>) -> Result<(Vec<u8>, Vec<u8>), String> {
    let b = before.map(plot::segments).unwrap_or_default();
    let a = after.map(plot::segments).unwrap_or_default();
    let bx = plot::bounds(&[&b, &a]).unwrap_or((0.0, 0.0, 1.0, 1.0));
    Ok((draw(&b, bx)?, draw(&a, bx)?))
}

/// The file name of one side's image, relative to the card directory.
pub fn file_name(path: &str, side: &str) -> String {
    format!("plots/{}.{side}.png", path.replace('/', "__"))
}

/// Adds the PNG pair of every changed, added or removed program to the
/// card: the pairs follow the text pairs in `pictures.files`, in card order,
/// and `pictures.status` becomes `image`. A card with no changed program is
/// left as it is. Returns the files to write.
pub fn add(card: &mut Card, base: &Tree, head: &Tree) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut files = Vec::new();
    for o in card
        .outputs
        .iter()
        .filter(|o| o.kind == Kind::Program && o.status != Status::Identical)
    {
        let (b, a) = pair(
            base.get(&o.path).map(String::as_str),
            head.get(&o.path).map(String::as_str),
        )?;
        files.push((file_name(&o.path, "before"), b));
        files.push((file_name(&o.path, "after"), a));
    }
    if !files.is_empty() {
        card.pictures.status = STATUS.to_string();
        card.pictures
            .files
            .extend(files.iter().map(|(n, _)| n.clone()));
    }
    Ok(files)
}

/// Writes the image files into the card directory.
pub fn write(dir: &Path, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    for (name, bytes) in files {
        let p = dir.join(name);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&p, bytes).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_and_adler_match_their_published_check_values() {
        // The same values as Python's `zlib.crc32` and `zlib.adler32` give.
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b"IEND"), 0xae42_6082);
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
    }

    #[test]
    fn a_two_pixel_png_has_the_layout_of_the_spec() {
        let png = encode_gray(2, 1, &[0x00, 0xff]).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[8..16], b"\0\0\0\x0dIHDR");
        assert_eq!(&png[16..29], &[0, 0, 0, 2, 0, 0, 0, 1, 8, 0, 0, 0, 0]);
        assert!(png.ends_with(b"\0\0\0\0IEND\xae\x42\x60\x82"));
        // IDAT: zlib header, one final stored block of 3 bytes, Adler-32.
        let idat = &png[37..37 + 4 + 2 + 5 + 3 + 4];
        assert_eq!(&idat[..4], b"IDAT");
        // Scanline: filter 0, then the two pixels. Adler-32 of [0, 0, 255]:
        // a = 1 + 255 = 0x100, b = 1 + 1 + 0x100 = 0x102.
        let want = [0x78, 0x01, 1, 3, 0, 0xfc, 0xff, 0, 0x00, 0xff, 1, 2, 1, 0];
        assert_eq!(&idat[4..], &want);
    }

    #[test]
    fn wrong_pixel_counts_are_refused() {
        assert!(encode_gray(2, 2, &[0; 3]).is_err());
        assert!(encode_gray(0, 0, &[]).is_err());
    }

    #[test]
    fn a_large_image_splits_into_stored_blocks() {
        let z = zlib_stored(&vec![7u8; 70_000]);
        // header, block 1 (5 + 65535), block 2 (5 + 4465), Adler-32
        assert_eq!(z.len(), 2 + 5 + 65_535 + 5 + 4_465 + 4);
        assert_eq!(z[2], 0);
        assert_eq!(z[2 + 5 + 65_535], 1);
    }

    #[test]
    fn a_pair_shares_one_scale_and_a_missing_side_is_empty() {
        let (b, a) = pair(None, Some("G1 X10 Y10\n")).unwrap();
        assert!(b.starts_with(b"\x89PNG"));
        assert_ne!(a, b);
        let (b2, a2) = pair(Some("G1 X10 Y10\n"), Some("G1 X10 Y10\n")).unwrap();
        assert_eq!(a2, b2);
        assert_eq!(a2, a);
    }
}
