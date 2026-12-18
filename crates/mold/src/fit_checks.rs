//! The four rules of the machine fit (CamCraftLabs#233): MOLD-SHOT, MOLD-CLAMP, MOLD-FLOW and
//! MOLD-SIZE, each against the machine, material and process rows of data/mold/.
//! Provenance: our own code; the limits and their sources are in the data.

use crate::data::Value;
use crate::fit::{Ctx, Fit, MM_PER_IN, finding, known, mm, mm3};
use crate::mesh::Tri;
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
        .ok_or("mold fit: no shot fraction from a source in processes.json")?;
    let (lo, hi) = range(frac).ok_or("mold fit: the shot fraction has no number")?;
    let Some(cap) = known(c.machine, "shot") else {
        fit.notes.push(format!(
            "MOLD-SHOT: the {} has no shot size from a source",
            c.machine.name
        ));
        return Ok(());
    };
    let shot_cm3 = fit.shot_mm3 / 1000.0;
    let Some(cap_mm3) = mm3(cap) else {
        let size = format!(
            "{} {}",
            cap.max.or(cap.min).unwrap_or(0.0),
            cap.unit.as_deref().unwrap_or("")
        );
        let what = format!(
            "The {} gives its shot as a mass ({size}{}); materials.json has no density for {}, so the shot of {shot_cm3:.2} cm3 is not compared with it",
            c.machine.name,
            cap.text
                .as_deref()
                .map_or(String::new(), |t| format!(", {t}")),
            c.material.name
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
    if share < lo || share > hi {
        let side = if share < lo { "below" } else { "above" };
        let what = format!(
            "The shot of {shot_cm3:.2} cm3 is {share:.1} % of the {}'s {:.2} cm3, {side} the {lo}-{hi} % range",
            c.machine.name,
            cap_mm3 / 1000.0
        );
        fit.findings.push(finding(
            c,
            "MOLD-SHOT",
            rule,
            rule.severity,
            what,
            Some(format!("{share:.1} % of the shot capacity")),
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
        .ok_or_else(|| format!("mold fit: {} has no clamp in t/in2", c.material.name))?;
    let (lo, hi) = range(tpa).ok_or("mold fit: the clamp tonnage has no number")?;
    let area_in2 = fit.projected_mm2 / MM_PER_IN.powi(2);
    let need = (area_in2 * lo, area_in2 * hi);
    fit.clamp_needed_t = Some(need);
    for key in ["parting_area", "projected_area"] {
        if let Some(v) = known(c.machine, key).filter(|v| v.unit.as_deref() == Some("in2"))
            && let Some(max) = v.max
            && area_in2 > max
        {
            let what = format!(
                "The projected area of {area_in2:.2} in2 is above the {}'s {max} in2",
                c.machine.name
            );
            fit.findings.push(finding(
                c,
                "MOLD-CLAMP",
                rule,
                rule.severity,
                what,
                Some(format!("{area_in2:.2} in2")),
                Some(format!("{max} in2")),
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
                let what = format!(
                    "{} on {area_in2:.2} in2 needs up to {:.1} t of clamp; the {} gives {max} t",
                    c.material.name, need.1, c.machine.name
                );
                fit.findings.push(finding(
                    c,
                    "MOLD-CLAMP",
                    rule,
                    rule.severity,
                    what,
                    Some(format!("{:.1}-{:.1} t needed", need.0, need.1)),
                    Some(format!("{max} t")),
                    &[v, tpa],
                    true,
                ));
            }
        }
        None => {
            let how = force
                .and_then(|v| v.text.clone())
                .unwrap_or_else(|| "not given".into());
            let what = format!(
                "No source gives the clamp force of the {} ({how}); {} on {area_in2:.2} in2 needs {:.1}-{:.1} t, so check that the clamp holds it",
                c.machine.name, c.material.name, need.0, need.1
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

/// MOLD-FLOW: the straight line from the gate to the farthest point of the part is the shortest
/// path the melt can take, so a ratio above the material's production limit at 1 mm wall (Rees
/// and Catoen) is too long on any machine. Below it, no source gives the ratio for a hand or air
/// machine (OPEN-FLOW-HAND): the finding is a note and a fill test decides.
pub(crate) fn flow(c: &Ctx, tris: &[Tri], fit: &mut Fit) -> Result<(), String> {
    let Some(rule) = c.rule("MOLD-FLOW") else {
        return Ok(());
    };
    let Some(f) = c.job.flow else {
        fit.notes
            .push("MOLD-FLOW: not run, no gate and wall given".into());
        return Ok(());
    };
    if !(f.wall_mm.is_finite() && f.wall_mm > 0.0) {
        return Err("mold fit: the wall is a number above zero".into());
    }
    let len = tris
        .iter()
        .flatten()
        .map(|p| {
            let d = [p[0] - f.gate[0], p[1] - f.gate[1], p[2] - f.gate[2]];
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        })
        .fold(0.0, f64::max);
    let ratio = len / f.wall_mm;
    fit.flow_ratio = Some(ratio);
    let Some(lim_v) = known(c.material, "flow_ratio") else {
        fit.notes.push(format!(
            "MOLD-FLOW: {} has no flow ratio from a source",
            c.material.name
        ));
        return Ok(());
    };
    let Some(lim) = lim_v.max.or(lim_v.min) else {
        fit.notes.push(format!(
            "MOLD-FLOW: the flow ratio of {} is a text with no number, so the path is not compared",
            c.material.name
        ));
        return Ok(());
    };
    let path = format!(
        "The flow path is at least {len:.1} mm (straight from the gate) on a {} mm wall, {ratio:.0}:1",
        f.wall_mm
    );
    let open = rule.open.join(", ");
    let (severity, what, sure) = if ratio > lim {
        (
            rule.severity,
            format!(
                "{path}, above the {lim}:1 that {} reaches at production pressure (ratio at 1 mm wall)",
                c.material.name
            ),
            true,
        )
    } else {
        (
            Severity::Note,
            format!(
                "{path}, within the production limit of {lim}:1; no source gives the ratio for the {} ({open}), so a fill test decides",
                c.machine.name
            ),
            false,
        )
    };
    fit.findings.push(finding(
        c,
        "MOLD-FLOW",
        rule,
        severity,
        what,
        Some(format!("{ratio:.0}:1")),
        Some(format!("{lim}:1")),
        &[lim_v],
        sure,
    ));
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
    let shown = format!("{:.1} x {:.1} x {:.1} mm", block[0], block[1], block[2]);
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
                format!(
                    "The block's plan of {:.1} x {:.1} mm does not fit the {name}'s {a:.1} x {b:.1} mm",
                    block[0], block[1]
                ),
                format!("{a:.1} x {b:.1} mm plan"),
                &[va, vb],
                rule.severity,
                true,
            );
        }
        match get("mold_stack") {
            Some((vs, s)) if block[2] > s => miss(
                format!("The block is {:.1} mm along the pull; the {name} takes {s:.1} mm", block[2]),
                format!("{s:.1} mm stack"),
                &[vs],
                rule.severity,
                true,
            ),
            Some(_) => {}
            None => fit.notes.push(format!(
                "MOLD-SIZE: no source gives the {name}'s height along the pull; only the plan is checked"
            )),
        }
    } else if let (Some((va, a)), Some((vb, b)), Some((vc, cc))) =
        (get("mold_box_a"), get("mold_box_b"), get("mold_box_c"))
    {
        if fits(block, [a, b, cc]) {
            fit.notes.push(format!(
                "MOLD-SIZE: the source does not say which of the {name}'s sizes lies along the pull; the block fits in at least one orientation"
            ));
        } else {
            miss(
                format!(
                    "The block of {shown} does not fit the {name}'s {a:.1} x {b:.1} x {cc:.1} mm in any orientation"
                ),
                format!("{a:.1} x {b:.1} x {cc:.1} mm"),
                &[va, vb, vc],
                rule.severity,
                true,
            );
        }
    } else {
        miss(
            format!(
                "No source gives the {name}'s mold size as numbers; check the block of {shown} by hand"
            ),
            String::new(),
            &[],
            Severity::Note,
            false,
        );
    }
    fit.findings.extend(found);
}
