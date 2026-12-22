//! Side actions (CamCraftLabs#569): an undercut that a slide moving across the pull can leave is a
//! costed MOLD-SIDE-ACTION, sized as an angle-pin slide, instead of MOLD-UNDERCUT.
//! Provenance: our own ray test (the one of `undercut`, along the slide's direction); the pin
//! angle, heel block and travel rules are in data/mold/rules.json (Menges, Jones, Dangel).

use crate::catalog::{f1, f2, faces_near, tr};
use crate::hit::{HitSpec, face_list};
use crate::rules::Rules;
use crate::sample::Field;
use crate::settings::label;
use crate::undercut::{held_at, runs_along};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, dot, len, unit};

/// A side action closer than this to the pull (about 1 degree) runs along it, not across it.
const ACROSS: f64 = 0.9998;

/// The side actions as unit vectors, each checked against the pull `pull` (a unit vector): a side
/// action must be a direction, and must not run along the pull.
pub fn checked(sides: &[V], pull: V) -> Result<Vec<V>, String> {
    sides
        .iter()
        .map(|d| {
            if len(*d) < 1e-9 || d.iter().any(|x| !x.is_finite()) {
                return Err(tr!("side.zero"));
            }
            let u = unit(*d);
            if dot(u, pull).abs() > ACROSS {
                return Err(tr!("side.along_pull", way = label(u), pull = label(pull)));
            }
            Ok(u)
        })
        .collect()
}

/// True when every held sample of the faces `group` can leave along `d` (and there is one).
fn frees(brep: &Brep, mesh: &Mesh, field: &Field, held: &[bool], group: &[usize], d: V) -> bool {
    let mut any = false;
    for (sm, _) in field
        .samples
        .iter()
        .zip(held)
        .filter(|(sm, h)| **h && group.contains(&sm.face))
    {
        let Some(face) = brep.faces.get(sm.face) else {
            continue;
        };
        if held_at(
            mesh,
            sm.p,
            sm.n,
            face.normal,
            d,
            sm.face,
            runs_along(face, d),
            field.spacing,
        ) {
            return false;
        }
        any = true;
    }
    any
}

/// How deep the faces `group` reach along `d`: the spread of their corners along it.
fn depth(brep: &Brep, group: &[usize], d: V) -> f64 {
    let (lo, hi) = group
        .iter()
        .filter_map(|id| brep.faces.get(*id))
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, d))
        .fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
    if hi >= lo { hi - lo } else { 0.0 }
}

/// The finding for the undercut faces `group` (marked at `at`) when one of the side actions
/// `sides` frees every held sample of it; None when none does. `pull_hold` says what the pull
/// alone would meet (the per cent undercut).
#[allow(clippy::too_many_arguments)]
pub fn spec(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    field: &Field,
    held: &[bool],
    group: &[usize],
    sides: &[V],
    at: V,
    pull_hold: &str,
) -> Result<Option<HitSpec<'static>>, String> {
    let Some(d) = sides
        .iter()
        .copied()
        .find(|d| frees(brep, mesh, field, held, group, *d))
    else {
        return Ok(None);
    };
    let rule = "MOLD-SIDE-ACTION";
    let angle = rules.limit(rule, "pin_deg")?;
    let heel = angle + rules.limit(rule, "heel_over_pin_deg")?;
    let clearance = rules.limit(rule, "clearance_mm")?;
    let deep = depth(brep, group, d);
    let travel = deep + clearance;
    // Length along the inclined pin: a pin at `angle` from the opening direction moves the
    // slide by L sin(angle) over an engaged length L.
    let pin = travel / angle.to_radians().sin();
    let way = label(d);
    Ok(Some(HitSpec {
        rule,
        severity: None,
        what: tr!("side.what", faces = face_list(group), way = way),
        detail: faces_near(group, at),
        measure: Some((
            tr!("side.measure", depth = f2(deep), way = way),
            tr!("side.limit", travel = f2(travel), clearance = clearance),
        )),
        extra: tr!(
            "side.why",
            angle = angle,
            pin = f1(pin),
            heel = heel,
            held = pull_hold
        ),
        first_fix: None,
        faces: group.to_vec(),
        at,
    }))
}
