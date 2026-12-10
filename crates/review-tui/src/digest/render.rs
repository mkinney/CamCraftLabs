//! The text of one PR of the maintainer digest: a port of
//! `cli/src/digest_render.rs` and of `one_line` (`cli/src/error.rs`) and
//! `sort` (`cli/src/digest_eval.rs`) of `coor digest` (NeoTech/agent-swarm#351,
//! commit 3081f9d0, Apache-2.0): the mark line, the head line and the
//! prefilled `Maintainer:` line of NeoTech/Camcraft docs/process/merge.md.
//! Changed from upstream: the date is passed as `YYYY-MM-DD`; the digest
//! header and `--post` are not ported (the TUI posts nothing).

use super::eval::{Entry, Word};

/// The first line of a posted digest comment.
pub const POST_MARKER: &str = "<!-- coor-digest -->";
/// The longest title in the digest.
const TITLE_CHARS: usize = 72;

/// GitHub text as one line: control characters become spaces, at most 300
/// characters.
pub fn one_line(text: &str) -> String {
    let mut out: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(300)
        .collect();
    if text.chars().count() > 300 {
        out.push_str("...");
    }
    out
}

/// The `Maintainer:` line that approves a PR at this head, with the
/// decision and his words left for him.
pub fn maintainer_line(pr: u64, head: &str, date: &str) -> String {
    format!("Maintainer: #{pr} · {head} · <decision> · \"<his words>\" · {date}")
}

fn title(text: &str) -> String {
    let flat = one_line(text);
    if flat.chars().count() <= TITLE_CHARS {
        return flat;
    }
    let mut cut: String = flat.chars().take(TITLE_CHARS - 3).collect();
    cut.push_str("...");
    cut
}

fn short(sha: &str) -> &str {
    sha.get(..12).unwrap_or(sha)
}

/// The mark word: `REVIEWED` or `wait`.
pub fn mark(entry: &Entry) -> &'static str {
    if entry.reviewed() { "REVIEWED" } else { "wait" }
}

/// The priority word: `P1` .. or `P-`.
pub fn priority(entry: &Entry) -> String {
    entry
        .priority
        .map_or_else(|| "P-".to_string(), |i| format!("P{}", i + 1))
}

/// The wait reasons, comma separated.
pub fn reasons(entry: &Entry) -> String {
    let words: Vec<String> = entry.reasons.iter().map(|r| r.word()).collect();
    words.join(", ")
}

/// The three lines of one PR, as `coor digest` prints them.
pub fn entry_block(entry: &Entry, date: &str) -> String {
    let pr = &entry.pr;
    let mut out = format!(
        "{:<8} #{} {} {} · {} · waits: {}\n",
        mark(entry),
        pr.number,
        priority(entry),
        one_line(&pr.author),
        title(&pr.title),
        reasons(entry)
    );
    let mut detail = format!(
        "      head {} · reviews {}/{} at head",
        one_line(&pr.head),
        entry.counted.len(),
        entry.needed
    );
    if !entry.counted.is_empty() {
        let names: Vec<String> = entry
            .counted
            .iter()
            .map(|c| format!("{} {}", one_line(&c.agent), one_line(&c.url)))
            .collect();
        detail.push_str(&format!(": {}", names.join(", ")));
    }
    if !entry.old_reviews.is_empty() {
        let heads: Vec<&str> = entry.old_reviews.iter().map(|s| short(s)).collect();
        detail.push_str(&format!(" · reviewed at old head {}", heads.join(", ")));
    }
    detail.push_str(&format!(
        " · {} · CI {}",
        one_line(&pr.mergeable),
        pr.ci.word()
    ));
    match &entry.word {
        Word::OldHead(old) => detail.push_str(&format!(
            " · Maintainer: line is for old head {}: head moved, a new line is needed",
            short(old)
        )),
        Word::ForHead(decision) => detail.push_str(&format!(
            " · his word for this head (not a merge decision): \"{}\"",
            one_line(decision)
        )),
        Word::None | Word::Merge => {}
    }
    if !entry.reviewed() {
        detail.push_str(&format!(" · not reviewed: {}", entry.missing.join(", ")));
    }
    out.push_str(&detail);
    out.push('\n');
    out.push_str(&format!(
        "      {}\n",
        maintainer_line(pr.number, &one_line(&pr.head), date)
    ));
    out
}

/// The digest order: reviewed first, then the priority (none last), then
/// the oldest, then the number.
pub fn order_key(entry: &Entry) -> (bool, usize, u64, u64) {
    (
        !entry.reviewed(),
        entry.priority.unwrap_or(usize::MAX),
        entry.pr.created_at,
        entry.pr.number,
    )
}
