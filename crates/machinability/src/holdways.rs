//! The ways to hold each setup of the plan (CamCraftLabs#1084): the table of holding methods in
//! data/machinability/hold-ways.json, matched against the geometry the plan already has (faces,
//! grip, holes, part size, and the vise width setting). The advice is information, not a finding:
//! the score does not change, and it never says the part will hold - it says what to try and what
//! to check.
//! Provenance: the table's rows name their sources (books and pages, in our own words); the
//! geometry checks and the order of the ways are our own (docs/decisions/1084-hold-ways.md).

use crate::brep::Brep;
use crate::geom::{V, cross, dot, unit};
use crate::plan::{self, Hold};
use crate::settings::Settings;
use crate::text::{f1, tr};
use serde::{Deserialize, Serialize};

const TABLE: &str = include_str!("../../../data/machinability/hold-ways.json");

/// The most ways one setup is offered: the best, and one or two others.
pub const MAX: usize = 3;

/// The conditions a row waits for. `vise_pair` and `step_jaws`: plan.rs, a vise pair that fits
/// the vise width, the second for a part lower than it is wide along the jaws. `v_jaw` and
/// `chuck_collet`: a full convex cylindrical face (a shaft, not a bore). `tape_glue_vacuum` and
/// `toe_clamps`: a seat with the part thinner than the grip. `own_holes`: a seat with a through
/// hole along the tool direction that this setup does not cut. `plate_clamps`: a seat wider than
/// the vise. `soft_jaws`: no vise pair, or a vise pair the vise is too narrow to span.
/// `stock_left`: the setup cuts every face but the holding ones. `tabs_frame`: the part's
/// smallest size is under the grip.
pub const CONDITIONS: &[&str] = &[
    VISE_PAIR,
    STEP_JAWS,
    V_JAW,
    CHUCK_COLLET,
    TAPE_GLUE_VACUUM,
    TOE_CLAMPS,
    OWN_HOLES,
    PLATE_CLAMPS,
    SOFT_JAWS,
    STOCK_LEFT,
    TABS_FRAME,
];
pub const VISE_PAIR: &str = "vise_pair";
pub const STEP_JAWS: &str = "step_jaws";
pub const V_JAW: &str = "v_jaw";
pub const CHUCK_COLLET: &str = "chuck_collet";
pub const TAPE_GLUE_VACUUM: &str = "tape_glue_vacuum";
pub const TOE_CLAMPS: &str = "toe_clamps";
pub const OWN_HOLES: &str = "own_holes";
pub const PLATE_CLAMPS: &str = "plate_clamps";
pub const SOFT_JAWS: &str = "soft_jaws";
pub const STOCK_LEFT: &str = "stock_left";
pub const TABS_FRAME: &str = "tabs_frame";

/// One row of the table (data/machinability/hold-ways.json).
#[derive(Debug, Deserialize)]
pub struct Row {
    pub id: String,
    pub name: String,
    /// The condition of the geometry this row waits for (one of [`CONDITIONS`]).
    pub when: String,
    /// When the way suits, in general words (the table's own text).
    pub suits: String,
    /// The one thing to watch (the table's own text).
    pub watch: String,
    /// One book or more, separated by `"; "`; a web source names its URL.
    pub source: String,
    pub source_checked: bool,
    /// The page of each book in `source`, in the same order, as printed in the book; for a web
    /// source the item and the date it was read. Empty until the pages are checked.
    #[serde(default)]
    pub pages: Vec<String>,
}

impl Row {
    fn books(&self) -> Vec<&str> {
        self.source.split("; ").map(str::trim).collect()
    }

    /// A source of this form is our own rule and cites no book (as in rules.rs).
    fn is_own(&self) -> bool {
        self.source.starts_with("Own rule")
    }
}

/// The ways to hold one setup, as the panel and the report show it.
#[derive(Debug, Clone, Serialize)]
pub struct Way {
    pub id: String,
    pub name: String,
    /// Why it suits this part in this setup, in our words from the geometry.
    pub reason: String,
    /// The one thing to watch (the row's `watch`).
    pub watch: String,
}

#[derive(Debug, Deserialize)]
struct Table {
    ways: Vec<Row>,
}

/// The rows of the table, in the order the advice offers them.
pub fn rows() -> Result<Vec<Row>, String> {
    let t: Table = serde_json::from_str(TABLE).map_err(|e| tr!("data.holdways", error = e))?;
    Ok(t.ways)
}

/// Problems with the table like `rules::check_sources`: a unique id and a known condition per
/// row, and a source per row whose pages line up with its books when it is checked.
pub fn check(rows: &[Row]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for r in rows {
        let id = r.id.trim();
        if id.is_empty() {
            out.push(tr!("holdways.check.empty_id"));
            continue;
        }
        if seen.contains(&id) {
            out.push(tr!("holdways.check.twice", id = id));
        }
        seen.push(id);
        if r.name.trim().is_empty() || r.suits.trim().is_empty() || r.watch.trim().is_empty() {
            out.push(tr!("holdways.check.fields", id = id));
        }
        if !CONDITIONS.contains(&r.when.as_str()) {
            out.push(tr!("holdways.check.when", id = id, condition = &r.when));
        }
        if r.source.trim().is_empty() {
            out.push(tr!("holdways.check.no_source", id = id));
            continue;
        }
        if r.is_own() {
            if !r.pages.is_empty() {
                out.push(tr!("holdways.check.own_pages", id = id));
            }
            continue;
        }
        let books = r.books().len();
        if r.pages.iter().any(|p| p.trim().is_empty()) {
            out.push(tr!("holdways.check.empty_page", id = id));
        }
        if r.source_checked && r.pages.len() != books {
            out.push(tr!(
                "holdways.check.checked_pages",
                id = id,
                pages = r.pages.len(),
                books = books
            ));
        } else if !r.pages.is_empty() && r.pages.len() != books {
            out.push(tr!(
                "holdways.check.pages",
                id = id,
                pages = r.pages.len(),
                books = books
            ));
        }
    }
    out
}

/// The ways to hold each setup of `plan`, best first, at most [`MAX`] each.
pub fn advices(brep: &Brep, plan: &[plan::Setup], s: &Settings) -> Result<Vec<Vec<Way>>, String> {
    let rows = rows()?;
    let problems = check(&rows);
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    Ok(plan.iter().map(|p| ways_for(brep, p, s, &rows)).collect())
}

/// The geometry of one setup that the ways are matched against.
struct Facts {
    /// The part's extent along the tool direction.
    height: f64,
    /// The part's extent along the jaws, for a vise pair.
    along: Option<f64>,
    /// The part's smallest box size.
    min_size: f64,
    /// A full convex cylindrical face (a shaft, not a bore): its radius and axis.
    round: Option<(f64, V)>,
    /// A through hole along the tool direction that this setup does not cut.
    holes: bool,
    /// The setup cuts every face but the holding ones.
    cuts_all: bool,
}

fn facts(brep: &Brep, p: &plan::Setup) -> Facts {
    let (lo, hi) = brep.bbox();
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let holding: Vec<usize> = match &p.hold {
        Hold::Vise { faces } => faces.to_vec(),
        Hold::Seat { face } => vec![*face],
        Hold::None => Vec::new(),
    };
    Facts {
        height: extent_all(brep, p.direction),
        along: match &p.hold {
            Hold::Vise { faces } => brep
                .faces
                .get(faces[0])
                .map(|a| extent_all(brep, unit(cross(a.normal, p.direction)))),
            _ => None,
        },
        min_size: size[0].min(size[1]).min(size[2]),
        round: round_face(brep),
        holes: through_holes(brep, p),
        cuts_all: brep
            .faces
            .iter()
            .all(|f| holding.contains(&f.id) || p.faces.contains(&f.id)),
    }
}

fn ways_for(brep: &Brep, p: &plan::Setup, s: &Settings, rows: &[Row]) -> Vec<Way> {
    let f = facts(brep, p);
    let mut matched: Vec<(&Row, String)> = Vec::new();
    for row in rows {
        if let Some(reason) = offer(row, p, brep, s, &f) {
            matched.push((row, reason));
        }
    }
    // A round part is held round first: the chuck or the V jaws before the ways of the plan. A
    // bar standing with its axis along the tool goes to the chuck first, one lying across the
    // jaws to the V jaws first.
    if let Some((_, axis)) = f.round {
        let standing = dot(axis, p.direction).abs() > 0.99;
        matched.sort_by_key(|(row, _)| rank(&row.id, standing));
    }
    matched
        .into_iter()
        .take(MAX)
        .map(|(row, reason)| Way {
            id: row.id.clone(),
            name: row.name.clone(),
            reason,
            watch: row.watch.clone(),
        })
        .collect()
}

/// The order of the round ways among themselves: 0 first, 2 after the rest of the table.
fn rank(id: &str, standing: bool) -> usize {
    match (id, standing) {
        ("chuck_collet", true) | ("v_jaw", false) => 0,
        ("chuck_collet", false) | ("v_jaw", true) => 1,
        _ => 2,
    }
}

/// The reason this row suits this setup, or None when its condition is not met.
fn offer(row: &Row, p: &plan::Setup, brep: &Brep, s: &Settings, f: &Facts) -> Option<String> {
    let vise = match &p.hold {
        Hold::Vise { faces } => Some(*faces),
        _ => None,
    };
    let along = f.along;
    let fits = along.is_some_and(|w| w <= s.vise_width + 1e-6);
    match row.when.as_str() {
        VISE_PAIR => match (vise, along) {
            (Some([a, b]), Some(w)) if fits => Some(tr!(
                "holdways.reason.vise",
                a = a,
                b = b,
                w = f1(w),
                vise = f1(s.vise_width)
            )),
            _ => None,
        },
        STEP_JAWS => match (vise, along) {
            (Some(_), Some(w)) if fits && f.height + 1e-6 < w => Some(tr!(
                "holdways.reason.step_jaws",
                h = f1(f.height),
                w = f1(w)
            )),
            _ => None,
        },
        V_JAW => f
            .round
            .map(|(r, _)| tr!("holdways.reason.v_jaw", r = f1(r))),
        CHUCK_COLLET => f.round.map(|_| tr!("holdways.reason.chuck_collet")),
        TAPE_GLUE_VACUUM => match p.hold {
            Hold::Seat { .. } if f.height < s.min_grip - 1e-6 => {
                Some(tr!("holdways.reason.tape_glue_vacuum", h = f1(f.height)))
            }
            _ => None,
        },
        TOE_CLAMPS => match p.hold {
            Hold::Seat { .. } if f.height < s.min_grip - 1e-6 => {
                Some(tr!("holdways.reason.toe_clamps", h = f1(f.height)))
            }
            _ => None,
        },
        OWN_HOLES => match (&p.hold, f.holes) {
            (Hold::Seat { .. }, true) => Some(tr!("holdways.reason.own_holes")),
            _ => None,
        },
        PLATE_CLAMPS => match p.hold {
            Hold::Seat { face } if wider_than_vise(brep, p.direction, s) => {
                Some(tr!("holdways.reason.plate_clamps", face = face))
            }
            _ => None,
        },
        SOFT_JAWS => match (vise, along) {
            (Some(_), Some(w)) if !fits => Some(tr!(
                "holdways.reason.soft_jaws_too_wide",
                w = f1(w),
                vise = f1(s.vise_width)
            )),
            (None, _) => Some(tr!("holdways.reason.soft_jaws_no_pair")),
            _ => None,
        },
        STOCK_LEFT if f.cuts_all => Some(tr!("holdways.reason.stock_left")),
        TABS_FRAME if f.min_size < s.min_grip - 1e-6 => {
            Some(tr!("holdways.reason.tabs_frame", t = f1(f.min_size)))
        }
        _ => None,
    }
}

/// True when the part is wider than the vise across its seat (the two directions square to the
/// tool).
fn wider_than_vise(brep: &Brep, d: V, s: &Settings) -> bool {
    let r = if d[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(d, r));
    let v = cross(d, u);
    extent_all(brep, u) > s.vise_width + 1e-6 || extent_all(brep, v) > s.vise_width + 1e-6
}

/// A full convex cylindrical face (a shaft, not a bore): its radius and axis. As `cyl` reads a
/// hole, a face that goes round about 300 degrees or more is a full cylinder.
fn round_face(brep: &Brep) -> Option<(f64, V)> {
    brep.faces.iter().find_map(|f| {
        let (Some(axis), Some(r), Some(false)) = (f.axis, f.radius, f.concave) else {
            return None;
        };
        let axis = unit(axis);
        let depth = brep.extent(f, axis);
        if depth <= 0.0 || r <= 0.0 {
            return None;
        }
        (f.area / (r * depth) >= 5.2).then_some((r, axis))
    })
}

/// A through hole whose axis is along the tool direction, that this setup does not cut: its
/// screws would hold the part to a plate (as `holes::is_through` reads a hole).
fn through_holes(brep: &Brep, p: &plan::Setup) -> bool {
    crate::cyl::groups(brep).iter().any(|g| {
        crate::holes::is_through(brep, g)
            && dot(unit(g.axis), p.direction).abs() > 0.99
            && g.faces.iter().all(|f| !p.faces.contains(f))
    })
}

/// The part's extent along a direction, over all its faces.
fn extent_all(brep: &Brep, d: V) -> f64 {
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for v in brep.faces.iter().flat_map(|f| f.vertices.iter()) {
        let t = dot(*v, d);
        lo = lo.min(t);
        hi = hi.max(t);
    }
    if lo > hi { 0.0 } else { hi - lo }
}

/// One way as the panel and the report show it: `name (reason; watch: ...)`.
pub fn way_line(w: &Way) -> String {
    tr!(
        "holdways.way",
        name = &w.name,
        reason = &w.reason,
        watch = &w.watch
    )
}

/// The ways of one setup in words: the best first, the others after `; or `.
pub fn lines(ways: &[Way]) -> String {
    let sep = tr!("holdways.or");
    ways.iter().map(way_line).collect::<Vec<_>>().join(&sep)
}

/// One line of the panel: `hold top: ...`.
pub fn panel_line(side: &str, ways: &[Way]) -> String {
    tr!("holdways.panel", side = side, ways = lines(ways))
}
