//! The block-character toolpath view (CamCraftLabs#31): the before and after
//! plots that review-card wrote (`pictures.files`, in pairs), side by side,
//! then the PNG pairs of CamCraft's own render by name (CamCraftLabs#183): a
//! terminal shows them with an image viewer, not in this view.

use crate::app::Entry;
use review_card::card::{Kind, Status};
use review_card::plot::CELLS;

/// Lines of the toolpath view: for each changed program, its path and the
/// before and after plots next to each other. Needs `2 * plot::CELLS.0 + 3` columns, plus the border.
pub fn plot_lines(e: &Entry) -> Vec<String> {
    let all = &e.card.pictures.files;
    let files: Vec<&String> = all.iter().filter(|f| !f.ends_with(".png")).collect();
    let images: Vec<&String> = all.iter().filter(|f| f.ends_with(".png")).collect();
    let mut out = Vec::new();
    if files.is_empty() {
        out.push("No toolpath plot for this head: no posted program changed.".to_string());
        out.push("The NC diff is on `d`.".to_string());
        image_lines(e, &images, &mut out);
        return out;
    }
    // The plot pairs follow the changed, added and removed programs in card order.
    let paths: Vec<&str> = e
        .card
        .outputs
        .iter()
        .filter(|o| o.kind == Kind::Program && o.status != Status::Identical)
        .map(|o| o.path.as_str())
        .collect();
    for (n, pair) in files.chunks(2).enumerate() {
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
        let title = paths
            .get(n)
            .map_or_else(|| before.replace("__", "/"), |p| (*p).to_string());
        out.push(format!("=== {title}"));
        out.push(format!(
            "{:<w$}   {}",
            "before (main)",
            "after (head)",
            w = CELLS.0
        ));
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
    image_lines(e, &images, &mut out);
    out
}

/// The PNG pairs of CamCraft's own render (the stock after each changed
/// operation) and the card's notes on them, with paths inside the card directory.
fn image_lines(e: &Entry, images: &[&String], out: &mut Vec<String>) {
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
