//! Epoxy tooling (CamCraftLabs#236): the two-plate injection mold of `mold make` cast in an
//! epoxy (process `epoxy-tooling`), with the epoxy's limits as findings: its service temperature
//! against the plastic's mold and melt temperatures, the combined shrinkage (the plastic's plus
//! the epoxy's cure shrinkage, MOLD-SHRINK), the metal frame, and the shot life that no data
//! sheet gives (EPOXY-LIMITS, OPEN-EPOXY-LIFE).
//! Provenance: our own code; the numbers and their sources are in data/mold/ (Sika EC-415,
//! EC-433, EC-439 and EpoxAcast 655 data sheets; Rees and Catoen pp. 217, 219), from
//! docs/decisions/226-mold-research.md sections 2.3, 3 and 5.3.

use crate::catalog::{f0, f1, sentences, t, tr};
use crate::data::{Row, Table, Value, name_of, names_of};
use crate::fit::{Ctx, finding, known};
use findings::{Finding, Severity};

/// The process id of epoxy tooling in processes.json.
pub const PROCESS: &str = "epoxy-tooling";

/// The epoxy of the tool, with the two values the mold uses.
#[derive(Debug)]
pub struct Epoxy<'a> {
    pub id: String,
    pub row: &'a Row,
    pub service: &'a Value,
    pub service_c: f64,
    /// The cure shrinkage: `shrink`, or `shrink_filled` when the sheet gives only that.
    pub shrink: &'a Value,
    /// The middle of the cure shrinkage range, in per cent.
    pub shrink_pct: f64,
}

/// A range in C of a value given in C or F.
fn celsius(v: &Value) -> Option<(f64, f64)> {
    let to_c = |x: f64| match v.unit.as_deref() {
        Some("C") => Some(x),
        Some("F") => Some((x - 32.0) * 5.0 / 9.0),
        _ => None,
    };
    let lo = v.min.or(v.max)?;
    Some((to_c(lo)?, to_c(v.max.unwrap_or(lo))?))
}

/// For `mold make`: refuses a process that is not a two-plate mold, a material the process does
/// not take, and a mold material outside epoxy tooling; for epoxy tooling, the epoxy's id and
/// its cure shrinkage in per cent.
pub fn select(
    s: &crate::make::MakeSettings,
    material: &str,
    processes: &Table,
    materials: &Table,
) -> Result<Option<(String, f64)>, String> {
    if s.process != "injection" && s.process != PROCESS {
        return Err(tr!("epoxy.two_plate", process = s.process));
    }
    let process = processes
        .rows
        .get(&s.process)
        .ok_or_else(|| tr!("make.no_process", process = s.process))?;
    if !process.materials.iter().any(|m| m == material) {
        return Err(tr!(
            "make.takes",
            name = name_of(materials, material),
            process = &process.name,
            list = names_of(materials, &process.materials)
        ));
    }
    match (s.process.as_str(), &s.mold_material) {
        (PROCESS, asked) => {
            let e = choose(process, materials, asked.as_deref())?;
            Ok(Some((e.id, e.shrink_pct)))
        }
        (_, Some(_)) => Err(t("epoxy.not_epoxy").into()),
        (_, None) => Ok(None),
    }
}

/// The epoxy's findings and notes for the job's plastic, machine and block. `shrink` is the
/// plastic's shrinkage, the whole shrinkage of the cavity (both in per cent), and whether the
/// user gave it.
pub fn limits(
    t: &crate::fit::Tables,
    job: &crate::fit::Job,
    epoxy: &str,
    shrink: (Option<f64>, f64, bool),
) -> Result<(Vec<Finding>, Vec<String>), String> {
    fn row<'a>(table: &'a Table, id: &str) -> Result<&'a Row, String> {
        table
            .rows
            .get(id)
            .ok_or_else(|| tr!("epoxy.no_row", id = id))
    }
    let c = Ctx {
        t,
        job,
        process: row(&t.processes, &job.process)?,
        material: row(&t.materials, &job.material)?,
        machine: row(&t.machines, &job.machine)?,
    };
    let e = choose(c.process, &t.materials, Some(epoxy))?;
    let block = job.block_mm.unwrap_or_default();
    findings(&c, &e, shrink.0, shrink.1, shrink.2, block)
}

/// The epoxy asked for, or the first epoxy of the process row.
pub fn choose<'a>(
    process: &Row,
    materials: &'a Table,
    asked: Option<&str>,
) -> Result<Epoxy<'a>, String> {
    let id = match asked {
        Some(a) => a.trim().to_ascii_lowercase(),
        None => process
            .mold_materials
            .first()
            .cloned()
            .ok_or(t("epoxy.none"))?,
    };
    if !process.mold_materials.contains(&id) {
        return Err(tr!(
            "make.mold_takes",
            id = id,
            process = PROCESS,
            list = process.mold_materials.join(", ")
        ));
    }
    let row = materials
        .rows
        .get(&id)
        .filter(|r| r.kind == "epoxy")
        .ok_or_else(|| tr!("epoxy.no_epoxy", id = id))?;
    let service = known(row, "service").ok_or_else(|| tr!("epoxy.no_service", id = id))?;
    let service_c = service
        .max_celsius()
        .ok_or_else(|| tr!("epoxy.service_unit", id = id))?;
    let shrink = known(row, "shrink")
        .or_else(|| known(row, "shrink_filled"))
        .filter(|v| v.unit.as_deref() == Some("in/in"))
        .ok_or_else(|| tr!("epoxy.no_cure_shrink", id = id))?;
    let lo = shrink.min.or(shrink.max).unwrap_or(0.0);
    let hi = shrink.max.or(shrink.min).unwrap_or(0.0);
    Ok(Epoxy {
        id,
        row,
        service,
        service_c,
        shrink,
        shrink_pct: (lo + hi) / 2.0 * 100.0,
    })
}

/// The findings and notes of the epoxy's limits for one plastic (the material row of `c`).
/// `plastic_pct` is the plastic's shrinkage in % (None: no source gives it in %), `total_pct` what the cavity is scaled by, `given`
/// true when the user gave the shrinkage, and `block` the epoxy block in mm.
pub(crate) fn findings(
    c: &Ctx,
    e: &Epoxy,
    plastic_pct: Option<f64>,
    total_pct: f64,
    given: bool,
    block: [f64; 3],
) -> Result<(Vec<Finding>, Vec<String>), String> {
    let rule = c.rule("EPOXY-LIMITS").ok_or(t("epoxy.no_rule"))?;
    let (plastic, epoxy) = (&c.material.name, &e.row.name);
    let s = e.service_c;
    let mut out = Vec::new();
    let mut notes = Vec::new();
    let temp = |key: &str| -> Result<(&Value, (f64, f64)), String> {
        let v = known(c.material, key)
            .ok_or_else(|| tr!("epoxy.no_value", material = plastic, key = key))?;
        Ok((
            v,
            celsius(v).ok_or_else(|| tr!("epoxy.not_celsius", key = key))?,
        ))
    };

    // The mold temperature must stay below the epoxy's service temperature.
    let (mv, (mlo, mhi)) = temp("mold_temp")?;
    if s <= mhi {
        let (severity, id) = if s <= mlo {
            (Severity::WillFail, "epoxy.mold.softens.what")
        } else {
            (Severity::Costly, "epoxy.mold.what")
        };
        let what = tr!(
            id,
            epoxy = epoxy,
            service = f0(s),
            material = plastic,
            low = f0(mlo),
            high = f0(mhi)
        );
        out.push(finding(
            c,
            "EPOXY-LIMITS",
            rule,
            severity,
            what,
            Some(tr!("epoxy.mold.measure", low = f0(mlo), high = f0(mhi))),
            Some(tr!("epoxy.mold.limit", service = f0(s))),
            &[e.service, mv],
            true,
        ));
    }

    // The melt touches the cavity face. The sources say only that it should not be much above
    // the service temperature; no data sheet says how far or for how many shots.
    let (tv, (tlo, thi)) = temp("melt")?;
    if thi > s {
        let what = tr!(
            "epoxy.melt.what",
            material = plastic,
            low = f0(tlo),
            high = f0(thi),
            service = f0(s),
            epoxy = epoxy
        );
        out.push(finding(
            c,
            "EPOXY-LIMITS",
            rule,
            Severity::Costly,
            what,
            Some(tr!("epoxy.melt.measure", low = f0(tlo), high = f0(thi))),
            Some(tr!("epoxy.melt.limit", service = f0(s))),
            &[e.service, tv],
            false,
        ));
    }

    // Combined shrinkage: the plastic shrinks in the cavity, and the epoxy shrinks as it cures
    // on the master, so the master is made larger by both (MOLD-SHRINK: an epoxy tool adds its
    // own cure shrink).
    if let Some(shrink_rule) = c.rule("MOLD-SHRINK") {
        let percent = |x: f64| format!("{x:.3}");
        let sv = known(c.material, "shrink")
            .ok_or_else(|| tr!("epoxy.no_shrink", material = plastic))?;
        let what = if given {
            // No made-up 0 % when the plastic's shrinkage is not in % (or not given at all).
            let from = match plastic_pct {
                Some(p) => tr!(
                    "epoxy.scale.plastic",
                    material = plastic,
                    percent = percent(p)
                ),
                None => tr!("epoxy.scale.plastic.none", material = plastic),
            };
            tr!(
                "epoxy.scale.given.what",
                total = percent(total_pct),
                plastic = from,
                epoxy = epoxy,
                cure = percent(e.shrink_pct)
            )
        } else {
            let plastic_pct =
                plastic_pct.ok_or_else(|| tr!("epoxy.no_shrink_percent", material = plastic))?;
            tr!(
                "epoxy.scale.what",
                total = percent(total_pct),
                material = plastic,
                percent = percent(plastic_pct),
                epoxy = epoxy,
                cure = percent(e.shrink_pct)
            )
        };
        out.push(finding(
            c,
            "MOLD-SHRINK",
            shrink_rule,
            Severity::Note,
            what,
            Some(tr!("epoxy.scale.measure", percent = percent(total_pct))),
            None,
            &[sv, e.shrink],
            true,
        ));
    }

    // The frame: the epoxy is cast in, or set in, a metal frame. No source gives the frame's
    // wall, so the tool does not size it. The rule's own sources give the frame (Formlabs).
    let what = tr!(
        "epoxy.frame.what",
        x = f1(block[0]),
        y = f1(block[1]),
        z = f1(block[2])
    );
    out.push(finding(
        c,
        "EPOXY-LIMITS",
        rule,
        Severity::Costly,
        what,
        None,
        None,
        &[],
        false,
    ));

    // The life: none from a data sheet; the makers' figure is a note.
    let life = known(c.process, "life_maker");
    let makers = life.and_then(|v| v.max);
    let what = sentences(&[
        t("epoxy.life.what").into(),
        makers.map_or(String::new(), |n| tr!("epoxy.life.makers", n = f0(n))),
    ]);
    let mut values = Vec::new();
    values.extend(life);
    out.push(finding(
        c,
        "EPOXY-LIMITS",
        rule,
        Severity::Note,
        what,
        None,
        None,
        &values,
        false,
    ));

    for key in ["service_intermittent", "service_ht"] {
        if let Some(v) = known(e.row, key)
            && let Some(max) = v.max_celsius()
        {
            let (max, source) = (f0(max), c.cite(v));
            notes.push(match v.text.as_deref() {
                Some(when) => tr!(
                    "epoxy.rated.when",
                    epoxy = epoxy,
                    max = max,
                    when = when,
                    source = source
                ),
                None => tr!("epoxy.rated", epoxy = epoxy, max = max, source = source),
            });
        }
    }
    for key in ["post_cure", "ramp", "demold"] {
        if let Some(v) = known(e.row, key) {
            let num = v.max.map_or(String::new(), |x| {
                format!(" {x} {}", v.unit.as_deref().unwrap_or(""))
            });
            let more = v
                .text
                .as_deref()
                .map_or(String::new(), |x| format!(": {x}"));
            notes.push(tr!(
                "epoxy.cure",
                epoxy = epoxy,
                step = format!("{key}{num}{more}"),
                source = c.cite(v)
            ));
        }
    }
    Ok((out, notes))
}

#[cfg(test)]
#[path = "epoxy_tests.rs"]
mod tests;
