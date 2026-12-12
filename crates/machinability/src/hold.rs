//! MACH-HOLD (CamCraftLabs#336): each setup of the plan needs a way to hold the part, and the
//! overhang advice of the setups finding (walls that lean out: a lollipop cutter from the top, or
//! a 4th axis or 3+2, before more side setups).
//! Provenance: our own geometry (plan.rs); the holding methods are from Fitzpatrick, Machining and
//! CNC Technology (3rd ed.), pp. 659-662, named in data/machinability/rules.json.

use crate::access::Access;
use crate::approach::MIN_APPROACH;
use crate::brep::Brep;
use crate::geom::{add, scale};
use crate::plan::{self, Hold, Setup};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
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
        "No setup of the plan can be held.".to_string()
    } else {
        format!(
            "The other setups can be held: {}.",
            held.iter()
                .map(|p| format!("{} ({})", p.side, plan::hold_text(&p.hold)))
                .collect::<Vec<_>>()
                .join("; ")
        )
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
                    what: format!(
                        "the {} setup: no clamp pair and no flat face to sit on",
                        p.side
                    ),
                    detail: format!("{} setup, part centre {}", p.side, p3(at)),
                    measure: Some((
                        "no clamp pair, no flat face to sit on".into(),
                        format!(
                            "two opposite flat faces sharing {g} x {g} mm, or a flat face under the whole part"
                        ),
                    )),
                    extra: format!(
                        "In this setup the part lies with its {} side up and the setup cuts {}. A vise needs two opposite flat faces that this setup does not cut, sharing at least {g} mm of height and {g} mm of length, with nothing of the part sticking out past the jaws in that band; a plate, tape or a vacuum table needs a flat face under the whole part. {others}",
                        p.side,
                        plan::faces_text(&p.faces)
                    ),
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
            acc.samples
                .iter()
                .any(|sm| sm.face == f && sm.n[2] < -MIN_APPROACH)
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The text the setups finding adds: the plan, and for walls that lean out the advice to try a
/// lollipop cutter from the top or a 4th axis or 3+2 before more side setups.
pub fn setups_extra(setups: &[Setup], overhang: &[usize]) -> String {
    let mut t = format!("The plan: {}.", plan::text(setups));
    if !overhang.is_empty() {
        t.push_str(&format!(
            " {} lean out over the part (an overhang) and only a side setup reaches them. Before more side setups, try cutting them from the top with a lollipop (undercut) end mill, or a 4th axis or 3+2 machine that reaches them in one clamping.",
            capital(&plan::faces_text(overhang))
        ));
    }
    t
}

fn capital(t: &str) -> String {
    let mut c = t.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
