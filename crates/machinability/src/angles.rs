//! Faces and hole axes at an odd angle: square to no axis of the part, so the part must be
//! tilted (sine plate or vise, angle plate, tilting table, 4th axis) or a 3+2 or 5-axis machine
//! must reach them (CamCraftLabs#33, web research pass).
//! Provenance: our own geometry on the B-rep normals and hole axes; the standard angle cutters
//! (45 and 60 degrees) and the sine bar are in Machinery's Handbook, named in rules.json.

use crate::brep::Brep;
use crate::cyl;
use crate::drafts;
use crate::geom::{V, add, scale};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use findings::Severity;

/// A direction closer than this to an axis counts as square to it.
const ALIGN_DEG: f64 = 0.5;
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
    if deg < ALIGN_DEG {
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
/// stock taper angle, else MACH-ODD-ANGLE, and is not also reported here per side.
pub fn check(rules: &Rules, brep: &Brep, s: &Settings) -> Vec<Hit> {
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
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        if drafts::draft_of(f.normal, &s.directions).is_some() {
            continue;
        }
        if let Some(t) = tilt(f.normal).filter(|t| !is_cutter_angle(t)) {
            add_to(f.normal, t, f.id, false, brep.centre(f));
        }
    }
    for g in cyl::groups(brep).iter().filter(|g| g.is_hole()) {
        // a hole axis has no sign: use the one whose largest part is positive
        let k = (0..3)
            .max_by(|a, b| g.axis[*a].abs().total_cmp(&g.axis[*b].abs()))
            .unwrap_or(2);
        let dir = if g.axis[k] < 0.0 {
            scale(g.axis, -1.0)
        } else {
            g.axis
        };
        if let Some(t) = tilt(dir) {
            for f in &g.faces {
                add_to(dir, t, *f, true, g.centre);
            }
        }
    }
    let mut hits: Vec<Hit> = groups.into_iter().map(|g| finding(rules, g)).collect();
    hits.extend(drafts::check(rules, brep, s));
    hits
}

fn finding(rules: &Rules, g: Group) -> Hit {
    let t = g.tilt;
    let ids = g
        .faces
        .iter()
        .map(|f| format!("F{f}"))
        .collect::<Vec<_>>()
        .join(", ");
    let thing = if g.hole {
        format!("hole axis (faces {ids})")
    } else if g.faces.len() == 1 {
        format!("face {ids}")
    } else {
        format!("faces {ids}")
    };
    let (what, needs, severity) = if t.compound {
        (
            format!(
                "{thing} at a compound angle, {:.1} deg from {}",
                t.deg, t.from
            ),
            "It needs a compound sine plate, a tilting rotary table, or a 3+2 or 5-axis machine.",
            Severity::Costly,
        )
    } else {
        (
            format!(
                "{thing} at {:.1} deg from {} (tilted about {})",
                t.deg,
                t.from,
                t.about.unwrap_or("?")
            ),
            if g.hole {
                "It needs a sine plate or sine vise, an angle plate, a tilting table or a 4th axis."
            } else {
                "It needs a sine plate or sine vise, an angle plate, a tilting table or a 4th axis, or a 3D finishing path with a ball end mill."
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
            detail: format!("{thing} near {}", p3(g.at)),
            measure: Some((
                format!("{:.1} deg from {}", t.deg, t.from),
                "square to an axis, or 30, 45 or 60 deg about one axis (a standard angle cutter)"
                    .into(),
            )),
            extra: needs.into(),
            faces: g.faces,
            at: g.at,
        },
    )
}
