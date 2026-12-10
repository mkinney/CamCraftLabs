//! The review reads of the maintainer digest: a port of
//! `cli/src/digest_review.rs` of `coor digest` (NeoTech/agent-swarm#351,
//! commit 3081f9d0, Apache-2.0): the maintainer's word for the head
//! (NeoTech/Camcraft AGENTS.md "The maintainer's word"), an open GitHub change
//! request and the open findings of a review or a plain comment (Camcraft
//! docs/process/review.md "An open change request wins"). Logic unchanged.

use std::collections::HashMap;

use super::eval::{Counted, Note, Pr, Word, same_login};
use super::render::POST_MARKER;
use super::rules::DigestRules;
use super::text::{findings, is_merge_decision, maintainer_line, reviewer_marker};

/// The maintainer's word for the head, from the newest `Maintainer:` line
/// of his account for this PR. Notes are in time order.
pub fn maintainer_word(notes: &[Note], pr: u64, head: &str, rules: &DigestRules) -> Word {
    let lines: Vec<_> = notes
        .iter()
        .filter(|note| same_login(&note.author, &rules.maintainer))
        // A posted digest holds prefilled lines: they are not his word.
        .filter(|note| !note.body.trim_start().starts_with(POST_MARKER))
        .flat_map(|note| note.body.lines())
        .filter_map(|line| maintainer_line(line, pr))
        .collect();
    let head = head.to_ascii_lowercase();
    if let Some(line) = lines.iter().rev().find(|line| line.head == head) {
        return if is_merge_decision(&line.decision, &rules.merge_decisions) {
            Word::Merge
        } else {
            Word::ForHead(line.decision.clone())
        };
    }
    lines
        .last()
        .map_or(Word::None, |line| Word::OldHead(line.head.clone()))
}

/// True when the last deciding review (approve or change request) of a
/// collaborator other than the author requests changes.
pub fn open_change_request(pr: &Pr, notes: &[Note], collaborators: &[String]) -> bool {
    let mut last: HashMap<String, bool> = HashMap::new();
    for note in notes {
        let deciding = note.state == "APPROVED" || note.state == "CHANGES_REQUESTED";
        if deciding
            && !same_login(&note.author, &pr.author)
            && collaborators.iter().any(|c| same_login(c, &note.author))
        {
            last.insert(
                note.author.to_ascii_lowercase(),
                note.state == "CHANGES_REQUESTED",
            );
        }
    }
    last.values().any(|open| *open)
}

/// The review notes with open findings, one text each. A finding ends only
/// when a clean counted review of the current head comes later and the
/// finding was on a different head.
pub fn open_findings(
    notes: &[Note],
    collaborators: &[String],
    head: &str,
    counted: &[Counted],
) -> Vec<String> {
    let mut out = Vec::new();
    for note in notes {
        let Some(sha) = reviewer_marker(&note.body) else {
            continue;
        };
        if !collaborators.iter().any(|c| same_login(c, &note.author)) {
            continue;
        }
        let found = findings(&note.body);
        if !found.any() {
            continue;
        }
        let ended = sha != head && counted.iter().any(|c| c.at > note.at);
        if ended {
            continue;
        }
        let short = sha.get(..12).unwrap_or(&sha);
        out.push(if found.not_built {
            format!("{} at {short} {}", found.describe(), note.url)
        } else {
            format!(
                "findings open at {short}: {} {}",
                found.describe(),
                note.url
            )
        });
    }
    out
}
