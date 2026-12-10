//! The toolpath view (CamCraftLabs#31, CamCraftLabs#182): the before and
//! after pictures that review-card wrote (`pictures.files`, in pairs), side by
//! side. A card with status `image` and a terminal with an image protocol
//! get the PNG pairs as inline images; every other case gets the
//! block-character plots. Under them come the PNG pairs of CamCraft's own
//! render (CamCraftLabs#183) with the card's notes: inline in a terminal
//! with an image protocol (CamCraftLabs#135), listed by name otherwise.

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
    /// The toolpath plots are images (false: block plot, even when the
    /// render pairs under them are inline).
    pub plot_images: bool,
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

/// The cell box of one side of a render pair: 48 x 18 cells keep the
/// render's 640 x 480 (4:3) shape on the 8 x 16 pixel cell that
/// `image::PIXELS` assumes, and the pair is as wide as the plot pair.
pub const RENDER_CELLS: (u16, u16) = (CELLS.0 as u16, 18);

const FOOTER: &str =
    "Feed moves in XY only, one scale for both sides; rapids, Z and offsets are not drawn.";

/// The view of a card: inline images when `protocol` is known and the card
/// has PNG plot pairs (status `image`), else the block plot. With a
/// protocol, CamCraft's render pairs under the plots are inline too.
pub fn view(e: &Entry, protocol: Option<Protocol>) -> View {
    if protocol.is_none() {
        return View {
            lines: plot_lines(e),
            ..View::default()
        };
    }
    let mut v = View::default();
    let png = pairs(e, ".png");
    if e.card.pictures.status != STATUS || png.is_empty() {
        v.lines = plot_text(e);
    } else {
        v.plot_images = true;
        let paths = programs(e);
        for (n, pair) in png.iter().enumerate() {
            let [before, after] = pair else {
                v.lines.push(format!("(unpaired image file: {})", pair[0]));
                continue;
            };
            v.lines.push(format!("=== {}", title(&paths, n, before)));
            place_pair(e, &mut v, [before, after], (CELLS.0 as u16, CELLS.1 as u16));
        }
        v.lines.push(FOOTER.to_string());
    }
    render_inline(e, &mut v);
    v
}

/// Adds the header, the two placements and the blank rows under them.
fn place_pair(e: &Entry, v: &mut View, files: [&String; 2], (cols, rows): (u16, u16)) {
    v.lines.push(header());
    let line = v.lines.len();
    for (col, f) in [(0, files[0]), (cols + 3, files[1])] {
        v.images.push(Placement {
            line,
            col,
            cols,
            rows,
            file: e.dir.join(f),
        });
    }
    v.lines
        .extend(std::iter::repeat_n(String::new(), usize::from(rows) + 1));
}

/// The render pairs (`images/...`) of the card, in card order.
fn render_files(e: &Entry) -> Vec<&String> {
    e.card
        .pictures
        .files
        .iter()
        .filter(|f| f.starts_with("images/"))
        .collect()
}

/// The title of a render pair from its file name:
/// `images/<case, / as __>__<n>-<operation>.before.png` gives
/// `<case>: <n>-<operation>`.
pub fn render_title(file: &str) -> String {
    let stem = file.strip_prefix("images/").unwrap_or(file);
    let stem = stem.strip_suffix(".before.png").unwrap_or(stem);
    match stem.rsplit_once("__") {
        Some((case, op)) => format!("{}: {op}", case.replace("__", "/")),
        None => stem.to_string(),
    }
}

/// CamCraft's render pairs as inline images, each under its title, then
/// the card's notes (why a side is blank). No pair: the notes alone.
fn render_inline(e: &Entry, v: &mut View) {
    let images = render_files(e);
    if images.is_empty() {
        render_lines(e, &mut v.lines);
        return;
    }
    v.lines.push(String::new());
    v.lines.push(format!(
        "CamCraft render, stock after each changed operation: {} pair(s) in {}",
        images.len() / 2,
        e.dir.display()
    ));
    for pair in images.chunks(2) {
        let [before, after] = pair else {
            v.lines.push(format!("(unpaired image file: {})", pair[0]));
            continue;
        };
        v.lines.push(format!("=== {}", render_title(before)));
        place_pair(e, v, [before, after], RENDER_CELLS);
    }
    for n in &e.card.pictures.notes {
        v.lines.push(format!("  note: {n}"));
    }
}

/// Lines of the block plot view: for each changed program, its path and the
/// before and after plots next to each other. Needs `2 * plot::CELLS.0 + 3` columns, plus the border.
pub fn plot_lines(e: &Entry) -> Vec<String> {
    let mut out = plot_text(e);
    render_lines(e, &mut out);
    out
}

/// The block plots of [`plot_lines`] without the render list under them.
fn plot_text(e: &Entry) -> Vec<String> {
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
    out.push(FOOTER.to_string());
    out
}

/// The PNG pairs of CamCraft's own render (the stock after each changed
/// operation) listed by name, and the card's notes on them, with paths
/// inside the card directory: the view without an image protocol.
fn render_lines(e: &Entry, out: &mut Vec<String>) {
    let images = render_files(e);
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
