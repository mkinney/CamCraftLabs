//! The block-character toolpath view (CamCraftLabs#31): the before and after
//! plots that review-card wrote (`pictures.files`, in pairs), side by side.

use crate::app::Entry;
use review_card::card::{Kind, Status};
use review_card::plot::CELLS;

/// Lines of the toolpath view: for each changed program, its path and the
/// before and after plots next to each other. Needs `2 * plot::CELLS.0 + 3` columns, plus the border.
pub fn plot_lines(e: &Entry) -> Vec<String> {
    let files = &e.card.pictures.files;
    let mut out = Vec::new();
    if files.is_empty() {
        out.push("No toolpath plot for this head: no posted program changed.".to_string());
        out.push(
            "Real before/after images (CamCraft's own render) are not generated yet.".to_string(),
        );
        out.push("The NC diff is on `d`.".to_string());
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
                side.insert(0, "(no G-code motion found)".to_string());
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
