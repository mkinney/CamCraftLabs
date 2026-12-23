//! Text and number checks of the wire EDM machine files: ids, lengths, and no file name or
//! path in any text (CamCraftLabs#590). Provenance: our own rules, for AGENTS.md "Private data".

pub(super) fn is_id(s: &str) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub(super) fn positive(at: &str, v: f64) -> Result<(), String> {
    if v > 0.0 && v.is_finite() {
        Ok(())
    } else {
        Err(format!("{at}: {v} is not a positive length"))
    }
}

/// A text is not empty, has no outer space, and is not a file name or a path.
pub(super) fn text_ok(at: &str, s: &str) -> Result<(), String> {
    if s.trim().is_empty() || s.trim() != s {
        return Err(format!("{at}: empty text or outer space"));
    }
    if s.split_whitespace().any(is_path_word) {
        return Err(format!("{at}: `{s}` looks like a file name or a path"));
    }
    Ok(())
}

/// A word is a path: a backslash, a `~`, a `./` or `../`, a file extension, a slash at its
/// start with text after it (the lone `/` of a formula is not), or a slash between folder
/// names. A slash between model numbers or in a date ("240/440", "CC/SL/SLP",
/// "10/2026") is not: there each part has a digit or is in capitals.
fn is_path_word(w: &str) -> bool {
    let w = w.trim_matches(|c: char| "()[],;:\"'".contains(c));
    let lower = w.to_ascii_lowercase();
    let ext = [
        ".pdf", ".txt", ".doc", ".htm", ".toml", ".json", ".md", ".zip",
    ];
    if w.contains('\\')
        || w.contains('~')
        || w.contains("./")
        || (w.len() > 1 && w.starts_with('/'))
        || ext.iter().any(|e| lower.contains(e))
    {
        return true;
    }
    w.contains('/')
        && w.split('/').any(|part| {
            !part.is_empty()
                && !part.chars().any(|c| c.is_ascii_digit())
                && part.chars().any(|c| c.is_ascii_lowercase())
        })
}
