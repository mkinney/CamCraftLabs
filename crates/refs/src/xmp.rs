// Reading the fields of an XMP metadata packet (title, creators, publisher, date) without a
// full XML reader: the packets we read hold plain fields and `rdf:li` lists; written from the
// public XMP 1.0 specification; CamCraftLabs#20. No code copied.

use crate::pdftext::clean_text;

/// One field of the XMP packet: the text of its first element.
pub(crate) fn xmp_field(xmp: Option<&str>, tag: &str) -> Option<String> {
    xmp_items(xmp, tag).into_iter().next()
}

/// Every element of one XMP field: the `rdf:li` items of a list, or the field's own text.
pub(crate) fn xmp_items(xmp: Option<&str>, tag: &str) -> Vec<String> {
    let Some(x) = xmp else {
        return Vec::new();
    };
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let Some(p) = x.find(&open) else {
        return Vec::new();
    };
    let after = p + open.len();
    let ok = x
        .as_bytes()
        .get(after)
        .is_none_or(|&c| matches!(c, b' ' | b'>' | b'/' | b'\t' | b'\r' | b'\n'));
    if !ok {
        return Vec::new();
    }
    let Some(gt) = x[after..].find('>') else {
        return Vec::new();
    };
    let start = after + gt + 1;
    let Some(end) = x[start..].find(&close) else {
        return Vec::new();
    };
    let content = &x[start..start + end];
    let mut out = Vec::new();
    if content.contains("<rdf:li") {
        let mut rest = content;
        while let Some(lp) = rest.find("<rdf:li") {
            let Some(g) = rest[lp + "<rdf:li".len()..].find('>') else {
                break;
            };
            let s = lp + "<rdf:li".len() + g + 1;
            let Some(e) = rest[s..].find("</rdf:li>") else {
                break;
            };
            let item = clean_text(&xml_unescape(&strip_tags(&rest[s..s + e])));
            if !item.is_empty() {
                out.push(item);
            }
            rest = &rest[s + e + "</rdf:li>".len()..];
        }
    } else {
        let item = clean_text(&xml_unescape(&strip_tags(content)));
        if !item.is_empty() {
            out.push(item);
        }
    }
    out
}

/// The text with any `<...>` markup taken out (the fields we read hold text or `rdf:li` items).
fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

/// The XML entities of an XMP value: the five named ones and `&#NN;` / `&#xNN;`.
fn xml_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '&' {
            out.push(c);
            continue;
        }
        let mut entity = String::new();
        let mut terminated = false;
        while let Some(&e) = chars.peek() {
            if e == ';' {
                chars.next();
                terminated = true;
                break;
            }
            entity.push(e);
            chars.next();
            if entity.len() > 10 {
                break;
            }
        }
        match entity.as_str() {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            _ => {
                if let Some(digits) = entity.strip_prefix('#') {
                    let v = match digits.strip_prefix(['x', 'X']) {
                        Some(h) => u32::from_str_radix(h, 16).ok(),
                        None => digits.parse::<u32>().ok(),
                    };
                    if let Some(c) = v.and_then(char::from_u32) {
                        out.push(c);
                        continue;
                    }
                }
                // An entity the input did not close with `;` is written back as it was read:
                // no `;` is added that was not in the packet.
                out.push('&');
                out.push_str(&entity);
                if terminated {
                    out.push(';');
                }
            }
        }
    }
    out
}
