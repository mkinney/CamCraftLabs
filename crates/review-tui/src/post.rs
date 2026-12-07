//! What a sign, hold or ask would post (CamCraftLabs#31). Only the dry run
//! exists: it returns the lines that a live post would send and sends nothing.
//! Live posting is enabled only when the maintainer adopts the tool. The line
//! format is the `Maintainer:` line of CamCraft's AGENTS.md ("The maintainer's
//! word"); the time functions are the civil-calendar algorithms of H. Hinnant.

use std::time::{SystemTime, UNIX_EPOCH};

pub const REPO: &str = "NeoTech/Camcraft";
pub const HOLD_LABEL: &str = "held-for-merge";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// A `Maintainer:` line for the exact head.
    Sign {
        pr: u64,
        head: String,
        words: String,
    },
    /// The label `held-for-merge`.
    Hold { pr: u64 },
    /// A question on the PR.
    Ask { pr: u64, text: String },
}

/// Days since 1970-01-01 to (year, month, day).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// (year, month, day) to days since 1970-01-01.
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = i64::from(if m > 2 { m - 3 } else { m + 9 });
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The UTC date `YYYY-MM-DD` of a Unix time in seconds.
pub fn utc_date(secs: u64) -> String {
    let (y, m, d) = civil((secs / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Unix seconds of an ISO time `YYYY-MM-DDTHH:MM:SSZ`.
pub fn parse_iso(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    let num = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    if b.len() < 19 || b[4] != b'-' || b[10] != b'T' {
        return None;
    }
    let days = days_from_civil(num(0, 4)?, num(5, 7)? as u32, num(8, 10)? as u32);
    let secs = days * 86_400 + num(11, 13)? * 3600 + num(14, 16)? * 60 + num(17, 19)?;
    u64::try_from(secs).ok()
}

/// The `Maintainer:` line of a PR head. The words must not be empty; a quote
/// in them becomes an apostrophe and a line break a space, so that the line
/// stays one line with one quoted part.
pub fn sign_line(pr: u64, head: &str, words: &str, date: &str) -> Result<String, String> {
    if !review_card::is_full_sha(head) {
        return Err("the head is not a full 40-digit sha".to_string());
    }
    let words: String = words
        .trim()
        .chars()
        .map(|c| match c {
            '"' => '\'',
            '\n' | '\r' => ' ',
            c => c,
        })
        .collect();
    if words.is_empty() {
        return Err("write your words first".to_string());
    }
    Ok(format!(
        "Maintainer: #{pr} · {head} · approve · \"{words}\" · {date}"
    ))
}

/// What the action would post; nothing is sent.
pub fn dry_run(action: &Action, date: &str) -> Result<Vec<String>, String> {
    Ok(match action {
        Action::Sign { pr, head, words } => vec![
            format!("DRY RUN: would post on {REPO}#{pr}, from your own account:"),
            format!("  {}", sign_line(*pr, head, words, date)?),
        ],
        Action::Hold { pr } => {
            vec![format!(
                "DRY RUN: would add the label `{HOLD_LABEL}` to {REPO}#{pr}"
            )]
        }
        Action::Ask { pr, text } => {
            if text.trim().is_empty() {
                return Err("write your question first".to_string());
            }
            vec![
                format!("DRY RUN: would post on {REPO}#{pr}, from your own account:"),
                format!("  {}", text.trim()),
            ]
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn dates_are_utc_civil_dates() {
        assert_eq!(utc_date(0), "1970-01-01");
        assert_eq!(utc_date(1_796_515_200), "2026-12-06");
        assert_eq!(utc_date(1_709_164_800), "2024-02-29");
    }

    #[test]
    fn iso_time_parses_and_round_trips() {
        let t = parse_iso("2026-12-06T08:30:15Z").unwrap();
        assert_eq!(utc_date(t), "2026-12-06");
        assert_eq!(t % 86_400, 8 * 3600 + 30 * 60 + 15);
        assert_eq!(parse_iso("garbage"), None);
    }

    #[test]
    fn sign_line_has_the_exact_format() {
        let l = sign_line(42, HEAD, "  fine by me ", "2026-12-06").unwrap();
        assert_eq!(
            l,
            format!("Maintainer: #42 · {HEAD} · approve · \"fine by me\" · 2026-12-06")
        );
    }

    #[test]
    fn sign_line_refuses_a_short_head_and_empty_words() {
        assert!(sign_line(1, "abc123", "ok", "2026-12-06").is_err());
        assert!(sign_line(1, HEAD, "  ", "2026-12-06").is_err());
    }

    #[test]
    fn quotes_and_breaks_in_words_cannot_break_the_line() {
        let l = sign_line(1, HEAD, "say \"yes\"\nnow", "2026-12-06").unwrap();
        assert!(l.contains("\"say 'yes' now\""));
        assert_eq!(l.lines().count(), 1);
    }

    #[test]
    fn dry_run_says_what_it_would_post() {
        let sign = dry_run(
            &Action::Sign {
                pr: 9,
                head: HEAD.into(),
                words: "ok".into(),
            },
            "2026-12-06",
        )
        .unwrap();
        assert!(sign[0].starts_with("DRY RUN: would post on NeoTech/Camcraft#9"));
        assert!(sign[1].contains("Maintainer: #9"));
        let hold = dry_run(&Action::Hold { pr: 9 }, "d").unwrap();
        assert!(hold[0].contains("held-for-merge"));
        assert!(
            dry_run(
                &Action::Ask {
                    pr: 9,
                    text: " ".into()
                },
                "d"
            )
            .is_err()
        );
    }
}
