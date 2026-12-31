//! Faces and hole axes at an odd angle: square to no axis of the part, so the part must be
//! tilted (sine plate or vise, angle plate, tilting table, 4th axis) or a 3+2 or 5-axis machine
//! must reach them (CamCraftLabs#33, web research pass).
//! Provenance: our own geometry on the B-rep normals and hole axes; the standard angle cutters
//! (45 and 60 degrees) and the sine bar are in Machinery's Handbook, named in rules.json.

use crate::access::Access;
use crate::brep::{Brep, Edge, Face};
use crate::cyl;
use crate::drafts;
use crate::frame::seen;
use crate::geom::{Mesh, V, add, dot, scale, sub};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::{f1, faces, tr};
use crate::upright;
use findings::Severity;

/// A direction closer than this to an axis counts as square to it.
const ALIGN_DEG: f64 = 0.5;
/// Slack at the square-to-an-axis bound, in degrees. A wall drafted at exactly the bound
/// (0.5 degrees, the smallest stock taper) lands a rounding error below it when the part is
/// turned about the setup axis and seen back in its own frame (CamCraftLabs#1212); it must
/// still count as a drafted wall, not as a face square to the axis. A truly square face is
/// within a rounding error of 0 degrees, far below the slack.
const ALIGN_EPS: f64 = 1e-9;
/// Tilts that a standard single- or double-angle milling cutter makes (45 and 60 degree cutters;
/// 30 degrees is the other side of a 60 degree face).
const CUTTER_TILTS: [f64; 3] = [30.0, 45.0, 60.0];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tilt {
    /// Degrees from the nearest axis.
    pub deg: f64,
    /// The nearest axis, as `+Z`, `-X` ...
    pub from: &'static str,
    /// True when the direction leans towards both other axes (a compound angle).
    pub compound: bool,
    /// For a single tilt, the axis it turns about.
    pub about: Option<&'static str>,
}

/// None when `d` (a unit vector) is square to an axis, else its tilt.
pub fn tilt(d: V) -> Option<Tilt> {
    let k = (0..3).max_by(|a, b| d[*a].abs().total_cmp(&d[*b].abs()))?;
    let m = d[k].abs().min(1.0);
    let deg = m.acos().to_degrees();
    if deg + ALIGN_EPS < ALIGN_DEG {
        return None;
    }
    let small = ALIGN_DEG.to_radians().sin();
    let leaning: Vec<usize> = (0..3).filter(|i| *i != k && d[*i].abs() > small).collect();
    let names = ["X", "Y", "Z"];
    let from = match (k, d[k] > 0.0) {
        (0, true) => "+X",
        (0, false) => "-X",
        (1, true) => "+Y",
        (1, false) => "-Y",
        (_, true) => "+Z",
        _ => "-Z",
    };
    let about = (leaning.len() == 1).then(|| names[3 - k - leaning[0]]);
    Some(Tilt {
        deg,
        from,
        compound: leaning.len() == 2,
        about,
    })
}

/// True when the direction `d` runs along a wall that looks to `n`: within the angle that counts as
/// square to an axis, so that a wall with the smallest stock draft is none.
pub(crate) fn along(n: V, d: V) -> bool {
    dot(n, d).abs().min(1.0).asin().to_degrees() + ALIGN_EPS < ALIGN_DEG
}

fn is_cutter_angle(t: &Tilt) -> bool {
    !t.compound && CUTTER_TILTS.iter().any(|a| (t.deg - a).abs() < ALIGN_DEG)
}

struct Group {
    dir: V,
    tilt: Tilt,
    faces: Vec<usize>,
    hole: bool,
    at: V,
}

fn same(a: V, b: V) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() < 1e-3)
}

/// The odd angles of `brep`, and its drafted walls (drafts.rs, CamCraftLabs#426): a plane wall
/// drafted from a tool direction of `s` is one finding per angle and direction, MACH-DRAFT at a
/// stock taper angle, else MACH-ODD-ANGLE, and is not also reported here per side. A flat wall that
/// the side of a tool cuts in a setup of the plan `set` is not reported, whatever its angle in plan
/// (upright.rs, CamCraftLabs#1639). A hole whose axis is square to one of [`Brep::square_walls`] is
/// not reported: the part's own direction follows other walls, but the hole is square to the part
/// itself (CamCraftLabs#1255).
pub fn check(
    rules: &Rules,
    (brep, mesh, acc): (&Brep, &Mesh, &Access),
    set: &[usize],
    s: &Settings,
) -> Vec<Hit> {
    let up = upright::vertical(&s.directions);
    let cut = upright::cut_by_the_side(brep, mesh, acc, &upright::in_the_plan(&up, set, s));
    let is_cut = |face: usize| cut.get(face) == Some(&true);
    // The normals and the tool directions seen in the part's own frame, so that the odd angle
    // and the draft do not depend on how the part is turned in the file (CamCraftLabs#1212).
    let frame = brep.frame();
    let dirs: Vec<V> = s.directions.iter().map(|&d| seen(frame, d)).collect();
    let mut groups: Vec<Group> = Vec::new();
    let mut add_to = |dir: V, t: Tilt, face: usize, hole: bool, at: V| match groups
        .iter_mut()
        .find(|g| g.hole == hole && same(g.dir, dir))
    {
        Some(g) => {
            g.faces.push(face);
            g.at = scale(add(g.at, at), 0.5);
        }
        None => groups.push(Group {
            dir,
            tilt: t,
            faces: vec![face],
            hole,
            at,
        }),
    };
    let square_walls = brep.square_walls();
    let square_cos = ALIGN_DEG.to_radians().cos();
    // Square to the part along a second block direction, as a hole in the leg of a gusset that is
    // held on its long side (CamCraftLabs#1255). Not square to a corner cut.
    let square = |dir: V| {
        square_walls
            .iter()
            .any(|n| dot(*n, dir).abs() >= square_cos)
    };
    let holes: Vec<cyl::CylGroup> = cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole())
        .collect();
    // The flat floor of a hole is square to the part when the hole is. The middle of the hole lies in
    // front of its floor, and behind the wall that it opens in.
    let is_floor = |f: &Face| {
        let beside = |g: &&cyl::CylGroup| {
            let both =
                |e: &Edge| e.faces.contains(&f.id) && e.faces.iter().any(|k| g.faces.contains(k));
            dot(g.axis, f.normal).abs() >= square_cos
                && dot(sub(g.centre, brep.centre(f)), f.normal) > 0.0
                && square(g.axis)
                && brep.edges.iter().any(both)
        };
        holes.iter().any(|g| beside(&g))
    };
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let n = seen(frame, f.normal);
        if drafts::draft_of(n, &dirs).is_some() || is_cut(f.id) {
            continue;
        }
        if let Some(t) = tilt(n).filter(|t| !is_cutter_angle(t) && !is_floor(f)) {
            add_to(f.normal, t, f.id, false, brep.centre(f));
        }
    }
    for g in &holes {
        // a hole axis has no sign: use the one whose largest part is positive
        let k = (0..3)
            .max_by(|a, b| g.axis[*a].abs().total_cmp(&g.axis[*b].abs()))
            .unwrap_or(2);
        let dir = if g.axis[k] < 0.0 {
            scale(g.axis, -1.0)
        } else {
            g.axis
        };
        if let Some(t) = tilt(seen(frame, dir)) {
            if !square(dir) {
                for f in &g.faces {
                    add_to(dir, t, *f, true, g.centre);
                }
            }
        }
    }
    let mut hits: Vec<Hit> = groups.into_iter().map(|g| finding(rules, g)).collect();
    // A wall that stands upright is no draft from a side, also at the angle of a stock taper. One
    // that leans from the top at such an angle keeps its note when a tool from a side cuts it too.
    let upright = upright::cut_by_the_side(brep, mesh, acc, &up);
    hits.extend(drafts::check(rules, brep, s, &|f| {
        let stock = drafts::stock_angle(f.deg, &s.draft_angles, s.draft_tolerance);
        upright.get(f.id) != Some(&true) && (stock.is_some() || !is_cut(f.id))
    }));
    hits
}

fn finding(rules: &Rules, g: Group) -> Hit {
    let t = g.tilt;
    let ids: Vec<String> = g.faces.iter().map(|f| format!("F{f}")).collect();
    let thing = if g.hole {
        tr!("angle.hole_axis", faces = ids.join(", "))
    } else {
        faces(&ids)
    };
    let (what, needs, severity) = if t.compound {
        (
            tr!(
                "angle.compound.what",
                thing = thing,
                deg = f1(t.deg),
                axis = t.from
            ),
            tr!("angle.compound.why"),
            Severity::Costly,
        )
    } else {
        (
            tr!(
                "angle.tilted.what",
                thing = thing,
                deg = f1(t.deg),
                axis = t.from,
                about = t.about.unwrap_or("?")
            ),
            if g.hole {
                tr!("angle.hole.why")
            } else {
                tr!("angle.face.why")
            },
            Severity::Note,
        )
    };
    hit(
        rules,
        HitSpec {
            rule: "MACH-ODD-ANGLE",
            severity: Some(severity),
            what,
            detail: tr!("place.near", thing = thing, at = p3(g.at)),
            measure: Some((
                tr!("angle.measure", deg = f1(t.deg), axis = t.from),
                tr!("angle.limit"),
            )),
            extra: needs,
            faces: g.faces,
            at: g.at,
        },
    )
}
