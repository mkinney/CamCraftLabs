//! Webs beside holes in a molded part (MOLD-HOLE-EDGE, CamCraftLabs#613): the material from the
//! side of a hole to a flat side face of the part (with or without draft), and from the side of
//! one hole to the side of the next, against a number of hole diameters (more for a threaded
//! hole).
//! Provenance: our own geometry (axis-to-plane and axis-to-axis distances, rays to confirm the
//! side face, as machinability's MACH-HOLE-EDGE of CamCraftLabs#612 measures them); the ratios
//! and their source are in data/mold/rules.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::settings::Settings;
use findings::Severity;
use machinability::brep::Brep;
use machinability::cyl::{self, CylGroup};
use machinability::geom::{Mesh, V, add, dot, len, scale, sub, unit};

const RULE: &str = "MOLD-HOLE-EDGE";
/// A side face leans at most this much from the hole axis (sine of the angle, about 10 degrees:
/// our own choice), so a side face with draft counts and a 45 degree chamfer does not.
const LEAN: f64 = 0.174;
/// Depth levels at which a ray confirms that the side face is the first one beside the hole.
const LEVELS: [f64; 5] = [0.1, 0.3, 0.5, 0.7, 0.9];
/// Levels near the two ends of the hole, where the web to a leaning side face is thinnest.
const ENDS: [f64; 2] = [0.01, 0.99];
/// The ray starts this far into the material from the hole wall.
const START: f64 = 1e-3;
const EPS: f64 = 1e-6;

/// What the check needs besides the part: the ratios of the rule table and the MOLD-THICK
/// limit on a thickened rim (None when the part has no nominal wall).
pub struct Limits {
    /// Web at least this many hole diameters.
    pub web: f64,
    /// The same for a threaded hole.
    pub thread: f64,
    /// The thickest rim that MOLD-THICK takes, in mm.
    pub thick_rim: Option<f64>,
}

/// The ratios of the rule table, and the rim limit from the nominal wall and MOLD-THICK.
pub fn limits(rules: &Rules, nominal: Option<f64>) -> Result<Limits, String> {
    let ratio = rules.limit("MOLD-THICK", "wall_ratio")?;
    Ok(Limits {
        web: rules.limit(RULE, "web_ratio")?,
        thread: rules.limit(RULE, "thread_ratio")?,
        thick_rim: nominal.map(|t| t / ratio),
    })
}

/// The side face with the thinnest web under the limit.
#[derive(Debug, Clone, Copy)]
struct Side {
    web: f64,
    face: usize,
}

/// A threaded face id that is not the wall of a hole of the part: an error, before the check.
pub fn validate(brep: &Brep, s: &Settings) -> Result<(), String> {
    let holes = holes(brep, &[]);
    for f in &s.threaded_faces {
        if !holes.iter().any(|g| g.faces.contains(f)) {
            return Err(format!(
                "threaded face F{f} is not the wall of a hole of the part"
            ));
        }
    }
    Ok(())
}

fn holes(brep: &Brep, skip: &[usize]) -> Vec<CylGroup> {
    cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole() && g.radius > EPS && g.depth > EPS)
        .filter(|g| g.radius.is_finite() && g.depth.is_finite())
        .filter(|g| !g.faces.iter().any(|f| skip.contains(f)))
        .collect()
}

/// The findings: one for each hole with a side face too near, one for each pair of holes with
/// too thin a web. Holes whose faces are in `skip` (the core holes of bosses, MOLD-BOSS's) are
/// left out.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    s: &Settings,
    lim: &Limits,
    skip: &[usize],
) -> Vec<Hit> {
    let holes = holes(brep, skip);
    let ratio = |g: &CylGroup| {
        if g.faces.iter().any(|f| s.threaded_faces.contains(f)) {
            lim.thread
        } else {
            lim.web
        }
    };
    let mut out = Vec::new();
    for g in &holes {
        let need = ratio(g) * 2.0 * g.radius;
        if let Some(side) = nearest_side(brep, mesh, g, need) {
            out.push(side_hit(rules, s, lim, g, side, need));
        }
    }
    for (i, a) in holes.iter().enumerate() {
        for b in holes.iter().skip(i + 1) {
            // The larger diameter, and the larger ratio when one of the two is threaded.
            let need = ratio(a).max(ratio(b)) * 2.0 * a.radius.max(b.radius);
            if let Some(web) = web_between(mesh, a, b)
                && web < need - EPS
            {
                out.push(pair_hit(rules, s, lim, (a, b), web, need));
            }
        }
    }
    out
}

/// The side face with the thinnest web under `need`, confirmed by a ray from the hole wall at
/// some depth level.
fn nearest_side(brep: &Brep, mesh: &Mesh, g: &CylGroup, need: f64) -> Option<Side> {
    let mut best: Option<Side> = None;
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let n = f.normal;
        let lean = dot(n, g.axis);
        if (len(n) - 1.0).abs() > 1e-3 || lean.abs() > LEAN {
            continue;
        }
        let Some(p) = f.vertices.first().copied().or(f.origin) else {
            continue;
        };
        // Square to the hole axis, towards the face.
        let out = unit(sub(n, scale(g.axis, lean)));
        // The point on the axis at depth level `k`, and the web from the hole wall there.
        let level = |k: f64| {
            let c = add(g.centre, scale(g.axis, (k - 0.5) * g.depth));
            (c, dot(sub(p, c), n) / dot(out, n) - g.radius)
        };
        // The web is linear in the depth: thinnest at an end. Far enough away: no ray needed.
        if level(0.0).1.min(level(1.0).1) >= need - EPS {
            continue;
        }
        let seen = |k: &f64| {
            let (c, web) = level(*k);
            // Not a face behind the axis, or one that the hole breaks through.
            (web.is_finite() && web > EPS && first_beside(mesh, c, g.radius, out, web, f.id))
                .then_some(web)
        };
        let Some(mid) = LEVELS.iter().filter_map(seen).reduce(f64::min) else {
            continue;
        };
        let web = ENDS.iter().filter_map(seen).fold(mid, f64::min);
        if web < need - EPS && best.is_none_or(|b| web < b.web) {
            best = Some(Side { web, face: f.id });
        }
    }
    best
}

/// True when a ray from the hole wall along `out`, at the point `c` of the axis, meets face
/// `face` first, at the web distance: the face is beside the hole and no other face is between.
fn first_beside(mesh: &Mesh, c: V, radius: f64, out: V, web: f64, face: usize) -> bool {
    let o = add(c, scale(out, radius + START));
    mesh.hit(o, out).is_some_and(|(t, tri)| {
        mesh.tris.get(tri).is_some_and(|x| x.face == face) && (t + START - web).abs() < 1e-3
    })
}

/// The web between two holes with parallel axes that share some depth; None for holes that are
/// not parallel, do not overlap along the axis, meet, or have no material between their facing
/// walls (a notch or an open side between them): a ray along the line of the centres, from the
/// wall of `a`, must meet a face of `b` at the web distance at one level of the common depth.
fn web_between(mesh: &Mesh, a: &CylGroup, b: &CylGroup) -> Option<f64> {
    if dot(a.axis, b.axis).abs() < 1.0 - 1e-6 {
        return None;
    }
    let ta = dot(a.centre, a.axis);
    let tb = dot(b.centre, a.axis);
    let lo = (ta - a.depth / 2.0).max(tb - b.depth / 2.0);
    let hi = (ta + a.depth / 2.0).min(tb + b.depth / 2.0);
    if hi - lo <= EPS {
        return None;
    }
    let v = sub(b.centre, a.centre);
    let across = sub(v, scale(a.axis, dot(v, a.axis)));
    let apart = len(across);
    let web = apart - a.radius - b.radius;
    if !web.is_finite() || web <= EPS || apart <= EPS {
        return None;
    }
    let u = scale(across, 1.0 / apart);
    // A faceted wall of `b` lies at most a chord's sag beyond its true radius.
    let slack = 1e-3 + 0.05 * b.radius;
    let solid = LEVELS.iter().any(|k| {
        let s = lo + k * (hi - lo);
        let o = add(
            add(a.centre, scale(a.axis, s - ta)),
            scale(u, a.radius + START),
        );
        mesh.hit(o, u).is_some_and(|(t, tri)| {
            let d = t + START - web;
            mesh.tris
                .get(tri)
                .is_some_and(|x| b.faces.contains(&x.face))
                && d > -1e-3
                && d < slack
        })
    });
    solid.then_some(web)
}

/// Costly in a glass-filled plastic, a note in an unfilled one (the source covers glass-filled
/// resins only).
fn severity(s: &Settings) -> Severity {
    if s.glass_filled {
        Severity::Costly
    } else {
        Severity::Note
    }
}

fn extra(s: &Settings, lim: &Limits, threaded: bool) -> String {
    let mut t = String::new();
    if threaded {
        t.push_str(&format!(
            "A hole is named as threaded, so the web must be {} x the diameter. ",
            lim.thread
        ));
    }
    if !s.glass_filled {
        t.push_str("The source covers glass-filled plastics; in an unfilled plastic this is a note (our own choice). ");
    }
    if let Some(rim) = lim.thick_rim {
        t.push_str(&format!(
            "A thickened rim round the hole stays within MOLD-THICK up to {rim:.2} mm."
        ));
    }
    t.trim_end().to_string()
}

fn side_hit(rules: &Rules, s: &Settings, lim: &Limits, g: &CylGroup, side: Side, need: f64) -> Hit {
    let d = 2.0 * g.radius;
    let threaded = g.faces.iter().any(|f| s.threaded_faces.contains(f));
    let faces: Vec<usize> = g.faces.iter().copied().chain([side.face]).collect();
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(severity(s)),
            what: format!(
                "hole D{d:.2} ({}) at {} leaves a web of {:.2} mm to the edge F{}",
                face_list(&g.faces),
                p3(g.centre),
                side.web,
                side.face
            ),
            detail: format!("faces {} near {}", face_list(&faces), p3(g.centre)),
            measure: Some((
                format!("web {:.2} mm ({:.2} x D)", side.web, side.web / d),
                format!("{:.2} mm or more ({} x D)", need, need / d),
            )),
            extra: extra(s, lim, threaded),
            first_fix: None,
            faces,
            at: g.centre,
        },
    )
}

fn pair_hit(
    rules: &Rules,
    s: &Settings,
    lim: &Limits,
    (a, b): (&CylGroup, &CylGroup),
    web: f64,
    need: f64,
) -> Hit {
    let threaded = a
        .faces
        .iter()
        .chain(&b.faces)
        .any(|f| s.threaded_faces.contains(f));
    let d = 2.0 * a.radius.max(b.radius);
    let faces: Vec<usize> = a.faces.iter().chain(&b.faces).copied().collect();
    let at = scale(add(a.centre, b.centre), 0.5);
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(severity(s)),
            what: format!(
                "holes D{:.2} ({}) at {} and D{:.2} ({}) at {} leave a web of {web:.2} mm between them",
                2.0 * a.radius,
                face_list(&a.faces),
                p3(a.centre),
                2.0 * b.radius,
                face_list(&b.faces),
                p3(b.centre)
            ),
            detail: format!("faces {} near {}", face_list(&faces), p3(at)),
            measure: Some((
                format!("web {web:.2} mm ({:.2} x the larger D)", web / d),
                format!("{need:.2} mm or more ({} x D{d:.2})", need / d),
            )),
            extra: extra(s, lim, threaded),
            first_fix: None,
            faces,
            at,
        },
    )
}
