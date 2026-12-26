//! The text of the docked panel (CamCraftLabs#309): the score, status and rating rows of a
//! rating. The rows that fit the panel's width, the summary table's row layout and the severity
//! words are the `plugin-panel` crate's, which the moldability panel shares (CamCraftLabs#575).
//! Provenance: our own wording and layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::report::Cell;
use crate::text::tf;
use machinability::Analysis;
use machinability::text::full_stop;
// The layout shared with the moldability panel (CamCraftLabs#575), under the names this module
// always had.
pub use plugin_panel::{
    RATING_ROW, SCORE_ROWS, STATUS_ROW, STATUS_ROWS, WIDTH, mm, rating_rows, rows_of, severity_id,
    text_rows, wrap,
};

/// The status rows under the answer and the counts: what the last action did, or why it did nothing
/// (CamCraftLabs#309: SolidCraft's message box closes too fast). Always [`STATUS_ROWS`] rows, so
/// a short status replaces every row of a longer one before it. With no rating drawn they are
/// the first rows of the table.
pub fn status(text: &str) -> Vec<(String, Cell)> {
    plugin_panel::status_fixed(text, STATUS_ROWS)
}

/// A finding's place, short (CamCraftLabs#309: "faces 10 and 13 at (18, 26, 2)" rather than the
/// face names): the analysis's `edge between face 10 and face 13 at (18.0, 26.0, 2.0)` with the
/// words and the zero decimals left out. The list breaks a long one into rows (`list::rows`).
pub fn short_place(detail: &str) -> String {
    let mut t = detail
        .replace("edge between face ", "faces ")
        .replace(" and face ", " and ");
    for (long, short) in [(".0,", ","), (".0)", ")")] {
        t = t.replace(long, short);
    }
    t
}

/// The rating rows (CamCraftLabs#309: the score summary in a few short rows above the
/// findings): the score and verdict above the status, then the setups and material, the part.
pub fn rating(a: &Analysis, bodies: &[String], faces: usize) -> Vec<(String, Cell)> {
    summary_rows(&rating_lines(a, bodies, faces))
}

/// The lines of [`rating`], kept with the list so that a click draws them again: the score
/// sentence whole, then the rows of the rest.
pub fn rating_lines(a: &Analysis, bodies: &[String], faces: usize) -> Vec<String> {
    let s = a.bbox_size;
    let sentences = [
        tf(
            "rating.score",
            &[
                ("score", &format!("{:.0}", a.score)),
                ("verdict", &a.verdict),
            ],
        ),
        tf(
            "rating.setups",
            &[
                ("setups", &a.setups_text),
                ("material", &a.material),
                ("factor", &format!("{:.2}", a.material_factor)),
            ],
        ),
        tf(
            "rating.part",
            &[
                ("part", &bodies.join(", ")),
                ("x", &mm(s[0])),
                ("y", &mm(s[1])),
                ("z", &mm(s[2])),
                ("n", &faces),
            ],
        ),
    ];
    let [score, rest @ ..] = sentences;
    // The tools that are no finding (CamCraftLabs#425): a stock chamfer tool for each chamfer,
    // the tool and its passes only ("90 deg chamfer mill from the top, 1 pass per edge").
    let tools = a.tools.iter().map(|t| {
        let short = t.text.split(": ").next().unwrap_or(&t.text);
        format!("{}: {short}{}", t.rule_id, full_stop())
    });
    // The ways to hold each setup (CamCraftLabs#1084), or what is missing for one, in full rows.
    let hold = a
        .setup_plan
        .iter()
        .zip(&a.hold_ways)
        .zip(&a.setup_hints)
        .flat_map(|((p, ways), hints)| {
            let ways = machinability::holdways::panel_line(p, ways);
            // The hints for the work in the setup (CamCraftLabs#1290), under its ways.
            let hints = machinability::hints::panel_line(&p.side, hints);
            let all = std::iter::once(ways).chain(hints);
            all.flat_map(|l| wrap(&l, WIDTH)).collect::<Vec<_>>()
        });
    // Another way to make the part (CamCraftLabs#1296) comes before all that is about milling it.
    let other = machinability::other_ways::lines(&a.other_ways);
    let other = other.iter().flat_map(|l| wrap(l, WIDTH));
    std::iter::once(score)
        .chain(other)
        .chain(rest.into_iter().chain(tools).flat_map(|t| rows_of(&t, 2)))
        .chain(hold)
        .collect()
}

/// The cells of the rating `lines` ([`rating_lines`]) in the tab All (`/rating`): the score sentence
/// first, then the rest (CamCraftLabs#1386; they were in the summary table before).
pub fn summary_rows(lines: &[String]) -> Vec<(String, Cell)> {
    let Some((score, rest)) = lines.split_first() else {
        return Vec::new();
    };
    // A panel that 0.2.0 kept stored the score sentence already broken into rows (at most two,
    // the last ending "..."), so its first line does not end the sentence. Join it again, or a
    // click after the upgrade shows the second half under the status (review of
    // CamCraftLabs#389). The whole sentence always ends with "." (`rating_lines`).
    let (score, rest) = match rest.split_first() {
        Some((second, after)) if score.starts_with("Score ") && !score.ends_with('.') => {
            (format!("{score} {second}"), after)
        }
        _ => (score.clone(), rest),
    };
    let all: Vec<String> = std::iter::once(score).chain(rest.iter().cloned()).collect();
    text_rows("rating", &all)
}
