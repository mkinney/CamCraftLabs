//! Tells the words of a page from its HTML, for the test of the text catalog (CamCraftLabs#711).
//! Provenance: our own code.

use crate::code_text::reads_as_text;

/// True for a text. The tags and the style of a page or a picture are none.
pub fn is_text(literal: &str) -> bool {
    !literal.starts_with(".pics svg ") && reads_as_text(&without_tags(literal))
}

/// `literal` with a space for each HTML or SVG tag, and the attributes that a reader sees or
/// hears (`title`, `aria-label`, `alt`) kept as text.
fn without_tags(literal: &str) -> String {
    let plain = literal.replace("\\\"", "\"");
    let (mut out, mut rest) = (String::new(), plain.as_str());
    while let Some((before, after)) = rest.split_once('<') {
        out.push_str(before);
        let tag = after.starts_with(|c: char| c.is_ascii_alphabetic() || "/!".contains(c));
        match after.split_once('>').filter(|_| tag) {
            Some((inside, tail)) => {
                for name in [" title=\"", " aria-label=\"", " alt=\""] {
                    let value = inside.split_once(name).map(|(_, v)| v);
                    out.push(' ');
                    out.push_str(value.and_then(|v| v.split('"').next()).unwrap_or_default());
                }
                rest = tail;
            }
            None => {
                out.push('<');
                rest = after;
            }
        }
    }
    out + rest
}

#[test]
fn markup_is_no_text_but_the_words_in_it_are() {
    for markup in [
        r#"<p class=\"dim\" id=\"notes\">{notes}</p></body></html>"#,
        "<!DOCTYPE html>\n<html lang=\"{}\"><title>{}</title>",
        "<code>mold</code>",
        ".pics svg .mv-line{stroke:var(--text)}",
    ] {
        assert!(!is_text(&markup.replace("mold", "{}")), "{markup}");
    }
    for text in [
        "</ul><table><tr><th>Piece</th>",
        "<!DOCTYPE html><title>The part</title>",
        r#"<td title=\"Points off\">{}</td>"#,
        "less than {a} < {b}",
    ] {
        assert!(is_text(text), "{text}");
    }
}
