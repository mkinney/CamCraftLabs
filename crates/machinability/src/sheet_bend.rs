//! The bend radius of a bent sheet part against the least one its material takes (MACH-SHEET-BEND,
//! CamCraftLabs#642), and the bends with no inside radius, which have no inside cylinder face.
//! Provenance: our own geometry on the reader's faces; the least radius is k x the thickness, with
//! k from Bralla, Design for Manufacturability Handbook, 2nd ed., Table 3.4.1, p. 3.62, and Bowman,
//! Sheet Metal Work, Table 10 (data/machinability/materials.json, `bend_k`).

use crate::brep::{Brep, Edge, Face, edge_dir};
use crate::corners::is_concave;
use crate::geom::{Mesh, V, cross, dot, len, scale, sub, unit};
use crate::machines::short;
use crate::material::{BendK, Material};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::sheet::Sheet;
use crate::text::{f2, sentences, tr};
use findings::Severity;

/// An inside radius under this is no radius (our own choice: CAD stand-ins for a sharp bend).
const SHARP: f64 = 0.02;
/// Slack in mm on the thickness steps and on the limit, for the rounding of a STEP file (our own).
const SLACK: f64 = 0.01;

/// A bend with no inside radius: the two inner flats and the middle of the edge where they meet.
#[derive(Debug, Clone, PartialEq)]
pub struct SharpBend {
    pub faces: [usize; 2],
    pub at: V,
    /// True when the outside is a round about the inside edge, which only a bend has. A square
    /// outside corner can also be milled, so it counts only in a part with another bend.
    pub round: bool,
    /// The outside of the bend: the round faces about the inside edge, and each pair of planes that
    /// meet at a square corner behind it.
    pub outside: Vec<Vec<usize>>,
}

/// The two plane faces of a straight edge that are not in one plane.
fn flats<'a>(brep: &'a Brep, e: &Edge) -> Option<(&'a Face, &'a Face)> {
    let [a, b] = e.faces.as_slice() else {
        return None;
    };
    let (a, b) = (brep.faces.get(*a)?, brep.faces.get(*b)?);
    let planes = e.line && a.kind == "plane" && b.kind == "plane";
    (planes && len(cross(unit(a.normal), unit(b.normal))) > 0.02).then_some((a, b))
}

/// Distance of `p` from the line of the edge `e`.
fn off_line(p: V, e: &Edge) -> f64 {
    let (d, a) = (sub(p, e.a), edge_dir(e));
    len(sub(d, scale(a, dot(d, a))))
}

/// The sharp inside bends of a sheet of thickness `t`: a concave edge of two planes, and outside
/// it either a round of radius `t` about that edge, or the corner of the two planes `t` behind.
pub fn sharp(brep: &Brep, t: f64) -> Vec<SharpBend> {
    let near = 0.1 * t + 0.01;
    let mut out = Vec::new();
    for e in &brep.edges {
        let Some((a, b)) = flats(brep, e) else {
            continue;
        };
        if !is_concave(a, b, e.mid) {
            continue;
        }
        let d = edge_dir(e);
        let about = brep.faces.iter().filter(|f| {
            f.kind == "cylinder"
                && f.concave == Some(false)
                && f.radius.is_some_and(|r| (r - t).abs() <= near)
                && f.axis.is_some_and(|x| dot(unit(x), d).abs() > 0.999)
                && f.origin.is_some_and(|o| off_line(o, e) <= near)
        });
        let rounds: Vec<Vec<usize>> = about.map(|f| vec![f.id]).collect();
        // `f` is the other side of the sheet behind the flat `of`
        let behind = |f: &Face, of: &Face| {
            dot(unit(f.normal), unit(of.normal)) < -0.999
                && f.origin
                    .is_some_and(|o| (dot(sub(e.mid, o), unit(of.normal)) - t).abs() <= near)
        };
        let square = brep.edges.iter().filter_map(|o| {
            let (x, y) = flats(brep, o)?;
            let fits = (behind(x, a) && behind(y, b)) || (behind(x, b) && behind(y, a));
            fits.then(|| vec![x.id, y.id])
        });
        let round = !rounds.is_empty();
        let mut outside = rounds;
        outside.extend(square);
        if !outside.is_empty() {
            out.push(SharpBend {
                faces: [a.id, b.id],
                at: e.mid,
                round,
                outside,
            });
        }
    }
    out
}

/// The row of the material's table for a sheet of thickness `t`.
pub(crate) fn row(m: &Material, t: f64) -> Option<&BendK> {
    m.bend_k
        .iter()
        .find(|k| k.up_to.is_none_or(|u| t <= u + SLACK))
}

/// The sentence for the sheet finding when the material has no limit to compare with.
pub fn not_checked(m: &Material, t: f64) -> Option<String> {
    if row(m, t).is_some() {
        return None;
    }
    Some(if m.bend_k.is_empty() {
        tr!("bend.unchecked.material", material = m.name)
    } else {
        tr!("bend.unchecked.thickness", material = m.name, t = f2(t))
    })
}

/// The findings of a bent sheet part: the sheet finding (with a note when the bend radius has no
/// limit for this material, CamCraftLabs#642), MACH-SHEET-BEND and MACH-SHEET-HOLE (whose least
/// pierced hole is the material's, CamCraftLabs#589).
pub fn sheet_hits(rules: &Rules, brep: &Brep, mesh: &Mesh, sh: &Sheet, m: &Material) -> Vec<Hit> {
    let mut h = crate::sheet::sheet_hit(rules, brep, sh);
    if let Some(note) = not_checked(m, sh.thickness) {
        let why = &mut h.finding.why.text;
        *why = sentences(&[std::mem::take(why), note]);
    }
    let mut hits = vec![h];
    hits.extend(check(rules, brep, sh, m));
    hits.extend(crate::sheet_holes::check(rules, brep, mesh, sh, m));
    hits
}

/// MACH-SHEET-BEND: each bend whose inside radius is under k x the thickness; a bend with no
/// radius at all cannot be made. Nothing for a material or a thickness with no value.
pub fn check(rules: &Rules, brep: &Brep, sh: &Sheet, m: &Material) -> Vec<Hit> {
    let t = sh.thickness;
    let Some(k) = row(m, t) else {
        return Vec::new();
    };
    let need = k.across * t;
    let round = sh.bends.iter().filter_map(|&(inner, outer)| {
        let f = brep.faces.get(inner)?;
        Some((f.radius?, vec![inner, outer], brep.centre(f)))
    });
    let sharp = sh.sharp.iter().map(|b| (0.0, b.faces.to_vec(), b.at));
    round
        .chain(sharp)
        .filter(|(r, _, _)| *r < need - SLACK)
        .map(|(r, faces, at)| {
            let none = r < SHARP;
            let mut extra = vec![match k.along {
                Some(a) => tr!(
                    "bend.why.given",
                    material = m.name,
                    t = f2(t),
                    r = f2(need),
                    k = short(k.across),
                    along = f2(a * t),
                    k_along = short(a)
                ),
                None => tr!(
                    "bend.why.no_along",
                    material = m.name,
                    t = f2(t),
                    r = f2(need),
                    k = short(k.across)
                ),
            }];
            for text in [&m.bend_source, &m.bend_note].into_iter().flatten() {
                let stop = if text.ends_with(['.', '。', '।']) {
                    ""
                } else {
                    "."
                };
                extra.push(format!("{text}{stop}"));
            }
            hit(
                rules,
                HitSpec {
                    rule: "MACH-SHEET-BEND",
                    severity: none.then_some(Severity::WillFail),
                    what: if none {
                        tr!("bend.none.what", t = f2(t))
                    } else {
                        tr!("bend.what", t = f2(t), r = f2(r))
                    },
                    detail: tr!("bend.at", faces = format!("{faces:?}"), at = p3(at)),
                    measure: Some((
                        tr!("bend.measure", r = f2(r)),
                        tr!("bend.limit", r = f2(need), k = short(k.across), t = f2(t)),
                    )),
                    extra: sentences(&extra),
                    faces,
                    at,
                },
            )
        })
        .collect()
}
