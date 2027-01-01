//! MACH-HOLD (CamCraftLabs#336): each setup of the plan needs a way to hold the part, and the
//! overhang advice of the setups finding (walls that lean out: a lollipop cutter from the top, or
//! a 4th axis or 3+2, before more side setups).
//! Provenance: our own geometry (plan.rs); the holding methods are from Fitzpatrick, Machining and
//! CNC Technology (3rd ed.), pp. 659-662, named in data/machinability/rules.json.

use crate::access::Access;
use crate::approach::MIN_APPROACH;
use crate::brep::Brep;
use crate::geom::{add, scale};
use crate::groups::capital;
use crate::plan::{self, Hold, Setup};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::{sentences, t, tr};
use findings::Severity;

/// One finding for each setup that has no way to hold the part. It is costly while another setup
/// can be held, and "cannot be made as designed" only when no setup of the plan can.
pub fn check(rules: &Rules, brep: &Brep, setups: &[Setup], s: &Settings) -> Vec<Hit> {
    let held: Vec<&Setup> = setups.iter().filter(|p| p.hold != Hold::None).collect();
    let sev = if held.is_empty() {
        Severity::WillFail
    } else {
        Severity::Costly
    };
    let (lo, hi) = brep.bbox();
    let at = scale(add(lo, hi), 0.5);
    let g = s.min_grip;
    let others = if held.is_empty() {
        t("hold.others.none").to_string()
    } else {
        let list: Vec<String> = held
            .iter()
            .map(|p| format!("{} ({})", p.side, plan::hold_text(&p.hold)))
            .collect();
        tr!("hold.others.held", list = list.join("; "))
    };
    setups
        .iter()
        .filter(|p| p.hold == Hold::None)
        .map(|p| {
            hit(
                rules,
                HitSpec {
                    rule: "MACH-HOLD",
                    severity: Some(sev),
                    what: tr!("hold.what", side = p.side),
                    detail: tr!("hold.at", side = p.side, at = p3(at)),
                    measure: Some((t("hold.measure").into(), tr!("hold.limit", grip = g))),
                    extra: sentences(&[
                        tr!(
                            "hold.why",
                            side = p.side,
                            faces = plan::faces_text(&p.faces),
                            grip = g
                        ),
                        others.clone(),
                    ]),
                    faces: p.faces.clone(),
                    at,
                },
            )
        })
        .collect()
}

/// The faces that a side setup (not the top or the bottom) cuts and that lean out over the part
/// somewhere (an overhang: a normal pointing down by `MIN_APPROACH` or more).
pub fn overhangs(acc: &Access, setups: &[Setup]) -> Vec<usize> {
    let side: Vec<usize> = setups
        .iter()
        .filter(|p| p.direction[2].abs() < 1.0 - 1e-6)
        .flat_map(|p| p.faces.iter().copied())
        .collect();
    let mut out: Vec<usize> = side
        .into_iter()
        .filter(|&f| {
            let own = acc.samples.of_face(f).iter();
            own.map(|&i| acc.samples[i as usize].n[2])
                .any(|z| z < -MIN_APPROACH)
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The text the setups finding adds: the plan, and for walls that lean out the advice to try a
/// lollipop cutter from the top or a 4th axis or 3+2 before more side setups.
pub fn setups_extra(setups: &[Setup], overhang: &[usize]) -> String {
    let mut all = vec![tr!("plan.all", plan = plan::text(setups))];
    if !overhang.is_empty() {
        let faces = capital(&plan::faces_text(overhang));
        all.push(tr!("hold.overhang", faces = faces));
    }
    sentences(&all)
}
