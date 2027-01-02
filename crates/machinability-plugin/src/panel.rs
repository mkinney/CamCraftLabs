//! The text of the docked panel (CamCraftLabs#309): the score, status and rating rows of a
//! rating. The rows that fit the panel's width, the summary table's row layout and the severity
//! words are the `plugin-panel` crate's, which the moldability panel shares (CamCraftLabs#575).
//! Provenance: our own wording and layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::report::Cell;
use crate::text::tf;
use machinability::Analysis;
use machinability::groups::capital;
use machinability::text::full_stop;
// The layout shared with the moldability panel (CamCraftLabs#575), under the names this module
// always had.
pub use plugin_panel::{STATUS_ROWS, WIDTH, mm, severity_id, wrap};

/// The status under each tab: what the last action did, or why it did nothing (CamCraftLabs#309:
/// SolidCraft's message box closes too fast). It replaces a status of at most `before` rows, and it
/// is never cut.
pub fn status_over(text: &str, before: usize) -> Vec<(String, Cell)> {
    plugin_panel::status_over(text, before)
}

/// [`status_over`] on a panel that was cleared.
pub fn status(text: &str) -> Vec<(String, Cell)> {
    status_over(text, 0)
}

/// The rows of the status `text`.
pub fn status_len(text: &str) -> usize {
    wrap(text, WIDTH).len()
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

/// The score and the verdict of a rating, in one sentence.
pub fn score_line(a: &Analysis) -> String {
    let score = format!("{:.0}", a.score);
    tf(
        "rating.score",
        &[("score", &score), ("verdict", &a.verdict)],
    )
}

/// The lines of the rating (CamCraftLabs#309), kept with the list so that a click draws them again:
/// the score sentence, then the rest: the setups and material, the part. Each is whole.
pub fn rating_lines(a: &Analysis, bodies: &[String], faces: usize) -> Vec<String> {
    // Which bodies the rating checked, when the design has more than one (CamCraftLabs#1512).
    let bodies_line = (bodies.len() > 1).then(|| tf("rating.bodies.many", &[("n", &bodies.len())]));
    let Some(s) = a.bbox_size else {
        // A face could not be read (CamCraftLabs#1630): the verdict, and why there is no number.
        let texts = [capital(&a.verdict), a.setups_text.clone()];
        let [verdict, why] = texts.map(|x| format!("{x}{}", full_stop()));
        let first = std::iter::once(verdict).chain(bodies_line);
        return first.chain([why]).collect();
    };
    let sentences = [
        score_line(a),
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
    // The ways to hold each setup (CamCraftLabs#1084), or what is missing for one.
    let hold = a
        .setup_plan
        .iter()
        .zip(&a.hold_ways)
        .zip(&a.setup_hints)
        .flat_map(|((p, ways), hints)| {
            let ways = machinability::holdways::panel_line(p, ways);
            // The hints for the work in the setup (CamCraftLabs#1290), under its ways.
            let hints = machinability::hints::panel_line(&p.side, hints);
            std::iter::once(ways).chain(hints).collect::<Vec<_>>()
        });
    // Another way to make the part (CamCraftLabs#1296) comes before all that is about milling it.
    let other = machinability::other_ways::lines(&a.other_ways);
    std::iter::once(score)
        .chain(bodies_line)
        .chain(other)
        .chain(rest)
        .chain(tools)
        .chain(hold)
        .collect()
}

/// The sentences of the rating `lines` ([`rating_lines`]), the score first, for the end of the tab
/// All (CamCraftLabs#1386, #1415).
pub fn score_lines(lines: &[String]) -> Vec<String> {
    let Some((score, rest)) = lines.split_first() else {
        return Vec::new();
    };
    // A panel that 0.2.0 kept stored the score sentence already broken into rows (at most two,
    // the last ending "..."), so its first line does not end the sentence. Join it again (review of
    // CamCraftLabs#389). The whole sentence always ends with "." (`rating_lines`).
    let (score, rest) = match rest.split_first() {
        Some((second, after)) if score.starts_with("Score ") && !score.ends_with('.') => {
            (format!("{score} {second}"), after)
        }
        _ => (score.clone(), rest),
    };
    std::iter::once(score).chain(rest.iter().cloned()).collect()
}
