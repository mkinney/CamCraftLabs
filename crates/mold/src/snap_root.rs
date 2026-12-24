//! MOLD-SNAP-ROOT (CamCraftLabs#615): where a picked snap-fit arm joins its wall. The arm is at
//! most 1/2 to 2/3 as thick as the wall it stands on, and the inside corners at its root have a
//! radius of at least 0.38 mm (Bayer, Part and Mold Design p. 87, as given in the issue).
//! Provenance: our own code and our own measure of the wall and the corners; the limits and
//! their source are in data/mold/rules.json; the method is in docs/decisions/615-snap-fit.md.

use crate::catalog::{f2, t, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::snap::{Arm, measure};
use crate::topo::{is_concave_edge, is_sharp_edge, pair};
use findings::catalog::is_filled;
use findings::{Finding, Severity};
use machinability::brep::{Brep, edge_dir};
use machinability::geom::{Mesh, V, add, cross, dot, scale, sub, unit};

const RULE: &str = "MOLD-SNAP-ROOT";
/// Two directions within this cosine are one (about 0.8 degree).
const SAME: f64 = 0.9999;
/// How far a corner may lie from where the arm's root puts it, in mm.
const NEAR: f64 = 0.02;
/// How far inside the wall's face the wall is measured from, in mm.
const INSIDE: f64 = 1e-3;

/// The thickness of the wall that the arm stands on: from the wall's face just beside the arm,
/// on each of its two broad sides, straight through to the wall's other side; the thinner of the
/// two. None when there is no wall beside the arm (the arm goes on from the edge of a wall).
pub fn wall_behind(mesh: &Mesh, arm: &Arm) -> Option<f64> {
    let into = scale(arm.out, -1.0);
    [1.0, -1.0]
        .iter()
        .filter_map(|side| {
            let beside = add(arm.root, scale(arm.across, side * arm.thickness));
            let (t, i) = mesh.hit(add(beside, scale(into, INSIDE)), into)?;
            // The way out of the material; a face that looks back is met from outside.
            (dot(mesh.tris.get(i)?.n, into) > 0.0).then_some(t + INSIDE)
        })
        .min_by(f64::total_cmp)
}

/// The inside radius at the root on one broad side of the arm (`side`: +1 or -1 along
/// `arm.across`): the radius of its fillet, 0 for a sharp corner, and None when there is no
/// corner there that the check can read (the side goes on into the wall, a chamfer).
pub fn corner_radius(brep: &Brep, arm: &Arm, side: f64) -> Option<f64> {
    let width = unit(cross(arm.out, arm.across));
    // A point relative to the corner of the arm's side and the wall's face: (away from the arm's
    // side, from the wall toward the hook).
    let corner = add(arm.root, scale(arm.across, side * arm.thickness / 2.0));
    let place = |p: V| {
        let d = sub(p, corner);
        (side * dot(d, arm.across), dot(d, arm.out))
    };
    let middle = dot(arm.root, width);
    let crosses = |points: &mut dyn Iterator<Item = f64>| {
        let (lo, hi) = points.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x), hi.max(x))
        });
        lo <= middle && middle <= hi
    };
    let fillet = brep
        .faces
        .iter()
        .filter(|f| f.kind == "cylinder" && f.concave == Some(true))
        .filter_map(|f| {
            let (r, axis, origin) = (f.radius?, f.axis?, f.origin?);
            let (away, up) = place(origin);
            (dot(unit(axis), width).abs() > SAME
                && (away - r).abs() < NEAR
                && (up - r).abs() < NEAR
                && crosses(&mut f.vertices.iter().map(|v| dot(*v, width))))
            .then_some(r)
        })
        .min_by(f64::total_cmp);
    fillet.or_else(|| {
        brep.edges
            .iter()
            .filter(|e| e.line && dot(edge_dir(e), width).abs() > SAME)
            .filter(|e| {
                let (away, up) = place(e.mid);
                away.abs() < NEAR && up.abs() < NEAR
            })
            .filter(|e| crosses(&mut [e.a, e.b].iter().map(|v| dot(*v, width))))
            .any(|e| {
                pair(brep, e)
                    .is_some_and(|(a, b)| is_sharp_edge(e, a, b) && is_concave_edge(e, a, b))
            })
            .then_some(0.0)
    })
}

/// True when MOLD-RIB already reports this arm as too thick: the score counts it there.
fn counted_as_rib(found: &[Hit], ids: &[usize]) -> bool {
    found.iter().any(|h| {
        let f: &Finding = &h.finding;
        f.rule_id == "MOLD-RIB"
            && f.why
                .measured
                .as_deref()
                .is_some_and(|m| is_filled(t("rib.thick.measure"), m))
            && h.faces.iter().all(|x| ids.contains(x))
    })
}

/// MOLD-SNAP-ROOT for each picked arm (`arms`: the face ids of each arm). `found` is what the
/// other rules reported: an arm that MOLD-RIB already reports as too thick gets a note.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    arms: &[Vec<usize>],
    found: &[Hit],
) -> Result<Vec<Hit>, String> {
    let most = rules.limit(RULE, "thickness_ratio")?;
    let show = rules.limit(RULE, "thickness_note_ratio")?;
    let least = rules.limit(RULE, "root_radius_mm")?;
    let mut out = Vec::new();
    for ids in arms {
        let arm = measure(brep, ids)?;
        let label = face_list(ids);
        let mut add = |severity, what: String, measured: String, limit: String, extra: String| {
            out.push(hit(
                rules,
                HitSpec {
                    rule: RULE,
                    severity: Some(severity),
                    what: tr!("snap_root.what", faces = label, problem = what),
                    detail: tr!("snap_root.place", faces = label, at = p3(arm.root)),
                    measure: Some((measured, limit)),
                    extra,
                    first_fix: None,
                    faces: ids.clone(),
                    at: arm.root,
                },
            ));
        };
        if let Some(wall) = wall_behind(mesh, &arm) {
            let (h, ratio) = (arm.thickness, arm.thickness / wall);
            let of = |id| tr!(id, h = f2(h), wall = f2(wall), ratio = f2(ratio));
            let measured = of("snap_root.measure");
            if ratio > most + 1e-6 {
                let rib = counted_as_rib(found, ids);
                add(
                    if rib {
                        Severity::Note
                    } else {
                        Severity::Costly
                    },
                    of("snap_root.thick.what"),
                    measured,
                    tr!("snap_root.thick.limit", max = f2(most * wall)),
                    if rib {
                        tr!("snap_root.thick.rib")
                    } else {
                        String::new()
                    },
                );
            } else if ratio > show + 1e-6 {
                add(
                    Severity::Note,
                    of("snap_root.sink.what"),
                    measured,
                    tr!(
                        "snap_root.sink.limit",
                        min = f2(show * wall),
                        max = f2(most * wall)
                    ),
                    String::new(),
                );
            }
        }
        let tight = [1.0, -1.0]
            .iter()
            .filter_map(|side| corner_radius(brep, &arm, *side))
            .min_by(f64::total_cmp)
            .filter(|r| *r < least - 1e-6);
        if let Some(r) = tight {
            let what = if r > 0.0 {
                tr!("snap_root.tight.what", r = f2(r), min = least)
            } else {
                tr!("snap_root.sharp.what", min = least)
            };
            add(
                Severity::Note,
                what,
                tr!("snap_root.corner.measure", r = f2(r)),
                tr!("snap_root.corner.limit", min = least),
                tr!("snap_root.corner.why"),
            );
        }
    }
    Ok(out)
}
