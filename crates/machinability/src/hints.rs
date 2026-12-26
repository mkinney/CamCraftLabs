//! Hints for the work in a setup (CamCraftLabs#1290): what helps to hold the part the way that
//! `holdways` offers, the most useful first. A hint is no finding and costs no points. A report
//! shows [`SHOWN`] of them for a setup and the rest behind one line, so that they do not hide what
//! is wrong with the part.
//! Provenance: our own geometry; the hints are general shop practice. They give no limit: the one
//! number that they show is measured on the part.

use crate::brep::{Brep, Face};
use crate::find_again;
use crate::geom::{Mesh, V, add, cross, dot, scale, unit};
use crate::holdways::{self, Way};
use crate::loose;
use crate::mark_corner;
use crate::one_line;
use crate::pair::{self, Pair};
use crate::plan::{self, Setup};
use crate::room_below;
use crate::settings::Settings;
use crate::sizes::{across, opening, square_to};
use crate::small_setup;
use crate::text::{f1, sentences, tr};
use serde::Serialize;

/// The hints of a setup that a report shows at once.
pub const SHOWN: usize = 3;
/// A part that fills no more than this share of the jaws can sit at one end of them. Our own number.
const SHORT: f64 = 0.5;
/// Rays along each side of the grip that look for the air between the jaws.
const RAYS: usize = 5;

/// The ways that lay the part on a plate.
const PLATES: [&str; 4] = [
    holdways::TAPE_GLUE_VACUUM,
    holdways::TOE_CLAMPS,
    holdways::OWN_HOLES,
    holdways::PLATE_CLAMPS,
];

/// One hint for the work in a setup.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hint {
    pub id: String,
    pub text: String,
}

fn hint(id: &str, text: String) -> Hint {
    let id = id.to_string();
    Hint { id, text }
}

/// The hints of each setup of `plan`, parallel to it, the most useful first. `ways` are the ways to
/// hold each setup: a hint speaks only beside the way that it is about.
pub fn hints(
    brep: &Brep,
    mesh: &Mesh,
    plan: &[Setup],
    ways: &[Vec<Way>],
    s: &Settings,
) -> Vec<Vec<Hint>> {
    let of = |(i, ways): (usize, &Vec<Way>)| {
        let (before, rest) = plan.split_at_checked(i)?;
        Some(setup(brep, mesh, before, rest, ways, s))
    };
    let all = ways.iter().enumerate().map(of);
    all.map(Option::unwrap_or_default).collect()
}

fn setup(
    brep: &Brep,
    mesh: &Mesh,
    before: &[Setup],
    rest: &[Setup],
    ways: &[Way],
    s: &Settings,
) -> Vec<Hint> {
    let Some((p, after)) = rest.split_first() else {
        return Vec::new();
    };
    let d = p.direction;
    let has = |id: &str| ways.iter().any(|w| w.id == id);
    let later: Vec<usize> = after.iter().flat_map(|p| p.faces.clone()).collect();
    let cut = (&p.faces[..], &later[..]);
    let held = has("vise")
        .then(|| pair::narrowest_pair(brep, d, cut, s.min_grip, s.vise_width))
        .flatten();
    let long = held
        .as_ref()
        .map(|held| opening(brep, unit(cross(held.normal, d))));
    let mut out = Vec::new();
    // What the tool can throw comes first (CamCraftLabs#1291).
    let free = loose::find(brep, mesh, p, after, s);
    if !free.windows.is_empty() {
        let faces = plan::faces_text(&free.windows);
        out.push(hint(
            "loose_window",
            tr!("hints.loose_window", faces = faces),
        ));
    }
    if free.part {
        out.push(hint("loose_part", tr!("hints.loose_part")));
    }
    let crushed = |held: &Pair| held.is_hollow(brep, d) && was_cut(mesh, held, d, before, rest);
    if held.as_ref().is_some_and(crushed) {
        out.push(hint("hollow", tr!("hints.hollow")));
    }
    // What saves a setup, and how to find the part again (CamCraftLabs#1292). `one_tool` stands
    // after these; `analysis` adds it, because it asks the findings too.
    let others: Vec<&Setup> = before.iter().chain(after).collect();
    if let Some(text) = small_setup::text(brep, mesh, p, &others, s) {
        out.push(hint("small_setup", text));
    }
    if let Some(text) = find_again::text(brep, mesh, (before, rest), s) {
        out.push(hint("find_again", text));
    }
    // Two bores on one line, and the zero corner (CamCraftLabs#1294).
    if let Some(text) = one_line::text(brep, (before, rest), s) {
        out.push(hint("one_line", text));
    }
    if let Some(text) = mark_corner::text(brep, mesh, (before, rest), s) {
        out.push(hint("mark_corner", text));
    }
    // The room below the holes (CamCraftLabs#1291): over the parallels, or over a plate.
    let below = if held.is_some() || PLATES.iter().any(|id| has(id)) {
        room_below::holes(brep, mesh, before, p, held.as_ref())
    } else {
        Vec::new()
    };
    if !below.is_empty() {
        let faces = plan::faces_text(&below);
        let text = if held.is_some() {
            tr!("hints.room_jaws", faces = faces)
        } else {
            tr!("hints.room_plate", faces = faces)
        };
        out.push(hint("room_below", text));
    }
    if has(holdways::TAPE_GLUE_VACUUM)
        && let Some(f) = plan::seat(brep, d, &p.faces, s.min_grip).and_then(|f| brep.faces.get(f))
    {
        let area = f1(f.area / 100.0);
        out.push(hint("tape", tr!("hints.tape", face = f.id, area = area)));
    }
    if has(holdways::TOE_CLAMPS) {
        out.push(hint("side_clamps", tr!("hints.side_clamps")));
    }
    // A low part in the first setup: the jaws are in the way of the tool beside it.
    if before.is_empty() && has(holdways::STEP_JAWS) && open_sides(brep, d, &later) {
        out.push(hint("thick_stock", tr!("hints.thick_stock")));
    }
    if long.is_some_and(|l| l > s.vise_width + 1e-6) {
        out.push(hint("jack", tr!("hints.jack")));
    }
    if long.is_some_and(|l| l <= SHORT * s.vise_width) {
        out.push(hint("middle", tr!("hints.middle")));
    }
    let (u, v) = square_to(d);
    if has(holdways::OWN_HOLES) && across(brep, u, v) <= s.vise_width + 1e-6 {
        out.push(hint("small_plate", tr!("hints.small_plate")));
    }
    out
}

/// No flat face but a bottom looks away from the tool, and nothing hangs over that bottom: one
/// setup cuts the top and all sides. The underside of an overhang looks away from the tool too,
/// but it lies above the bottom, so the sides under it are not cut in one go (CamCraftLabs#1290,
/// the review of #1298). A face that a later setup of the plan cuts is no hanging side either:
/// its pocket or groove comes after the flip, and the top and all sides are cut in one go
/// (CamCraftLabs#1290, the review of #1347).
fn open_sides(brep: &Brep, d: V, later: &[usize]) -> bool {
    let away = |f: &Face| dot(f.normal, d);
    let at = |f: &Face| plan::range(f, d).0;
    let lowest = plan::planes(brep)
        .map(|f| (away(f), at(f)))
        .filter(|(n, _)| *n < -0.9998)
        .map(|(_, z)| z)
        .fold(f64::INFINITY, f64::min);
    let leaning = plan::planes(brep)
        .map(away)
        .any(|n| n < -0.02 && n > -0.9998);
    let overhang = plan::planes(brep)
        .map(|f| (f, away(f), at(f)))
        .any(|(f, n, z)| n < -0.9998 && z > lowest + 1e-6 && !later.contains(&f.id));
    !leaning && !overhang
}

/// The air between the jaws is there when this setup starts: a wall that the lines from jaw to jaw
/// meet first was cut by the setups `before`, and none of `rest` has work left on it. While a setup
/// still cuts the hollow, its material holds against the jaws. One cut wall is enough
/// (CamCraftLabs#1290, the review of #1298): a housing with thin walls and a web in the middle is
/// half air between the jaws, and the old "most of the walls" stayed silent on it. But one row
/// of rays is not enough either: a ray that meets no boundary inside the part (the material
/// stands from jaw to jaw) says nothing, and the hint waits until at least half of the other rays
/// first meet a wall that is cut (CamCraftLabs#1290, the review of #1347). Each ray starts at one
/// jaw and counts only the first wall that it meets, not all air on its way: with two pockets side
/// by side and one of them cut, the answer depends on which pocket is nearer to that jaw.
fn was_cut(mesh: &Mesh, held: &Pair, d: V, before: &[Setup], rest: &[Setup]) -> bool {
    let along = unit(cross(held.normal, d));
    let [side, up, ends] = held.place();
    let at = |[lo, hi]: [f64; 2], k: usize| lo + (hi - lo) * (k as f64 + 0.5) / RAYS as f64;
    let cuts = |of: &[Setup], f: usize| of.iter().any(|p| p.faces.contains(&f));
    let mut made = 0;
    let mut met = 0;
    for (i, j) in (0..RAYS).flat_map(|i| (0..RAYS).map(move |j| (i, j))) {
        let start = scale(held.normal, ends[1] - 1e-3);
        let start = add(start, add(scale(along, at(side, i)), scale(d, at(up, j))));
        let Some((t, tri)) = mesh.hit(start, scale(held.normal, -1.0)) else {
            continue;
        };
        let Some(face) = mesh.tris.get(tri).map(|t| t.face) else {
            continue;
        };
        if t >= held.gap - 2e-3 {
            // The ray meets no boundary inside the part: the material stands from jaw to jaw.
            continue;
        }
        met += 1;
        if cuts(before, face) && !cuts(rest, face) {
            made += 1;
        }
    }
    met > 0 && 2 * made >= met
}

/// The hints that are shown at once, and the rest.
pub fn split(hints: &[Hint]) -> (&[Hint], &[Hint]) {
    hints.split_at(hints.len().min(SHOWN))
}

/// The hints as sentences.
pub fn text(hints: &[Hint]) -> String {
    let all: Vec<String> = hints.iter().map(|h| h.text.clone()).collect();
    sentences(&all)
}

/// `Good to know: ...` with the hints of one setup, or nothing when it has none. The ones that are
/// not shown are counted in the words of `more`; None shows all of them.
pub fn line(hints: &[Hint], more: Option<&'static str>) -> Option<String> {
    let (first, rest) = split(hints);
    let (first, rest) = more.map_or((hints, &[][..]), |_| (first, rest));
    if first.is_empty() {
        return None;
    }
    let mut out = tr!("hints.line", hints = text(first));
    if let Some(id) = more.filter(|_| !rest.is_empty()) {
        out.push(' ');
        out.push_str(&tr!(id, n = rest.len()));
    }
    Some(out)
}

/// The line of the text and Markdown reports: `--all` shows every hint.
pub fn report_line(hints: &[Hint], all: bool) -> Option<String> {
    line(hints, (!all).then_some("hints.more.all"))
}

/// The line of the plugin's panel, whose rating rows do not open: the exported report has the rest.
pub fn panel_line(side: &str, hints: &[Hint]) -> Option<String> {
    let line = line(hints, Some("hints.more.report"))?;
    Some(tr!("hints.panel", side = side, line = line))
}

/// The words of the line that opens on the page.
pub fn more(n: usize) -> String {
    tr!("hints.more.open", n = n)
}

#[cfg(test)]
#[path = "hints_tests.rs"]
mod tests;
