//! What a stored input decodes to, for a triage note (`replay --describe`).
//! Provenance: our own harness code.

use crate::bytes::Bytes;
use crate::gen2d::{contour_params, pocket_params, region_of};
use camcraft_geometry::geo2d::Region;
use camcraft_motion::machining2d::pocket;
use std::time::Instant;

/// The text for one input of `target`; `None` when the target has no
/// description.
pub fn describe(target: &str, data: &[u8]) -> Option<String> {
    match target {
        "pocket_gen" => Some(pocket_text(data)),
        "contour_gen" | "contour_gen_strict" => Some(contour_text(data)),
        _ => None,
    }
}

fn loops_text(region: &Region) -> String {
    let loops: Vec<String> = region
        .loops()
        .iter()
        .map(|l| {
            let pts: Vec<String> = l
                .points()
                .iter()
                .map(|p| format!("({}, {})", p.x, p.y))
                .collect();
            pts.join(" ")
        })
        .collect();
    loops.join("\n")
}

/// The region box and the parameters of a contour input. Nothing is run: a
/// stored finding can use all the memory.
fn contour_text(data: &[u8]) -> String {
    let mut b = Bytes::new(data);
    let region = region_of(&mut b, 3);
    let p = contour_params(&mut b);
    let bounds = region.ok().flatten().and_then(|r| r.bounds());
    format!("box {bounds:?}\n{p:#?}")
}

/// The loops and the parameters of a pocket input, then what CamCraft makes of
/// them: the time, the size of the path and its notes, or the refusal. The
/// job is run with no time limit.
fn pocket_text(data: &[u8]) -> String {
    let mut b = Bytes::new(data);
    let region = match region_of(&mut b, 3) {
        Ok(Some(r)) => r,
        Ok(None) => return "no region, or loops that the search skips (src/far.rs)".into(),
        Err(e) => return format!("no region: {e}"),
    };
    let p = pocket_params(&mut b);
    let t0 = Instant::now();
    let result = match pocket(&region, &p) {
        Ok(tp) => format!(
            "a path of {} moves\n{}",
            tp.moves.len(),
            tp.notes.join("\n")
        ),
        Err(e) => format!("refused: {e}"),
    };
    format!(
        "loops\n{}\n{p:#?}\nafter {:.1?}: {result}",
        loops_text(&region),
        t0.elapsed()
    )
}
