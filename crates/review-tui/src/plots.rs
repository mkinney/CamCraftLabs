//! The toolpath view (CamCraftLabs#31, CamCraftLabs#182): the before and
//! after pictures that review-card wrote (`pictures.files`, in pairs), side by
//! side. A card with status `image` and a terminal with an image protocol
//! get the PNG pairs as inline images; every other case gets the
//! block-character plots.

use std::path::PathBuf;

use crate::app::Entry;
use crate::graphics::Protocol;
use review_card::card::{Kind, Status};
use review_card::image::STATUS;
use review_card::plot::CELLS;

/// One image of the view: its first line in the view's text, its column
/// inside the border, its size in cells and its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    pub line: usize,
    pub col: u16,
    pub cols: u16,
    pub rows: u16,
    pub file: PathBuf,
}

/// The view: its text, and the images to put over the blank lines left
/// for them (none for the block plot).
#[derive(Debug, Clone, Default)]
pub struct View {
    pub lines: Vec<String>,
    pub images: Vec<Placement>,
}

/// The pairs of `pictures.files` whose names end with `ext`.
fn pairs<'a>(e: &'a Entry, ext: &str) -> Vec<&'a [String]> {
    // The files of one kind are contiguous: text pairs, then PNG pairs.
    let files = &e.card.pictures.files;
    match files.iter().position(|f| f.ends_with(ext)) {
        Some(s) => {
            let n = files[s..].iter().take_while(|f| f.ends_with(ext)).count();
            files[s..s + n].chunks(2).collect()
        }
        None => Vec::new(),
    }
}

/// The changed, added and removed programs, in card order: the plot pairs
/// follow them.
fn programs(e: &Entry) -> Vec<&str> {
    e.card
        .outputs
        .iter()
        .filter(|o| o.kind == Kind::Program && o.status != Status::Identical)
        .map(|o| o.path.as_str())
        .collect()
}

fn title(paths: &[&str], n: usize, file: &str) -> String {
    paths
        .get(n)
        .map_or_else(|| file.replace("__", "/"), |p| (*p).to_string())
}

fn header() -> String {
    format!("{:<w$}   {}", "before (main)", "after (head)", w = CELLS.0)
}

/// The view of a card: inline images when `protocol` is known and the card
/// has PNG pairs (status `image`), else the block plot.
pub fn view(e: &Entry, protocol: Option<Protocol>) -> View {
    let png = pairs(e, ".png");
    if protocol.is_none() || e.card.pictures.status != STATUS || png.is_empty() {
        return View {
            lines: plot_lines(e),
            images: Vec::new(),
        };
    }
    let paths = programs(e);
    let mut v = View::default();
    let (cols, rows) = (CELLS.0 as u16, CELLS.1 as u16);
    for (n, pair) in png.iter().enumerate() {
        let [before, after] = pair else {
            v.lines.push(format!("(unpaired image file: {})", pair[0]));
            continue;
        };
        v.lines.push(format!("=== {}", title(&paths, n, before)));
        v.lines.push(header());
        let line = v.lines.len();
        for (col, f) in [(0, before), (cols + 3, after)] {
            v.images.push(Placement {
                line,
                col,
                cols,
                rows,
                file: e.dir.join(f),
            });
        }
        v.lines
            .extend(std::iter::repeat_n(String::new(), CELLS.1 + 1));
    }
    v.lines.push(
        "Feed moves in XY only, one scale for both sides; rapids, Z and offsets are not drawn."
            .to_string(),
    );
    v
}

/// Lines of the block plot view: for each changed program, its path and the
/// before and after plots next to each other. Needs `2 * plot::CELLS.0 + 3` columns, plus the border.
pub fn plot_lines(e: &Entry) -> Vec<String> {
    let text = pairs(e, ".txt");
    let mut out = Vec::new();
    if text.is_empty() {
        out.push("No toolpath plot for this head: no posted program changed.".to_string());
        out.push("The NC diff is on `d`.".to_string());
        return out;
    }
    let paths = programs(e);
    for (n, pair) in text.iter().enumerate() {
        let [before, after] = pair else {
            out.push(format!("(unpaired plot file: {})", pair[0]));
            continue;
        };
        let read = |f: &str| -> Vec<String> {
            match std::fs::read_to_string(e.dir.join(f)) {
                Ok(t) => t.lines().map(str::to_string).collect(),
                Err(err) => vec![format!("(plot unreadable: {err})")],
            }
        };
        out.push(format!("=== {}", title(&paths, n, before)));
        out.push(header());
        let (mut b, mut a) = (read(before), read(after));
        for side in [&mut b, &mut a] {
            if side.iter().all(|l| l.chars().all(|c| c == '\u{2800}')) {
                side.insert(0, "(no feed move in XY)".to_string());
            }
        }
        for i in 0..b.len().max(a.len()) {
            let l = b.get(i).map_or("", String::as_str);
            let pad = CELLS.0.saturating_sub(l.chars().count());
            out.push(format!(
                "{l}{}   {}",
                " ".repeat(pad),
                a.get(i).map_or("", String::as_str)
            ));
        }
        out.push(String::new());
    }
    out.push(
        "Feed moves in XY only, one scale for both sides; rapids, Z and offsets are not drawn."
            .to_string(),
    );
    out
}
