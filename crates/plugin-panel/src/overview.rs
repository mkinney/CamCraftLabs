//! The full list as a table of four columns (CamCraftLabs#1415), for both plugins: one line for
//! each kind of problem with what it is, where, how bad and how to fix it. The details of the
//! chosen line are a table of one column under it, which each plugin fills.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::Cell;
use crate::rows::wrap;
use serde::{Deserialize, Serialize};

/// The most characters of one cell. SolidCraft gives every column the same width and cuts what
/// does not fit; four columns have about 17 characters each in a panel of about 700 points.
pub const CELL: usize = 17;
/// The table of the lines.
pub const BIND: &str = "overview";
/// The keys of the columns, in order.
pub const KEYS: [&str; 4] = ["problem", "where", "bad", "fix"];

/// One line: the row id that a click gives back, and the four texts in the order of [`KEYS`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub id: String,
    pub cells: [String; 4],
}

/// The cells of the table. A text longer than its column goes on in the next row, which has the
/// same row id, so none is cut and a click on either row is the same click.
pub fn rows(lines: &[Line]) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    let mut k = 0;
    for line in lines {
        let texts = line.cells.each_ref().map(|t| wrap(t, CELL));
        let high = texts.iter().map(Vec::len).max().unwrap_or_default();
        for row in 0..high {
            out.push((format!("/{BIND}/{k}/id"), Cell::Text(line.id.clone())));
            for (key, text) in KEYS.iter().zip(&texts) {
                let text = text.get(row).cloned().unwrap_or_default();
                out.push((format!("/{BIND}/{k}/{key}"), Cell::Text(text)));
            }
            k += 1;
        }
    }
    out
}
