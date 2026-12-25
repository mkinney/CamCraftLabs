//! Tapped holes from the geometry (CamCraftLabs#616): each hole whose diameter is the tap drill of
//! a thread is grouped by that thread and proposed ("looks like a tap drill for M5 x 0.8 (3
//! holes)"). A proposal costs nothing; once the user confirms it (`Settings::tapped`), or when
//! the design's hole feature names the thread (`Settings::hole_threads`), each of its holes gets
//! the MACH-THREAD checks: a full thread of 2 x the thread diameter, and in a blind hole the room
//! for the tap below it (taproom.rs) and the deepest full thread with each tap.
//! Provenance: the full thread of at most 2 x the diameter of a blind tapped hole is
//! MIL-HDBK-727, Design Guidance for Producibility (1984), p. 4-97, as CamCraftLabs#616 gives it;
//! the tap drills are tapdrills.rs (Starrett Bulletin 1317); the grouping is our own.

use crate::brep::Brep;
use crate::cyl;
use crate::engage::Length;
use crate::geom::{Mesh, V};
use crate::holes;
use crate::material::Material;
use crate::rules::{Hit, Rules};
use crate::settings::{Settings, ThreadSpec};
use crate::tapdrills;
use crate::taproom::{self, TapKind};
use crate::tapstyle;
use crate::text::{one_or, tr};
use crate::threads::{self, Place};
use serde::{Deserialize, Serialize};

/// The full thread of a tapped hole, in thread diameters (MIL-HDBK-727 p. 4-97: at most 2 x
/// the diameter in a blind hole).
pub const FULL_THREAD_DIAMETERS: f64 = 2.0;
/// `Tapped::from` of a tap drill match.
pub const FROM_GEOMETRY: &str = "geometry";
/// `Tapped::from` of a thread the hole feature names.
pub const FROM_FEATURE: &str = "feature";

/// A thread that the design's hole feature names: a face of the hole and the designation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NamedThread {
    pub face: usize,
    pub thread: String,
}

/// One hole of a tapped group.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TapHole {
    pub faces: Vec<usize>,
    pub at: V,
    /// The drilled hole, mm.
    pub diameter: f64,
    pub depth: f64,
    pub blind: bool,
    /// The full thread that is checked, mm: 2 x the thread diameter, no deeper than a through
    /// hole.
    pub thread_depth: f64,
    /// Blind holes: the deepest full thread the hole allows with a plug tap and with a
    /// bottoming tap, mm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plug: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottoming: Option<f64>,
}

/// The holes of one thread: a proposal from the tap drill, or the thread a hole feature names.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tapped {
    /// As `tapdrills::thread_for` names it (`M5 x 0.8`, `1/4-20`), or as the feature names it.
    pub thread: String,
    /// [`FROM_GEOMETRY`] or [`FROM_FEATURE`].
    pub from: String,
    /// True when the holes are checked as this thread: a confirmed match, or a feature's thread.
    pub confirmed: bool,
    pub holes: Vec<TapHole>,
    /// One line for the panel and the page, e.g. `looks like a tap drill for M5 x 0.8 (3 holes)`.
    pub text: String,
}

/// The form two thread names are compared in: no spaces, upper case, no Unified series word
/// (`M5x0.8` is `M5 x 0.8`, `1/4-20 UNC` is `1/4-20`).
pub fn key(thread: &str) -> String {
    let k = thread
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_uppercase();
    ["UNEF", "UNC", "UNF"]
        .iter()
        .find_map(|s| k.strip_suffix(s).filter(|r| r.contains('-')))
        .map_or_else(|| k.clone(), String::from)
}

fn text(thread: &str, from: &str, confirmed: bool, n: usize) -> String {
    let holes = tr!(one_or(n, "tapped.holes.one", "tapped.holes.other"), n = n);
    let id = match (from, confirmed) {
        (FROM_FEATURE, _) => "tapped.feature",
        (_, true) => "tapped.confirmed",
        _ => "tapped.proposed",
    };
    tr!(id, thread = thread, holes = holes)
}

fn hole(t: &threads::Thread, g: &cyl::CylGroup, blind: bool) -> TapHole {
    let full = FULL_THREAD_DIAMETERS * t.dia_mm;
    let (thread_depth, plug, bottoming) = if blind {
        let deepest = |tap| taproom::deepest(t, g.depth, tap).min(full);
        (
            full,
            Some(deepest(TapKind::Plug)),
            Some(deepest(TapKind::Bottoming)),
        )
    } else {
        (full.min(g.depth), None, None)
    };
    TapHole {
        faces: g.faces.clone(),
        at: g.centre,
        diameter: 2.0 * g.radius,
        depth: g.depth,
        blind,
        thread_depth,
        plug,
        bottoming,
    }
}

/// The tapped holes of the part: the threads its hole features name, then the tap drill matches,
/// each grouped by thread in the order the holes come. A named thread that does not read is an
/// error, as a thread typed in the settings is.
pub fn find(brep: &Brep, s: &Settings) -> Result<Vec<Tapped>, String> {
    let confirmed: Vec<String> = s.tapped.iter().map(|t| key(t)).collect();
    let mut out: Vec<Tapped> = Vec::new();
    for g in cyl::groups(brep).iter().filter(|g| g.is_hole()) {
        let named = s
            .hole_threads
            .iter()
            .find(|n| g.faces.contains(&n.face))
            .map(|n| n.thread.trim().to_string());
        let (thread, from) = match named {
            Some(t) => (t, FROM_FEATURE),
            None => match tapdrills::thread_for(2.0 * g.radius) {
                Some(t) => (t, FROM_GEOMETRY),
                None => continue,
            },
        };
        let t = threads::parse(&thread).map_err(|e| tr!("tapped.unread", error = e))?;
        let h = hole(&t, g, holes::is_blind(brep, g));
        match out
            .iter_mut()
            .find(|x| x.from == from && key(&x.thread) == key(&thread))
        {
            Some(x) => x.holes.push(h),
            None => out.push(Tapped {
                confirmed: from == FROM_FEATURE || confirmed.contains(&key(&thread)),
                thread,
                from: from.to_string(),
                holes: vec![h],
                text: String::new(),
            }),
        }
    }
    out.sort_by_key(|x| x.from != FROM_FEATURE);
    for x in &mut out {
        x.text = text(&x.thread, &x.from, x.confirmed, x.holes.len());
    }
    Ok(out)
}

/// The longest thread a hole allows, for MACH-THREAD-ENGAGE: nobody gives its depth, so the
/// assumed full thread of 2 x D is not compared. A through hole allows its depth; a blind hole
/// the deepest full thread with a bottoming tap (not capped at 2 x D).
fn allows(t: &threads::Thread, h: &TapHole) -> Length {
    Length::Allowed(if h.blind {
        taproom::deepest(t, h.depth, TapKind::Bottoming)
    } else {
        h.depth
    })
}

/// The MACH-THREAD findings of the confirmed groups, hole by hole; a proposal gives none.
pub fn check(
    rules: &Rules,
    (brep, mesh): (&Brep, &Mesh),
    s: &Settings,
    tapped: &[Tapped],
    m: &Material,
) -> Result<Vec<Hit>, String> {
    let mut hits = Vec::new();
    let groups = cyl::groups(brep);
    for x in tapped.iter().filter(|x| x.confirmed) {
        let from = tr!(if x.from == FROM_FEATURE {
            "tapped.from_feature"
        } else {
            "tapped.from_match"
        });
        let t = threads::parse(&x.thread)?;
        for h in &x.holes {
            let spec = ThreadSpec {
                spec: x.thread.clone(),
                depth: h.thread_depth,
                hole_depth: h.blind.then_some(h.depth),
            };
            let place = Place {
                at: h.at,
                faces: &h.faces,
                from: &from,
                could_go_through: h.blind
                    && groups
                        .iter()
                        .find(|g| g.faces == h.faces)
                        .is_some_and(|g| tapstyle::could_go_through(brep, mesh, g, s)),
            };
            hits.extend(threads::check_at(rules, &spec, allows(&t, h), m, place)?);
        }
    }
    Ok(hits)
}

#[cfg(test)]
#[path = "tapped_tests.rs"]
mod tests;
