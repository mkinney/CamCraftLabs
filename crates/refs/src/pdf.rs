// A small PDF reader: the object model, the map of a file's objects (found by scanning for
// object headers, so a damaged cross-reference table does not stop the read), the document
// catalog and information, and the page list; written from the public PDF specification
// (ISO 32000-1); CamCraftLabs#20. No code copied.

use std::collections::BTreeMap;

use crate::cmap::CMap;
use crate::pdfparse::{find_bytes, parse_object, parse_value, skip_ws};
use crate::pdfstream::decode_stream;
use crate::pdftext::Font;

pub type Dict = BTreeMap<String, Obj>;

/// One PDF object: a value of the syntax of ISO 32000-1.
#[derive(Clone, Debug)]
pub enum Obj {
    Null,
    Bool(bool),
    Num(f64),
    Name(String),
    Str(Vec<u8>),
    Arr(Vec<Obj>),
    Dict(Dict),
    Ref(u32),
    /// A stream object: its dictionary and its raw, still filtered bytes.
    Stream {
        dict: Dict,
        data: Vec<u8>,
    },
}

impl Obj {
    pub fn as_dict(&self) -> Option<&Dict> {
        match self {
            Obj::Dict(d) => Some(d),
            _ => None,
        }
    }

    pub fn as_arr(&self) -> Option<&Vec<Obj>> {
        match self {
            Obj::Arr(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_stream(&self) -> Option<(&Dict, &[u8])> {
        match self {
            Obj::Stream { dict, data } => Some((dict, data)),
            _ => None,
        }
    }

    /// The name of a `/Type`-like entry.
    pub fn type_name(&self) -> Option<&str> {
        match self {
            Obj::Name(n) => Some(n),
            _ => None,
        }
    }

    fn type_of(&self) -> Option<String> {
        self.as_dict()
            .and_then(|d| d.get("Type"))
            .and_then(Obj::type_name)
            .map(str::to_string)
    }
}

/// Follow a reference to its object; anything else stands for itself.
pub fn resolve<'a>(objects: &'a BTreeMap<u32, Obj>, o: Option<&'a Obj>) -> Option<&'a Obj> {
    match o? {
        Obj::Ref(n) => objects.get(n),
        other => Some(other),
    }
}

/// The dictionary an object stands for, following a reference.
pub fn resolve_dict<'a>(objects: &'a BTreeMap<u32, Obj>, o: Option<&'a Obj>) -> Option<&'a Dict> {
    resolve(objects, o)?.as_dict()
}

/// One page of a document: its dictionary and the fonts its resources name.
pub struct Page {
    pub dict: Dict,
    fonts: BTreeMap<String, Font>,
}

/// A PDF file that was read: its objects, its catalog and its information dictionary.
pub struct Document {
    objects: BTreeMap<u32, Obj>,
    root: Option<Dict>,
    info: Option<Dict>,
}

impl Document {
    /// Read a PDF file from bytes.
    pub fn open(bytes: &[u8]) -> Result<Document, String> {
        if !bytes.starts_with(b"%PDF-") {
            return Err("not a PDF file (the %PDF header is missing)".into());
        }
        let mut objects = scan_objects(bytes)?;
        if objects.is_empty() {
            return Err("the PDF holds no objects".into());
        }
        let trailer = last_trailer(bytes).and_then(|p| {
            let mut i = p + "trailer".len();
            skip_ws(bytes, &mut i);
            parse_value(bytes, &mut i, 0)
                .ok()
                .and_then(|v| v.as_dict().cloned())
        });
        let xref = objects
            .values()
            .find(|o| o.type_of().as_deref() == Some("XRef"))
            .and_then(Obj::as_dict)
            .cloned();
        if trailer.as_ref().and_then(|d| d.get("Encrypt")).is_some()
            || xref.as_ref().and_then(|d| d.get("Encrypt")).is_some()
        {
            return Err("an encrypted PDF is not supported".into());
        }
        expand_object_streams(&mut objects);
        let root = root_of(&objects, trailer.as_ref(), xref.as_ref());
        let info = info_of(&objects, trailer.as_ref(), xref.as_ref());
        Ok(Document {
            objects,
            root,
            info,
        })
    }

    /// The document information dictionary, when the file has one.
    pub fn info(&self) -> Option<&Dict> {
        self.info.as_ref()
    }

    /// The XMP metadata packet, when the catalog names a metadata stream.
    pub fn xmp(&self) -> Option<String> {
        let (dict, data) = self
            .root
            .as_ref()
            .and_then(|r| resolve(&self.objects, r.get("Metadata")))?
            .as_stream()?;
        let bytes = decode_stream(dict, data, &self.objects).ok()?;
        let text = crate::pdftext::decode_text_bytes(&bytes);
        if text.contains('<')
            && (text.contains("xmpmeta") || text.contains("<dc:") || text.contains("<x:"))
        {
            Some(text)
        } else {
            None
        }
    }

    /// The pages of the document, in order, with their fonts resolved.
    pub fn pages(&self) -> Vec<Page> {
        let mut out = Vec::new();
        let Some(root) = self.root.as_ref() else {
            return out;
        };
        if let Some(node) = resolve(&self.objects, root.get("Pages")) {
            self.walk(node, None, 0, &mut out);
        }
        out
    }

    /// The text of one page, from its content streams; an error when no stream could be read.
    pub fn page_text(&self, page: &Page) -> Result<String, String> {
        let contents = resolve(&self.objects, page.dict.get("Contents"));
        let streams: Vec<&Obj> = match contents {
            Some(Obj::Arr(arr)) => arr.iter().collect(),
            Some(o) => vec![o],
            None => Vec::new(),
        };
        let mut text = String::new();
        let mut failed = None;
        let mut read = 0;
        for s in streams {
            let Some(Obj::Stream { dict, data }) = resolve(&self.objects, Some(s)) else {
                continue;
            };
            match decode_stream(dict, data, &self.objects) {
                Ok(bytes) => {
                    text += &crate::pdftext::text_of_stream(&bytes, &page.fonts);
                    read += 1;
                }
                Err(e) => failed = Some(e),
            }
        }
        if read == 0 {
            return Err(failed.unwrap_or_else(|| "the page has no content stream".into()));
        }
        Ok(text)
    }

    fn walk(&self, node: &Obj, inherited: Option<&Dict>, depth: usize, out: &mut Vec<Page>) {
        if depth > 32 || out.len() > 4096 {
            return;
        }
        let Some(dict) = node.as_dict() else {
            return;
        };
        let kind = dict.get("Type").and_then(Obj::type_name).unwrap_or("Pages");
        if kind == "Page" {
            out.push(self.page_of(dict, inherited));
            return;
        }
        let resources = resolve_dict(&self.objects, dict.get("Resources")).or(inherited);
        if let Some(kids) = resolve(&self.objects, dict.get("Kids")).and_then(Obj::as_arr) {
            for kid in kids.clone() {
                if let Some(k) = resolve(&self.objects, Some(&kid)) {
                    self.walk(k, resources, depth + 1, out);
                }
            }
        }
    }

    fn page_of(&self, dict: &Dict, inherited: Option<&Dict>) -> Page {
        let resources = resolve_dict(&self.objects, dict.get("Resources")).or(inherited);
        let mut fonts = BTreeMap::new();
        if let Some(fonts_dict) = resources.and_then(|r| resolve_dict(&self.objects, r.get("Font")))
        {
            for (name, font) in fonts_dict {
                let Some(f) = resolve(&self.objects, Some(font)).and_then(Obj::as_dict) else {
                    continue;
                };
                let type0 = f.get("Subtype").and_then(Obj::type_name) == Some("Type0");
                let tounicode = resolve(&self.objects, f.get("ToUnicode"))
                    .and_then(Obj::as_stream)
                    .and_then(|(d, data)| decode_stream(d, data, &self.objects).ok())
                    .and_then(|bytes| CMap::parse(&bytes).ok());
                fonts.insert(name.clone(), Font { type0, tounicode });
            }
        }
        Page {
            dict: dict.clone(),
            fonts,
        }
    }
}

/// Every top-level object of a file, by number; when a number occurs twice (an incremental
/// update), the last definition wins.
fn scan_objects(bytes: &[u8]) -> Result<BTreeMap<u32, Obj>, String> {
    let mut map = BTreeMap::new();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let mut j = i;
        match parse_object(bytes, &mut j) {
            Ok((num, obj, end)) => {
                map.insert(num, obj);
                i = if end > i { end } else { i + 1 };
            }
            Err(_) => i += 1,
        }
    }
    Ok(map)
}

/// The offset of the last `trailer` keyword of the file, searched in its last 64 KiB.
fn last_trailer(bytes: &[u8]) -> Option<usize> {
    let window = bytes.len().saturating_sub(1 << 16);
    find_bytes(&bytes[window..], b"trailer", 0).map(|p| window + p)
}

fn root_of(
    objects: &BTreeMap<u32, Obj>,
    trailer: Option<&Dict>,
    xref: Option<&Dict>,
) -> Option<Dict> {
    for source in [trailer, xref].into_iter().flatten() {
        if let Some(d) = resolve_dict(objects, source.get("Root")) {
            return Some(d.clone());
        }
    }
    objects
        .values()
        .find(|o| o.type_of().as_deref() == Some("Catalog"))
        .and_then(Obj::as_dict)
        .cloned()
}

fn info_of(
    objects: &BTreeMap<u32, Obj>,
    trailer: Option<&Dict>,
    xref: Option<&Dict>,
) -> Option<Dict> {
    for source in [trailer, xref].into_iter().flatten() {
        if let Some(d) = resolve_dict(objects, source.get("Info")) {
            return Some(d.clone());
        }
    }
    None
}

/// Objects kept inside object streams (`/Type /ObjStm`) are unpacked into the map, when they
/// are not already there as top-level objects.
fn expand_object_streams(objects: &mut BTreeMap<u32, Obj>) {
    let streams: Vec<Obj> = objects
        .values()
        .filter(|o| o.as_stream().is_some() && o.type_of().as_deref() == Some("ObjStm"))
        .cloned()
        .collect();
    for obj in streams {
        let Some((dict, _)) = obj.as_stream() else {
            continue;
        };
        let Obj::Stream { data, .. } = &obj else {
            continue;
        };
        let Ok(decoded) = decode_stream(dict, data, objects) else {
            continue;
        };
        let Some(Obj::Num(n)) = dict.get("N") else {
            continue;
        };
        let Some(Obj::Num(first)) = dict.get("First") else {
            continue;
        };
        let (count, first) = (*n as usize, *first as usize);
        let mut pairs = Vec::new();
        let mut h = 0usize;
        for _ in 0..count {
            match (
                parse_number_at(&decoded, &mut h),
                parse_number_at(&decoded, &mut h),
            ) {
                (Ok(num), Ok(off)) => pairs.push((num, off)),
                _ => break,
            }
        }
        for (num, off) in pairs {
            let mut p = first + off;
            if let Ok((body, _)) = parse_value_tuple(&decoded, &mut p) {
                objects.entry(num as u32).or_insert(body);
            }
        }
    }
}

/// One number of an object stream header, at `*i`.
fn parse_number_at(bytes: &[u8], i: &mut usize) -> Result<usize, String> {
    skip_ws(bytes, i);
    let save = *i;
    let mut j = *i;
    while bytes.get(j).is_some_and(|c| c.is_ascii_digit()) {
        j += 1;
    }
    if j == *i {
        *i = save;
        return Err("expected a number in an object stream header".into());
    }
    let v: usize = String::from_utf8_lossy(&bytes[*i..j])
        .parse()
        .map_err(|_| String::from("a number in an object stream header is too large"))?;
    *i = j;
    Ok(v)
}

/// One bare object value (the form object streams hold), with its end offset.
fn parse_value_tuple(bytes: &[u8], i: &mut usize) -> Result<(Obj, usize), String> {
    let mut p = *i;
    let value = parse_value(bytes, &mut p, 0)?;
    Ok((value, p))
}
