//! MOLD-WALL-VAR (CamCraftLabs#649): the note for a marked flow leader that is thicker than the
//! nominal wall by more than the source allows.
//! Provenance: our own geometry; the limit and its source (Bayer, pp. 20-22) are in
//! data/mold/rules.json.

use super::{Part, RULE};
use crate::catalog::{f0, f2, tr};
use crate::hit::{Hit, HitSpec, hit, p3};
use crate::material::Family;
use crate::rules::Rules;
use crate::topo::middle;
use findings::Severity;
use machinability::geom::V;

/// A note for each marked flow leader thicker than the nominal wall by more than the source's
/// limit. A marked face that measures no wall is refused: the mark would do nothing.
/// `most` is the limit `leader_ratio` of the rule.
pub(super) fn notes(
    rules: &Rules,
    p: &Part,
    (id, family): (&str, Family),
    leaders: &[usize],
    (nominal, most): (f64, f64),
) -> Result<Vec<Hit>, String> {
    let mut out = Vec::new();
    for &f in leaders {
        let t = crate::walls::face_wall(p.field, f).ok_or_else(|| tr!("wall.no_face", face = f))?;
        let over = t / nominal - 1.0;
        if over <= most + 1e-6 {
            continue;
        }
        let points: Vec<V> = p
            .field
            .of_face(f)
            .into_iter()
            .map(|i| p.field.samples[i].p)
            .collect();
        let at = middle(&points);
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: Some(Severity::Note),
                what: tr!(
                    "wall_var.leader.what",
                    face = f,
                    t = f2(t),
                    percent = f0(100.0 * over)
                ),
                detail: tr!("place.face", face = f, at = p3(at)),
                measure: Some((
                    tr!("wall_var.leader.measure", t = f2(t)),
                    tr!(
                        "wall_var.leader.limit",
                        max = f2(nominal * (1.0 + most)),
                        nominal = f2(nominal),
                        percent = 100.0 * most
                    ),
                )),
                extra: if family == Family::Semicrystalline {
                    tr!("wall_var.leader.why", material = id)
                } else {
                    String::new()
                },
                first_fix: None,
                faces: vec![f],
                at,
            },
        ));
    }
    Ok(out)
}
