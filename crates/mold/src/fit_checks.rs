//! Three rules of the machine fit (CamCraftLabs#233): MOLD-SHOT, MOLD-CLAMP and MOLD-SIZE (MOLD-FLOW
//! is in `fit_flow`), each against the machine, material and process rows of data/mold/.
//! Provenance: our own code; the limits and their sources are in the data.

use crate::catalog::{f1, f2, t, tr};
use crate::data::Value;
use crate::fit::{Ctx, Fit, MM_PER_IN, finding, known, mm, mm3};
use findings::Severity;

fn range(v: &Value) -> Option<(f64, f64)> {
    let lo = v.min.or(v.max)?;
    Some((lo, v.max.unwrap_or(lo)))
}

/// MOLD-SHOT: every cavity plus the feed system within the process's share of the barrel
/// (Bryce vol. I p. 61, processes.json `shot_fraction`). Epoxy tooling runs on the same
/// injection machines, so it takes the injection row's share when its own row has none.
pub(crate) fn shot(c: &Ctx, fit: &mut Fit) -> Result<(), String> {
    let Some(rule) = c.rule("MOLD-SHOT") else {
        return Ok(());
    };
    let frac = known(c.process, "shot_fraction")
        .or_else(|| {
            c.t.processes
                .rows
                .get("injection")
                .and_then(|p| known(p, "shot_fraction"))
        })
        .ok_or(t("fit.shot.no_fraction"))?;
    let (lo, hi) = range(frac).ok_or(t("fit.shot.fraction_number"))?;
    let Some(cap) = known(c.machine, "shot") else {
        fit.notes
            .push(tr!("fit.shot.no_size", machine = c.machine.name));
        return Ok(());
    };
    let shot_cm3 = fit.shot_mm3 / 1000.0;
    let Some(cap_mm3) = mm3(cap) else {
        let size = format!(
            "{} {}",
            cap.max.or(cap.min).unwrap_or(0.0),
            cap.unit.as_deref().unwrap_or("")
        );
        let what = tr!(
            "fit.shot.mass",
            machine = c.machine.name,
            size = size,
            note = cap
                .text
                .as_deref()
                .map_or(String::new(), |words| format!(", {words}")),
            material = c.material.name,
            shot = f2(shot_cm3)
        );
        fit.findings.push(finding(
            c,
            "MOLD-SHOT",
            rule,
            Severity::Note,
            what,
            None,
            None,
            &[cap],
            false,
        ));
        return Ok(());
    };
    let share = fit.shot_mm3 / cap_mm3 * 100.0;
    fit.shot_capacity_mm3 = Some(cap_mm3);
    fit.shot_fraction = Some(share / 100.0);
    fit.shot_over = share > hi;
    fit.shot_under = share < lo;
    if share < lo || share > hi {
        let id = if share < lo {
            "fit.shot.below"
        } else {
            "fit.shot.above"
        };
        let what = tr!(
            id,
            shot = f2(shot_cm3),
            share = f1(share),
            machine = c.machine.name,
            capacity = f2(cap_mm3 / 1000.0),
            lo = lo,
            hi = hi
        );
        fit.findings.push(finding(
            c,
            "MOLD-SHOT",
            rule,
            rule.severity,
            what,
            Some(tr!("fit.shot.measure", share = f1(share))),
            Some(format!("{lo}-{hi} %")),
            &[cap, frac],
            true,
        ));
    }
    Ok(())
}

/// MOLD-CLAMP: the projected area of cavities and feed times the material's tonnage per in2
/// (Rees and Catoen pp. 217, 219, materials.json `clamp`), the upper end of its range, under the
/// machine's clamp force; and the area under the machine's own area limit, where it gives one.
pub(crate) fn clamp(c: &Ctx, fit: &mut Fit) -> Result<(), String> {
    let Some(rule) = c.rule("MOLD-CLAMP") else {
        return Ok(());
    };
    let tpa = known(c.material, "clamp")
        .filter(|v| v.unit.as_deref() == Some("t/in2"))
        .ok_or_else(|| tr!("fit.clamp.no_tonnage", material = c.material.name))?;
    let (lo, hi) = range(tpa).ok_or(t("fit.clamp.tonnage_number"))?;
    let area_in2 = fit.projected_mm2 / MM_PER_IN.powi(2);
    let need = (area_in2 * lo, area_in2 * hi);
    fit.clamp_needed_t = Some(need);
    for key in ["parting_area", "projected_area"] {
        if let Some(v) = known(c.machine, key).filter(|v| v.unit.as_deref() == Some("in2"))
            && let Some(max) = v.max
            && area_in2 > max
        {
            let what = tr!(
                "fit.clamp.area",
                area = f2(area_in2),
                machine = c.machine.name,
                max = max
            );
            fit.findings.push(finding(
                c,
                "MOLD-CLAMP",
                rule,
                rule.severity,
                what,
                Some(tr!("fit.in2", area = f2(area_in2))),
                Some(tr!("fit.in2", area = max)),
                &[v],
                true,
            ));
        }
    }
    let force = known(c.machine, "clamp");
    match force.and_then(|v| {
        v.max
            .filter(|_| v.unit.as_deref() == Some("t"))
            .map(|m| (v, m))
    }) {
        Some((v, max)) => {
            if need.1 > max {
                let what = tr!(
                    "fit.clamp.force",
                    material = c.material.name,
                    area = f2(area_in2),
                    need = f1(need.1),
                    machine = c.machine.name,
                    max = max
                );
                fit.findings.push(finding(
                    c,
                    "MOLD-CLAMP",
                    rule,
                    rule.severity,
                    what,
                    Some(tr!("fit.clamp.needed", lo = f1(need.0), hi = f1(need.1))),
                    Some(format!("{max} t")),
                    &[v, tpa],
                    true,
                ));
            }
        }
        None => {
            let how = force
                .and_then(|v| v.text.clone())
                .unwrap_or_else(|| t("fit.clamp.not_given").into());
            let what = tr!(
                "fit.clamp.unknown",
                machine = c.machine.name,
                how = how,
                material = c.material.name,
                area = f2(area_in2),
                lo = f1(need.0),
                hi = f1(need.1)
            );
            let mut values = vec![tpa];
            values.extend(force);
            fit.findings.push(finding(
                c,
                "MOLD-CLAMP",
                rule,
                Severity::Note,
                what,
                None,
                None,
                &values,
                false,
            ));
        }
    }
    Ok(())
}

fn sorted<const N: usize>(mut a: [f64; N]) -> [f64; N] {
    a.sort_by(f64::total_cmp);
    a
}

fn fits<const N: usize>(block: [f64; N], room: [f64; N]) -> bool {
    sorted(block).iter().zip(sorted(room)).all(|(b, r)| *b <= r)
}

/// MOLD-SIZE: the block against the machine's mold space. A plan and a stack (along the clamp)
/// are checked as such, the block may turn in the plan; three sizes with no axis named are
/// checked in any orientation.
pub(crate) fn size(c: &Ctx, block: [f64; 3], fit: &mut Fit) {
    let Some(rule) = c.rule("MOLD-SIZE") else {
        return;
    };
    let get = |k: &str| known(c.machine, k).and_then(|v| mm(v).map(|x| (v, x)));
    let boxed = |x: f64, y: f64, z: f64| tr!("fit.size.box", a = f1(x), b = f1(y), c = f1(z));
    let shown = boxed(block[0], block[1], block[2]);
    let mut found = Vec::new();
    let mut miss = |what: String, room: String, values: &[&Value], sev: Severity, sure: bool| {
        found.push(finding(
            c,
            "MOLD-SIZE",
            rule,
            sev,
            what,
            sure.then(|| shown.clone()),
            sure.then_some(room),
            values,
            sure,
        ));
    };
    let name = &c.machine.name;
    if let (Some((va, a)), Some((vb, b))) = (get("mold_plan_a"), get("mold_plan_b")) {
        if !fits([block[0], block[1]], [a, b]) {
            miss(
                tr!(
                    "fit.size.plan",
                    a = f1(block[0]),
                    b = f1(block[1]),
                    machine = name,
                    room_a = f1(a),
                    room_b = f1(b)
                ),
                tr!("fit.size.plan.limit", a = f1(a), b = f1(b)),
                &[va, vb],
                rule.severity,
                true,
            );
        }
        match get("mold_stack") {
            Some((vs, s)) if block[2] > s => miss(
                tr!(
                    "fit.size.stack",
                    height = f1(block[2]),
                    machine = name,
                    max = f1(s)
                ),
                tr!("fit.size.stack.limit", max = f1(s)),
                &[vs],
                rule.severity,
                true,
            ),
            Some(_) => {}
            None => fit.notes.push(tr!("fit.size.no_stack", machine = name)),
        }
    } else if let (Some((va, a)), Some((vb, b)), Some((vc, cc))) =
        (get("mold_box_a"), get("mold_box_b"), get("mold_box_c"))
    {
        if fits(block, [a, b, cc]) {
            fit.notes.push(tr!("fit.size.box_fits", machine = name));
        } else {
            miss(
                tr!(
                    "fit.size.no_box",
                    block = shown,
                    machine = name,
                    room = boxed(a, b, cc)
                ),
                boxed(a, b, cc),
                &[va, vb, vc],
                rule.severity,
                true,
            );
        }
    } else {
        miss(
            tr!("fit.size.unknown", machine = name, block = shown),
            String::new(),
            &[],
            Severity::Note,
            false,
        );
    }
    fit.findings.extend(found);
}
