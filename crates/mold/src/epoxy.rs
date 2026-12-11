//! Epoxy tooling (CamCraftLabs#236): the two-plate injection mold of `mold make` cast in an
//! epoxy (process `epoxy-tooling`), with the epoxy's limits as findings: its service temperature
//! against the plastic's mold and melt temperatures, the combined shrinkage (the plastic's plus
//! the epoxy's cure shrinkage, MOLD-SHRINK), the metal frame, and the shot life that no data
//! sheet gives (EPOXY-LIMITS, OPEN-EPOXY-LIFE).
//! Provenance: our own code; the numbers and their sources are in data/mold/ (Sika EC-415,
//! EC-433, EC-439 and EpoxAcast 655 data sheets; Rees and Catoen pp. 217, 219), from
//! docs/decisions/226-mold-research.md sections 2.3, 3 and 5.3.

use crate::data::{Row, Table, Value};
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
        return Err(format!(
            "mold make: process '{}' is not a two-plate mold (injection or epoxy-tooling)",
            s.process
        ));
    }
    let process = processes
        .rows
        .get(&s.process)
        .ok_or(format!("mold make: no process {}", s.process))?;
    if !process.materials.iter().any(|m| m == material) {
        return Err(format!(
            "mold make: {} takes {}, not {material}",
            s.process,
            process.materials.join(", ")
        ));
    }
    match (s.process.as_str(), &s.mold_material) {
        (PROCESS, asked) => {
            let e = choose(process, materials, asked.as_deref())?;
            Ok(Some((e.id, e.shrink_pct)))
        }
        (_, Some(_)) => {
            Err("mold make: --mold-material is for epoxy-tooling and the silicone processes".into())
        }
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
        table.rows.get(id).ok_or(format!("mold make: no row {id}"))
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
    let list = process.mold_materials.join(", ");
    let id = match asked {
        Some(a) => a.trim().to_ascii_lowercase(),
        None => process
            .mold_materials
            .first()
            .cloned()
            .ok_or("mold make: processes.json gives epoxy-tooling no epoxy")?,
    };
    if !process.mold_materials.contains(&id) {
        return Err(format!(
            "mold make: --mold-material {id}: epoxy-tooling takes {list}"
        ));
    }
    let row = materials
        .rows
        .get(&id)
        .filter(|r| r.kind == "epoxy")
        .ok_or(format!("mold make: materials.json has no epoxy {id}"))?;
    let service = known(row, "service").ok_or(format!(
        "mold make: materials.json gives {id} no service temperature from a source"
    ))?;
    let service_c = service.max_celsius().ok_or(format!(
        "mold make: the service temperature of {id} is not in C or F"
    ))?;
    let shrink = known(row, "shrink")
        .or_else(|| known(row, "shrink_filled"))
        .filter(|v| v.unit.as_deref() == Some("in/in"))
        .ok_or(format!(
            "mold make: materials.json gives {id} no cure shrinkage in in/in"
        ))?;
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
    let rule = c
        .rule("EPOXY-LIMITS")
        .ok_or("mold make: EPOXY-LIMITS does not apply to the process")?;
    let (plastic, epoxy) = (&c.material.name, &e.row.name);
    let s = e.service_c;
    let mut out = Vec::new();
    let mut notes = Vec::new();
    let temp = |key: &str| -> Result<(&Value, (f64, f64)), String> {
        let v = known(c.material, key).ok_or(format!(
            "mold make: materials.json gives {plastic} no {key} from a source"
        ))?;
        Ok((
            v,
            celsius(v).ok_or(format!("mold make: {key} is not in C"))?,
        ))
    };

    // The mold temperature must stay below the epoxy's service temperature.
    let (mv, (mlo, mhi)) = temp("mold_temp")?;
    if s <= mhi {
        let (severity, what) = if s <= mlo {
            (
                Severity::WillFail,
                format!(
                    "{epoxy} is rated to {s:.0} C, at or below even the coolest mold temperature of {plastic} ({mlo:.0}-{mhi:.0} C): the cavity softens. Choose an epoxy rated above {mhi:.0} C"
                ),
            )
        } else {
            (
                Severity::Costly,
                format!(
                    "{epoxy} is rated to {s:.0} C, inside the mold temperature range of {plastic} ({mlo:.0}-{mhi:.0} C): run the mold below {s:.0} C, or choose an epoxy rated above {mhi:.0} C"
                ),
            )
        };
        out.push(finding(
            c,
            "EPOXY-LIMITS",
            rule,
            severity,
            what,
            Some(format!("mold temperature {mlo:.0}-{mhi:.0} C")),
            Some(format!("below {s:.0} C (service temperature)")),
            &[e.service, mv],
            true,
        ));
    }

    // The melt touches the cavity face. The sources say only that it should not be much above
    // the service temperature; no data sheet says how far or for how many shots.
    let (tv, (tlo, thi)) = temp("melt")?;
    if thi > s {
        let what = format!(
            "The melt of {plastic} ({tlo:.0}-{thi:.0} C) is above the {s:.0} C that {epoxy} is rated to, at the cavity face. No data sheet gives how far above its service temperature cast epoxy holds, or for how many shots (OPEN-EPOXY-LIFE): melt at the low end, and try the tool"
        );
        out.push(finding(
            c,
            "EPOXY-LIMITS",
            rule,
            Severity::Costly,
            what,
            Some(format!("melt {tlo:.0}-{thi:.0} C")),
            Some(format!("service temperature {s:.0} C")),
            &[e.service, tv],
            false,
        ));
    }

    // Combined shrinkage: the plastic shrinks in the cavity, and the epoxy shrinks as it cures
    // on the master, so the master is made larger by both (MOLD-SHRINK: an epoxy tool adds its
    // own cure shrink).
    if let Some(shrink_rule) = c.rule("MOLD-SHRINK") {
        let sv = known(c.material, "shrink").ok_or(format!(
            "mold make: materials.json gives {plastic} no shrinkage"
        ))?;
        let what = if given {
            // No made-up 0 % when the plastic's shrinkage is not in % (or not given at all).
            let src = plastic_pct.map_or(format!("no shrinkage in % for {plastic}"), |p| {
                format!("{plastic} {p:.3} %")
            });
            format!(
                "The cavity is scaled by the {total_pct:.3} % given; the sources give {src} plus the cure shrinkage of {epoxy}, {:.3} %",
                e.shrink_pct
            )
        } else {
            let plastic_pct = plastic_pct.ok_or(format!(
                "mold make: materials.json gives {plastic} no shrinkage in %"
            ))?;
            format!(
                "The cavity is scaled by {total_pct:.3} %: {plastic} {plastic_pct:.3} % (the middle of its range) plus the cure shrinkage of {epoxy}, {:.3} %. The master that the epoxy is cast on is the part scaled by this (--part-out)",
                e.shrink_pct
            )
        };
        out.push(finding(
            c,
            "MOLD-SHRINK",
            shrink_rule,
            Severity::Note,
            what,
            Some(format!("{total_pct:.3} %")),
            None,
            &[sv, e.shrink],
            true,
        ));
    }

    // The frame: the epoxy is cast in, or set in, a metal frame. No source gives the frame's
    // wall, so the tool does not size it. The rule's own sources give the frame (Formlabs).
    let what = format!(
        "Frame the {:.1} x {:.1} x {:.1} mm epoxy block in a metal frame. No source here gives the frame's wall, so the tool does not size it: the machine fit (MOLD-SIZE) checked the epoxy block alone, and the frame adds to it",
        block[0], block[1], block[2]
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
    let what = format!(
        "No data sheet gives an injection pressure limit or a life in shots for cast epoxy (OPEN-EPOXY-LIFE, open for the owner).{}",
        life.and_then(|v| v.max).map_or(String::new(), |n| format!(
            " The machine makers give epoxy cavities {n:.0} parts or less"
        ))
    );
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
            && let Some(t) = v.max_celsius()
        {
            notes.push(format!(
                "EPOXY-LIMITS: {epoxy} is also rated {t:.0} C{} ({})",
                v.text
                    .as_deref()
                    .map_or(String::new(), |x| format!(", {x}")),
                c.cite(v)
            ));
        }
    }
    for key in ["post_cure", "ramp", "demold"] {
        if let Some(v) = known(e.row, key) {
            let num = v.max.map_or(String::new(), |x| {
                format!(" {x} {}", v.unit.as_deref().unwrap_or(""))
            });
            notes.push(format!(
                "EPOXY-LIMITS: {} {key}{num}{} ({})",
                e.row.name,
                v.text
                    .as_deref()
                    .map_or(String::new(), |x| format!(": {x}")),
                c.cite(v)
            ));
        }
    }
    Ok((out, notes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::parse_table;
    use crate::fit::{Feed, Job, Tables};

    /// The findings for PP in EpoxAcast 655 with its service temperature set to `service` C.
    fn limits(service: f64) -> Vec<Finding> {
        let mut mats: serde_json::Value =
            serde_json::from_str(crate::MATERIALS_JSON).expect("json");
        mats["rows"]["epoxacast655"]["values"]["service"]["max"] = service.into();
        let t = Tables {
            materials: parse_table("m", &mats.to_string()).expect("table"),
            ..Tables::shipped().expect("tables")
        };
        let job = Job {
            process: PROCESS.into(),
            material: "pp".into(),
            machine: "morgan-g100t".into(),
            pull: [0.0, 0.0, 1.0],
            cavities: 1,
            feed: Feed::default(),
            block_mm: None,
            flow: None,
        };
        let c = Ctx {
            t: &t,
            job: &job,
            process: &t.processes.rows[PROCESS],
            material: &t.materials.rows["pp"],
            machine: &t.machines.rows["morgan-g100t"],
        };
        let e = choose(c.process, &t.materials, Some("epoxacast655")).expect("epoxy");
        findings(&c, &e, Some(1.75), 1.81, false, [1.0; 3])
            .expect("findings")
            .0
    }

    fn mold_temp(f: &[Finding]) -> Vec<Severity> {
        f.iter()
            .filter(|x| x.what.contains("mold temperature"))
            .map(|x| x.severity)
            .collect()
    }

    #[test]
    fn an_epoxy_rated_at_or_below_the_coolest_mold_temperature_will_fail() {
        // PP's mold runs at 15-65 C (Rees and Catoen pp. 217, 219).
        assert_eq!(mold_temp(&limits(15.0)), vec![Severity::WillFail]);
        assert_eq!(mold_temp(&limits(40.0)), vec![Severity::Costly]);
        assert_eq!(mold_temp(&limits(65.0)), vec![Severity::Costly]);
        assert!(mold_temp(&limits(66.0)).is_empty());
        // Rated above the melt's top (275 C): no melt finding either.
        assert!(!limits(280.0).iter().any(|x| x.what.contains("The melt")));
    }
}
