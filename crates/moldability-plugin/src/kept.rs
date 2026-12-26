//! The panel of the last check as the work folder keeps it (CamCraftLabs#1386), so that a button of
//! the tab Fix can draw it again without a new check: the answer and the steps, the status, the
//! list of the tab All and the text of the tab Make mold. `set-data` cannot take a row away, so a
//! panel is always cleared and drawn whole.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::report::{self, NONE_ROW};
use crate::steps::{self, Steps};
use crate::text::t;
use plugin_panel::{self as panel, Cell, WIDTH};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The file in the approved folder: the panel shows one check, so one panel is kept.
pub const FILE: &str = "moldability-panel.json";
/// The table of the tab Make mold.
pub const MOLD: &str = "mold";
/// The table of the score and the details, in the tab All.
pub const DETAILS: &str = "rating";

/// A panel: what each table shows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub steps: Steps,
    pub status: String,
    /// The score and the details.
    pub details: Vec<String>,
    /// The rows of the findings and of the hints: (row id, text).
    pub findings: Vec<(String, String)>,
    pub hints: Vec<(String, String)>,
    /// What the tab Make mold says.
    pub mold: Vec<String>,
    /// Why **Make mold** made none, when that is too long for the status rows.
    #[serde(default)]
    pub mold_told: Option<String>,
    /// The dialog values of the check (options.rs): **Fix this** checks with the stored ones, so
    /// it must know that they are the same.
    #[serde(default)]
    pub values: Value,
}

impl Kept {
    /// The panel whole, for a panel that was cleared.
    pub fn cells(&self) -> Vec<(String, Cell)> {
        let mut out = steps::cells(&self.steps.top(), &self.steps.lines());
        out.extend(report::status_after_fix(&self.status));
        // A score that says "ready" never stands without what was not checked.
        let details: Vec<String> = self
            .steps
            .open
            .iter()
            .chain(&self.details)
            .cloned()
            .collect();
        out.extend(panel::text_rows(DETAILS, &details));
        out.extend(panel::list_rows("findings", &self.findings));
        out.extend(panel::list_rows(crate::hints::BIND, &self.hints));
        let mold: Vec<String> = self.mold_told.iter().chain(&self.mold).cloned().collect();
        out.extend(panel::text_rows(MOLD, &mold));
        out
    }
}

/// A kept panel from its file; none for an empty or unreadable one (an older version's).
pub fn parse(bytes: &[u8]) -> Option<Kept> {
    serde_json::from_slice(bytes).ok()
}

/// The panel after a check that did not finish: no rows of an old check; the top and the status
/// say so, and the tab Fix and the list say what went wrong and what to do.
pub fn failed_cells(problem: &str, todo: &str) -> Vec<(String, Cell)> {
    let said = [problem, todo].map(|x| (false, x.to_string()));
    let mut out = steps::cells(&steps::unchecked(), &said);
    out.extend(report::status(&[t("status.not_checked")]));
    let lines: Vec<(String, String)> = [problem, todo]
        .iter()
        .flat_map(|t| panel::wrap(t, WIDTH))
        .map(|t| (NONE_ROW.to_string(), t))
        .collect();
    out.extend(panel::list_rows("findings", &lines));
    out
}

/// The panel before the first check: what to press, and what is checked then. `mold` is the text
/// of the tab Make mold.
pub fn first_cells(mold: &[String]) -> Vec<(String, Cell)> {
    let (top, lines) = steps::first();
    let mut out = steps::cells(&top, &lines);
    out.extend(panel::text_rows(MOLD, mold));
    out
}
