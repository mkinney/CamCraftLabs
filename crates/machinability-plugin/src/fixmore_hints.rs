//! What the Apply fix buttons do for each finding of a rating (CamCraftLabs#312), for the
//! panel's status line when a row is clicked: the fixes of its rule with what each would do (or
//! why it cannot), or, for a rule with no automatic fix (MACH-THIN-WALL, MACH-UNDERCUT,
//! MACH-TRAVEL, ...), the rule's suggested changes as text. Split from fixmore.rs.
//! Provenance: our own code; the suggestions are those of data/machinability/rules.json.

use machinability::Analysis;
use machinability::Settings;
use machinability::fix::{SHARP_CORNER, default_radius};
use machinability::holefix;
use serde::Serialize;
use serde_json::Value;

/// The longest hint, in bytes.
pub const HINT_BYTES: usize = 900;

/// The hint of each finding, stored once per distinct text: `rows[i]` is the index in `texts`
/// of finding `i + 1`'s hint.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hints {
    pub texts: Vec<String>,
    pub rows: Vec<usize>,
}

impl Hints {
    /// The hint of finding `n` (from 1) in a stored [`Hints`].
    pub fn get(stored: &Value, n: usize) -> Option<String> {
        let i = stored.get("rows")?.get(n.checked_sub(1)?)?.as_u64()?;
        let i = usize::try_from(i).ok()?;
        stored.get("texts")?.get(i)?.as_str().map(String::from)
    }
}

/// The hints of a rating; `offers` are [`holefix::offers`] of the same part.
pub fn hints(a: &Analysis, s: &Settings, offers: &[holefix::Offer]) -> Hints {
    let mut out = Hints {
        texts: Vec::new(),
        rows: Vec::new(),
    };
    for (i, f) in a.report.findings.iter().enumerate() {
        let mine: Vec<String> = offers
            .iter()
            .filter(|o| o.finding == i + 1)
            .map(|o| {
                if o.ok {
                    format!("{}: {}", o.title, o.text)
                } else {
                    format!("{}: not here ({})", o.title, o.text)
                }
            })
            .collect();
        let text = if f.rule_id == SHARP_CORNER {
            format!(
                "Apply fix: Fix this corner, Fix all like this or Fix all sharp corners round it with R{:.2}. One Undo takes a fix back.",
                default_radius(s)
            )
        } else if !mine.is_empty() {
            format!("Apply fix: {}. One Undo takes a fix back.", mine.join("; "))
        } else if !f.suggestions.is_empty() {
            let list: Vec<&str> = f.suggestions.iter().map(|x| x.fix.as_str()).collect();
            format!(
                "No Apply fix for {}. What to change: {}",
                f.rule_id,
                list.join(" Or: ")
            )
        } else if let Some(why) = &f.no_safe_suggestion {
            format!("No Apply fix for {}: {why}", f.rule_id)
        } else {
            format!("No Apply fix for {}.", f.rule_id)
        };
        let text = crate::fix::clip(&text, HINT_BYTES);
        let k = match out.texts.iter().position(|t| *t == text) {
            Some(k) => k,
            None => {
                out.texts.push(text);
                out.texts.len() - 1
            }
        };
        out.rows.push(k);
    }
    out
}
