//! Reading of git range-diff output (CamCraftLabs#117): one line per commit
//! pair, matched by the shape of the line. Git pads the counter to the width
//! of the larger range, so a line of a range with ten or more commits starts
//! with a space, and the inner diff of a `!` pair follows its line, indented.
//! Source: git's documented range-diff; our own parsing.

use serde::Serialize;

/// One line of the range-diff, as git prints it. `old`/`new` are the
/// abbreviated shas, or None for the `-------` side of a `>` or `<` line.
#[derive(Debug, Clone, Serialize)]
pub struct RangeDiffLine {
    pub mark: String,
    pub old: Option<String>,
    pub new: Option<String>,
    pub subject: String,
}

/// The range-diff lines git prints: the lines with the shape of a range-diff
/// line, in order. A line without that shape — the indented inner diff of a
/// `!` pair — is left out; a caller that gets no line at all reads the output
/// as not what it expects.
pub fn parse(out: &str) -> Vec<RangeDiffLine> {
    let mut lines = Vec::new();
    for line in out.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let f: Vec<&str> = trimmed.split_whitespace().collect();
        if !is_data_line(&f) {
            continue;
        }
        lines.push(RangeDiffLine {
            mark: f[2].to_string(),
            old: side(f[1]),
            new: side(f[4]),
            subject: f[5..].join(" "),
        });
    }
    lines
}

/// A range-diff line: counter, sha or `-------`, mark, counter, sha or
/// `-------`, and an optional subject.
fn is_data_line(f: &[&str]) -> bool {
    f.len() >= 5
        && is_counter(f[0])
        && is_sha(f[1])
        && matches!(f[2], "=" | "!" | ">" | "<")
        && is_counter(f[3])
        && is_sha(f[4])
}

/// The commit counter of one side: a number or `-`, with a colon.
fn is_counter(s: &str) -> bool {
    match s.strip_suffix(':') {
        Some(digits) => {
            digits == "-" || (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        }
        None => false,
    }
}

/// One side's sha, or the dash placeholder of the side a `>` or `<` line has
/// none of. Git pads the placeholder to the sha width: a repo that abbreviates
/// shas to nine characters prints nine dashes.
fn is_sha(s: &str) -> bool {
    if !s.is_empty() && s.bytes().all(|b| b == b'-') {
        return true;
    }
    (7..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn side(s: &str) -> Option<String> {
    if !s.is_empty() && s.bytes().all(|b| b == b'-') {
        None
    } else {
        Some(s.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_equal_and_marked_lines() {
        let out = "1:  abc1234 = 1:  def5678 first\n\
                   -:  ------- > 2:  9aa0000 second\n\
                   2:  abc1234 < -:  ------- third\n\
                   1:  abc1234 ! 1:  def5678 fourth\n\
                   \x20   @@ Metadata\n\
                   \x20    Author: t\n";
        let lines = parse(out);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].mark, "=");
        assert_eq!(lines[1].mark, ">");
        assert_eq!(lines[1].old, None);
        assert_eq!(lines[2].mark, "<");
        assert_eq!(lines[2].new, None);
        assert_eq!(lines[3].mark, "!");
        assert_eq!(lines[0].subject, "first");
    }

    #[test]
    fn parses_padded_counters_and_skips_continuations() {
        // A range of ten or more commits: git pads the counter to two digits,
        // so every data line starts with a space, and the inner diff of the
        // `!` pair follows, indented. The replay of CamCraftLabs#117 found
        // this: a 23-commit range parsed as no line at all.
        let out = " 1:  abc1234 =  1:  def5678 first\n\
                   -:  ------- > 10:  9aa0000 tenth\n\
                   10:  abc1234 ! 10:  def5678 tenth\n\
                   \x20   @@ -1 +1 @@\n\
                   \x20    -old line\n";
        let lines = parse(out);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].mark, "=");
        assert_eq!(lines[0].subject, "first");
        assert_eq!(lines[1].mark, ">");
        assert_eq!(lines[1].old, None);
        assert_eq!(lines[1].new, Some("9aa0000".to_string()));
        assert_eq!(lines[2].mark, "!");
    }

    #[test]
    fn parses_a_padded_dash_placeholder() {
        // The `-------` placeholder is padded to the sha width: a repo that
        // abbreviates shas to nine characters prints nine dashes. The replay
        // of CamCraftLabs#117 found this: every `>` and `<` line of such a
        // repo parsed as none.
        let lines = parse("-:  --------- > 2:  a78d2be9d a fix");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].mark, ">");
        assert_eq!(lines[0].old, None);
        assert_eq!(lines[0].new, Some("a78d2be9d".to_string()));
        let lines = parse("2:  a78d2be9d < -:  --------- a drop");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].mark, "<");
        assert_eq!(lines[0].old, Some("a78d2be9d".to_string()));
        assert_eq!(lines[0].new, None);
    }

    #[test]
    fn skips_a_line_that_is_not_a_range_diff_line() {
        assert!(parse("hello world").is_empty());
        assert!(parse("1:  abc1234 ? 1:  def5678 x").is_empty());
        assert!(parse("1:  zzz1234 = 1:  def5678 x").is_empty());
    }

    #[test]
    fn keeps_a_subject_with_spaces() {
        let lines = parse("1:  abc1234 = 1:  def5678 a fix round for the review");
        assert_eq!(lines[0].subject, "a fix round for the review");
    }
}
