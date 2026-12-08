//! Key and field rules of ncfacts (docs/ncfacts.md). Our own rules, CamCraftLabs#2.

use crate::fact::Fact;

/// Checks one fact. `file_control` is the data file's stem when the fact came from a file.
pub fn check_fact(f: &Fact, file_control: Option<&str>) -> Result<(), String> {
    if !is_id(&f.control) {
        return Err(format!(
            "control {:?} is not a lower-case id (a-z, 0-9, -)",
            f.control
        ));
    }
    if let Some(stem) = file_control
        && stem != f.control
    {
        return Err(format!(
            "control {:?} does not match file {stem}.jsonl",
            f.control
        ));
    }
    if !is_snake(&f.predicate) {
        return Err(format!("predicate {:?} is not snake_case", f.predicate));
    }
    text("subject", &f.subject, false)?;
    text("qualifier", &f.qualifier, true)?;
    text("object", &f.object, false)?;
    text("source", &f.source, false)?;
    text("extractor", &f.extractor, false)?;
    if let Some(n) = &f.note {
        text("note", n, false)?;
    }
    if let Some(e) = &f.edition {
        text("edition", e, false)?;
    }
    if f.pdf_page == 0 {
        return Err("pdf_page must be 1 or more".into());
    }
    if let Some(p) = f.printed_page
        && p == 0
    {
        return Err("printed_page must be 1 or more".into());
    }
    if let Some(u) = &f.url {
        text("url", u, false)?;
        if !u.starts_with("https://") {
            return Err(format!(
                "url {u:?} is not an https link (only freely published documents)"
            ));
        }
    }
    if let Some(h) = &f.source_sha256 {
        text("source_sha256", h, false)?;
        if h.len() != 64
            || !h
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(format!(
                "source_sha256 {h:?} is not 64 lower-case hex characters"
            ));
        }
    }
    if !is_date(&f.extracted_at) {
        return Err(format!(
            "extracted_at {:?} is not YYYY-MM-DD",
            f.extracted_at
        ));
    }
    Ok(())
}

/// Checks that facts are in strictly increasing sort order (sorted, no duplicate claims).
pub fn check_order(facts: &[Fact]) -> Result<(), String> {
    for (i, w) in facts.windows(2).enumerate() {
        if w[0].sort_key() >= w[1].sort_key() {
            let what = if w[0].sort_key() == w[1].sort_key() {
                "duplicates"
            } else {
                "sorts before"
            };
            return Err(format!("line {} {what} line {}", i + 2, i + 1));
        }
    }
    Ok(())
}

fn is_id(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b[0].is_ascii_alphanumeric()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

fn is_snake(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

fn text(field: &str, s: &str, may_be_empty: bool) -> Result<(), String> {
    if s.is_empty() {
        return if may_be_empty {
            Ok(())
        } else {
            Err(format!("{field} is empty"))
        };
    }
    if s.trim() != s {
        return Err(format!("{field} {s:?} has leading or trailing space"));
    }
    if s.chars().any(char::is_control) {
        return Err(format!("{field} {s:?} has a control character"));
    }
    Ok(())
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if !(digits(0..4) && digits(5..7) && digits(8..10)) {
        return false;
    }
    let num = |r: std::ops::Range<usize>| s[r].parse::<u32>().unwrap_or(0);
    let (y, m, d) = (num(0..4), num(5..7), num(8..10));
    (1..=days_in_month(y, m)).contains(&d)
}

/// Days of month `m` (1-12) in year `y`, Gregorian calendar; 0 for a month out of range.
fn days_in_month(y: u32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400) => 29,
        2 => 28,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_dates() {
        assert!(is_id("haas-ngc-mill"));
        assert!(!is_id("Haas"));
        assert!(!is_id("-x"));
        assert!(is_snake("in_modal_group"));
        assert!(!is_snake("InModal"));
        assert!(is_date("2026-12-06"));
        assert!(!is_date("2026-13-06"));
        assert!(!is_date("2026/12/06"));
        assert!(!is_date("2026-02-31"));
        assert!(!is_date("2026-04-31"));
        assert!(!is_date("2026-02-29"));
        assert!(is_date("2028-02-29"));
        assert!(!is_date("2100-02-29"));
        assert!(is_date("2000-02-29"));
        assert!(!is_date("2026-12-00"));
    }

    #[test]
    fn text_rules() {
        assert!(text("q", "", true).is_ok());
        assert!(text("s", "", false).is_err());
        assert!(text("s", " G43", false).is_err());
        assert!(text("s", "a\nb", false).is_err());
    }
}
