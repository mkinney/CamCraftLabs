#![allow(dead_code)] // shared by more than one test target; each uses part of it

// Test fixtures for the refs crate: small hand-written PDFs, written from the public PDF 1.4
// file structure (objects, xref table, trailer), with our own text about invented papers; the
// same approach as the ncfacts-extract test helper. No real document is used. CamCraftLabs#20.
//
// A zlib stream of stored (uncompressed) deflate blocks is written here too, so a test can ask
// for a /FlateDecode content stream without a compression dependency; the Huffman path is
// covered by the pre-compressed bytes in tests/inflate.rs.

/// One page per list of lines; optional /Info entries, an XMP packet, and compressed streams.
#[derive(Default)]
pub struct Spec<'a> {
    pub pages: Vec<Vec<&'a str>>,
    pub info: Vec<(&'a str, &'a str)>,
    pub xmp: Option<String>,
    pub compress: bool,
    /// Raw FlateDecode bytes for the first page's content, when a test supplies them.
    pub raw_flate: Option<Vec<u8>>,
}

/// Write a PDF file: one page per list of lines (Helvetica 11 pt), as in the fixture of the
/// ncfacts-extract tests.
pub fn make_pdf(spec: &Spec<'_>) -> Vec<u8> {
    let n = spec.pages.len().max(1);
    let page_ids: Vec<u32> = (0..n).map(|i| 4 + 2 * i as u32).collect();
    let mut next = 4 + 2 * n as u32;
    let info_id = if spec.info.is_empty() {
        0
    } else {
        let id = next;
        next += 1;
        id
    };
    let xmp_id = match &spec.xmp {
        None => 0,
        Some(_) => next,
    };
    let mut objects: Vec<(u32, Vec<u8>)> = Vec::new();
    let catalog = match &spec.xmp {
        Some(_) => format!("<< /Type /Catalog /Pages 2 0 R /Metadata {xmp_id} 0 R >>"),
        None => "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
    };
    objects.push((1, catalog.into_bytes()));
    objects.push((
        2,
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            page_ids
                .iter()
                .map(|p| format!("{p} 0 R"))
                .collect::<Vec<_>>()
                .join(" "),
            n
        )
        .into_bytes(),
    ));
    objects.push((
        3,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    ));
    for (i, lines) in spec.pages.iter().enumerate().take(n) {
        let body = block(72, lines);
        let (stream, filter) = match &spec.raw_flate {
            Some(raw) if i == 0 => (raw.clone(), Some(" /Filter /FlateDecode".to_string())),
            _ => {
                if spec.compress {
                    (
                        zlib_stored(&body.into_bytes()),
                        Some(" /Filter /FlateDecode".to_string()),
                    )
                } else {
                    (body.into_bytes(), None)
                }
            }
        };
        let filter = filter.unwrap_or_default();
        objects.push((
            page_ids[i],
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                page_ids[i] + 1
            )
            .into_bytes(),
        ));
        objects.push((
            page_ids[i] + 1,
            [
                format!("<< /Length {}{} >>\nstream\n", stream.len(), filter).into_bytes(),
                stream,
                b"\nendstream".to_vec(),
            ]
            .concat(),
        ));
    }
    if info_id != 0 {
        let mut dict = String::from("<<");
        for (k, v) in &spec.info {
            dict.push_str(&format!(
                " /{k} ({})",
                v.replace('\\', "\\\\")
                    .replace('(', "\\(")
                    .replace(')', "\\)")
            ));
        }
        dict.push_str(" >>");
        objects.push((info_id, dict.into_bytes()));
    }
    if xmp_id != 0 {
        let xmp = spec.xmp.as_deref().unwrap_or("").as_bytes();
        objects.push((
            xmp_id,
            [
                format!(
                    "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n",
                    xmp.len()
                )
                .into_bytes(),
                xmp.to_vec(),
                b"\nendstream".to_vec(),
            ]
            .concat(),
        ));
    }
    objects.sort_by_key(|(id, _)| *id);
    let mut out = Vec::from(b"%PDF-1.4\n");
    let mut offsets: Vec<(u32, usize)> = Vec::new();
    for (id, body) in &objects {
        offsets.push((*id, out.len()));
        out.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    let size = objects.last().map(|(id, _)| id + 1).unwrap_or(1);
    out.extend_from_slice(format!("xref\n0 {size}\n").as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for (_, at) in &offsets {
        out.extend_from_slice(format!("{at:010} 00000 n \n").as_bytes());
    }
    let mut trailer = format!("trailer\n<< /Size {size} /Root 1 0 R");
    if info_id != 0 {
        trailer.push_str(&format!(" /Info {info_id} 0 R"));
    }
    trailer.push_str(" >>\n");
    out.extend_from_slice(trailer.as_bytes());
    out.extend_from_slice(format!("startxref\n{xref}\n%%EOF\n").as_bytes());
    out
}

fn block(x: usize, lines: &[&str]) -> String {
    let mut s = format!("BT /F1 11 Tf 14 TL {x} 720 Td ");
    for t in lines {
        s.push('(');
        s.push_str(
            &t.replace('\\', "\\\\")
                .replace('(', "\\(")
                .replace(')', "\\)"),
        );
        s.push_str(") Tj T* ");
    }
    s.push_str("ET");
    s
}

/// A zlib stream (RFC 1950) of stored deflate blocks: no compression, but a real FlateDecode
/// stream for the reader to decode.
pub fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let chunks: Vec<&[u8]> = if data.is_empty() {
        vec![&[]]
    } else {
        data.chunks(0xFFFF).collect()
    };
    for (i, chunk) in chunks.iter().enumerate() {
        let last = i + 1 == chunks.len();
        out.push(if last { 1 } else { 0 });
        let len = chunk.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    let (mut s1, mut s2) = (1u32, 0u32);
    for &b in data {
        s1 = (s1 + u32::from(b)) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}

/// Write the files of a folder and return the folder path.
pub fn write_folder(name: &str, files: &[(&str, &[u8])]) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).expect("the fixture folder is created");
    for (fname, bytes) in files {
        std::fs::write(dir.join(fname), bytes).expect("the fixture file is written");
    }
    dir
}
