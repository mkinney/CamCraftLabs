//! The docked panel layout that both SolidCraft plugins share (CamCraftLabs#575): the rows that
//! fit the panel's width, the status rows, the findings list's rows and the lines of the tab All,
//! the buttons and tables of the layout, the saved report as a
//! web page (CamCraftLabs#1415), and the panel's declarations as plugin.json and the
//! component's `ui-provider.describe` give them. A layout fix made here is made for the
//! machinability and the moldability panel at once.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

pub mod call;
pub mod export;
pub mod folder;
pub mod host;
pub mod kept_rows;
pub mod layout;
pub mod lines;
pub mod notice;
pub mod overview;
pub mod page;
pub mod page_list;
pub mod rows;
pub mod steps;
pub mod switch;
pub mod unchecked;
pub mod width;
mod wit;

/// The text catalogs, shared with the analysis crates (CamCraftLabs#711).
pub use findings::catalog as text;
pub use findings::plural;

pub use layout::{Widget, Workspace, declarations, table};
pub use rows::{
    Item, SAY_ALL, SAY_FIX, SAY_MOLD, STATUS, STATUS_LEAST, STATUS_ROWS, WIDTH, cell_row,
    empty_after, item_row, item_rows, label_rows, later_status, later_status_over, line_rows,
    list_rows, mm, room, row, row_count, rows_of, say_rows, severity_id, severity_word,
    status_after_draw, status_lines, status_over, status_rows, status_sentences, text_rows, wrap,
};

/// A panel cell, as the host's `value` type holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
    Integer(i64),
    /// Whether a button is on ([`switch`]).
    Flag(bool),
}
