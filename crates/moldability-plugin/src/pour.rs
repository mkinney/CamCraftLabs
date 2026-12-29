//! The table of the tab Pour, the last one (CamCraftLabs#1406, part B): the advice of the `mold`
//! crate for a first pour in sand or in a metal mold, one line for each step, the safety lines
//! first. A click on a line opens its reason and sources, a second click closes it.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::report::NONE_ROW;
use crate::text::{language, t, tf};
use findings::letters::upper;
use mold::pour::{Advice, Pour};
use plugin_panel::{WIDTH, wrap};
use serde::{Deserialize, Serialize};

/// The table that the advice fills.
pub const BIND: &str = "pour";
/// The start of the row ids: `pour|<step>|<row>`, steps from 0.
const ROW: &str = "pour|";

/// The advice of a check's process, and the step that is open.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Shown {
    pub advice: Option<Pour>,
    pub open: Option<usize>,
}

/// The step that a row id names; none for a row of another table.
pub fn step(row: &str) -> Option<usize> {
    row.strip_prefix(ROW)?.split('|').next()?.parse().ok()
}

impl Shown {
    /// The advice for `process`, closed.
    pub fn of(process: &str) -> Result<Shown, String> {
        Ok(Shown {
            advice: mold::pour::advice(process)?,
            open: None,
        })
    }

    /// Opens step `k`, or closes it when it is open. Gives whether it is open now.
    pub fn press(&mut self, k: usize) -> bool {
        let there = self.advice.as_ref().is_some_and(|p| k < p.steps.len());
        self.open = (there && self.open != Some(k)).then_some(k);
        self.open.is_some()
    }

    /// The rows of the table as (row id, text).
    pub fn rows(&self) -> Vec<(String, String)> {
        let plain = |text: &str| {
            wrap(text, WIDTH)
                .into_iter()
                .map(|x| (NONE_ROW.to_string(), x))
                .collect::<Vec<_>>()
        };
        let Some(pour) = &self.advice else {
            return plain(t("pour.none"));
        };
        let mut out = plain(&pour.intro);
        let mut safety = None;
        for (k, step) in pour.steps.iter().enumerate() {
            if safety != Some(step.safety) {
                safety = Some(step.safety);
                let head = if step.safety {
                    &pour.safety
                } else {
                    &pour.order
                };
                out.extend(plain(&upper(language(), head)));
            }
            let lines = lines(k, step, self.open == Some(k));
            let id = |(i, text)| (format!("{ROW}{k}|{i}"), text);
            out.extend(lines.into_iter().enumerate().map(id));
        }
        out
    }
}

/// The rows of one step: `+` before a closed one and `-` before an open one.
fn lines(k: usize, step: &Advice, open: bool) -> Vec<String> {
    let sign = if open { "-" } else { "+" };
    let head = format!("{sign} {}. ", k + 1);
    // Wrapped without the number: in a text with no spaces it would stand on a row of its own.
    let mut out = wrap(&step.line, WIDTH - head.len());
    if let Some(first) = out.first_mut() {
        first.insert_str(0, &head);
    }
    if !open {
        return out;
    }
    out.extend(wrap(&step.more, WIDTH));
    for s in &step.sources {
        out.extend(wrap(&tf("pour.source", &[("source", &s.name)]), WIDTH));
        // Without `https://` the place in a video is one row, and a browser finds it all the same. A longer
        // address would be cut into pieces: the name says where it is, and the reply of `check` has it whole.
        let bare = |u: &String| u.trim_start_matches("https://").to_string();
        let short = |u: &String| u.chars().count() <= WIDTH;
        out.extend(s.url.iter().map(bare).filter(short));
    }
    out
}
