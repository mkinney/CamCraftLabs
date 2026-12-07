//! The block-character toolpath view (CamCraftLabs#31): the before and after
//! plots that review-card wrote (`pictures.files`, in pairs), side by side.

use crate::app::Entry;

/// Lines of the toolpath view: for each changed program, its path and the
/// before and after plots next to each other. Needs 104 columns.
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
    for pair in files.chunks(2) {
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
        let title = before
            .strip_prefix("plots/")
            .and_then(|n| n.strip_suffix(".before.txt"))
            .unwrap_or(before)
            .replace("__", "/");
        out.push(format!("=== {title}"));
        out.push(format!("{:<48}   {}", "before (main)", "after (head)"));
        let (b, a) = (read(before), read(after));
        for i in 0..b.len().max(a.len()) {
            let l = b.get(i).map_or("", String::as_str);
            let pad = 48usize.saturating_sub(l.chars().count());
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
