//! The toolpath view (CamCraftLabs#31, CamCraftLabs#182, CamCraftLabs#135):
//! the before and after pictures that review-card wrote (`pictures.files`, in
//! pairs), side by side. A card with status `image` and a terminal with an
//! image protocol get the PNG pairs - the plots and CamCraft's own render
//! pairs (CamCraftLabs#183) - as inline images; every other case gets the
//! block-character plots, with the render pairs listed by name under them
//! and the card's notes.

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

/// The plot pairs (`plots/...`) of `pictures.files` whose names end with
/// `ext`. CamCraft's render pairs (`images/...`) are not plots.
fn pairs<'a>(e: &'a Entry, ext: &str) -> Vec<&'a [String]> {
    // The files of one kind are contiguous: text pairs, then PNG plot pairs,
    // then the render pairs.
    let files = &e.card.pictures.files;
    let plot = |f: &String| f.starts_with("plots/") && f.ends_with(ext);
    match files.iter().position(plot) {
        Some(s) => {
            let n = files[s..].iter().take_while(|f| plot(f)).count();
            files[s..s + n].chunks(2).collect()
        }
        None => Vec::new(),
    }
}

/// The render pairs (`images/....png`) of `pictures.files`: CamCraft's own
/// render (CamCraftLabs#183) after the plot pairs, in the same order.
fn render_pairs(e: &Entry) -> Vec<&[String]> {
    let files = &e.card.pictures.files;
    let is = |f: &String| f.starts_with("images/") && f.ends_with(".png");
    match files.iter().position(is) {
        Some(s) => {
            let n = files[s..].iter().take_while(|f| is(f)).count();
            files[s..s + n].chunks(2).collect()
        }
        None => Vec::new(),
    }
}

/// The title of a render pair: the case path and the operation, from the
/// file name `images/<case>__<n>-<operation>.before.png`. The operation is
/// the key with its spaces and punctuation replaced by `_` (review-card's
/// `file_part`), so it reads as the key did before the file name did.
fn render_title(file: &str) -> String {
    let stem = file
        .strip_prefix("images/")
        .and_then(|s| s.strip_suffix(".before.png"))
        .unwrap_or(file);
    match stem.rsplit_once("__") {
        Some((case, op)) => format!("{} {op}", case.replace("__", "/")),
        None => stem.to_string(),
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
    let renders = render_pairs(e);
    if protocol.is_none()
        || e.card.pictures.status != STATUS
        || (png.is_empty() && renders.is_empty())
    {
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
    if !png.is_empty() {
        v.lines.push(
            "Feed moves in XY only, one scale for both sides; rapids, Z and offsets are not drawn."
                .to_string(),
        );
    }
    render_images(e, &mut v, cols, rows);
    v
}

/// The PNG pairs of CamCraft's own render (CamCraftLabs#183) as inline
/// images under the plots, with the card's notes on them (CamCraftLabs#135).
fn render_images(e: &Entry, v: &mut View, cols: u16, rows: u16) {
    let renders = render_pairs(e);
    let notes = &e.card.pictures.notes;
    if renders.is_empty() && notes.is_empty() {
        return;
    }
    v.lines.push(String::new());
    v.lines.push(format!(
        "CamCraft render, stock after each changed operation: {} pair(s)",
        renders.len()
    ));
    for pair in renders.iter() {
        let [before, after] = pair else {
            v.lines.push(format!("(unpaired image file: {})", pair[0]));
            continue;
        };
        v.lines.push(format!("=== {}", render_title(before)));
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
    for n in notes {
        v.lines.push(format!("  note: {n}"));
    }
}

/// Lines of the block plot view: for each changed program, its path and the
/// before and after plots next to each other. Needs `2 * plot::CELLS.0 + 3` columns, plus the border.
pub fn plot_lines(e: &Entry) -> Vec<String> {
    let text = pairs(e, ".txt");
    let mut out = Vec::new();
    if text.is_empty() {
        out.push("No toolpath plot for this head: no posted program changed.".to_string());
        out.push("The NC diff is on `d`.".to_string());
        render_lines(e, &mut out);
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
    render_lines(e, &mut out);
    out
}

/// The PNG pairs of CamCraft's own render (the stock after each changed
/// operation) and the card's notes on them, with paths inside the card directory.
fn render_lines(e: &Entry, out: &mut Vec<String>) {
    let images: Vec<&String> = e
        .card
        .pictures
        .files
        .iter()
        .filter(|f| f.starts_with("images/"))
        .collect();
    let notes = &e.card.pictures.notes;
    if images.is_empty() && notes.is_empty() {
        return;
    }
    out.push(String::new());
    out.push(format!(
        "CamCraft render, stock after each changed operation: {} pair(s) in {}",
        images.len() / 2,
        e.dir.display()
    ));
    for pair in images.chunks(2) {
        out.push(format!(
            "  {}",
            pair.iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("  ")
        ));
    }
    for n in notes {
        out.push(format!("  note: {n}"));
    }
}
