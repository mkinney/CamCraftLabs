//! The findings and notes of a silicone mold (CamCraftLabs#236): RESIN-BOX (the wall, spout,
//! vents and keys as made), RESIN-DEGAS, RESIN-INHIBIT, the shrinkage (MOLD-SHRINK or
//! CAST-SHRINK) and for a metal CAST-DRY, each where the process row lists the rule.
//! Provenance: our own code; the rule texts and numbers are in data/mold/.

use crate::catalog::{f0, f1, tr};
use crate::data::{Row, Value};
use crate::fit::{Tables, cite, known, sourced};
use crate::rules::Rules;
use crate::silicone::{GATE_MM, KEY_WALL_SHARE, SPOUT_MM, SiliconePlan, VENT_MM, VENT_SINK_MM};
use findings::{Finding, Location, Report, Severity};

/// One finding of a rule of the table, located in the part's file.
pub(crate) fn note(
    rules: &Rules,
    file: &str,
    id: &str,
    what: String,
    values: &[&Value],
    detail: &str,
) -> Option<Finding> {
    let rule = rules.rules.get(id)?;
    let mut f = sourced(rules, id, rule, Severity::Note, what, values, true);
    f.location = Location {
        file: Some(file.into()),
        detail: Some(detail.into()),
        ..Location::default()
    };
    Some(f)
}

pub(crate) fn findings(
    file: &str,
    plan: &SiliconePlan,
    t: &Tables,
    process: &Row,
    mat: &Row,
    sil: &Row,
    given: bool,
) -> Result<(Report, Vec<String>), String> {
    let rules = &t.rules;
    let detail = tr!("silicone.place", material = mat.name, silicone = sil.name);
    let applies = |id: &str| process.rules.iter().any(|r| r == id);
    let mut out = Vec::new();
    let mut notes = Vec::new();
    let mut add = |id: &str, what: String, values: &[&Value]| {
        if applies(id)
            && let Some(f) = note(rules, file, id, what, values, &detail)
        {
            out.push(f);
        }
    };

    let f3 = |x: f64| format!("{x:.3}");
    let wall = known(process, "mold_wall");
    // The gate is on the parting plane; that is the cavity's low point only when the plane is
    // at the part's lowest point (the default).
    let above = plan.parting - (plan.block_min[2] + plan.wall_mm);
    let gate = if above > 1e-3 {
        tr!("silicone.box.gate_above", d = f1(above))
    } else {
        tr!("silicone.box.gate_low")
    };
    let box_what = if plan.open_mold {
        tr!(
            "silicone.open.what",
            wall = f1(plan.wall_mm),
            z = f1(plan.parting)
        )
    } else {
        tr!(
            "silicone.box.what",
            wall = f1(plan.wall_mm),
            z = f3(plan.parting),
            gate = gate,
            vents = plan.vents(),
            keys = plan.keys.len()
        )
    };
    add("RESIN-BOX", box_what, &wall.into_iter().collect::<Vec<_>>());
    let degas: Vec<_> = ["degas", "pressure_cure"]
        .iter()
        .filter_map(|k| known(process, k))
        .collect();
    add(
        "RESIN-DEGAS",
        tr!(
            if mat.kind == "resin" {
                "silicone.degas.resin.what"
            } else {
                "silicone.degas.metal.what"
            },
            silicone = sil.name
        ),
        &degas,
    );
    let work = known(sil, "work_temp");
    add(
        "RESIN-INHIBIT",
        tr!("silicone.inhibit.what", silicone = sil.name),
        &work
            .into_iter()
            .chain(known(mat, "humidity"))
            .collect::<Vec<_>>(),
    );
    let shrink: Vec<_> = [known(mat, "shrink"), known(sil, "shrink")]
        .into_iter()
        .flatten()
        .collect();
    let what = if given {
        tr!("silicone.scale.given.what", percent = f3(plan.shrink_pct))
    } else {
        tr!(
            "silicone.scale.what",
            percent = f3(plan.shrink_pct),
            material = mat.name,
            silicone = sil.name
        )
    };
    add("MOLD-SHRINK", what.clone(), &shrink);
    add("CAST-SHRINK", what, &shrink);
    if let Some(gap) = plan.pour_gap_c {
        let post = known(sil, "post_cure");
        add(
            "CAST-DRY",
            tr!("silicone.dry.what", silicone = sil.name),
            &post.into_iter().collect::<Vec<_>>(),
        );
        notes.push(tr!(
            "silicone.margin",
            material = mat.name,
            gap = f1(gap),
            silicone = sil.name
        ));
    }
    // A rating that is not in C or F gives no note, rather than a made-up 0 C.
    if let Some(v) = known(sil, "service")
        && let Some(c) = v.max_celsius()
    {
        notes.push(tr!(
            "silicone.rated",
            silicone = sil.name,
            c = f0(c),
            source = cite(rules, v)
        ));
    }
    if !plan.open_mold {
        notes.push(tr!(
            "silicone.sizes",
            spout = SPOUT_MM,
            gate = GATE_MM,
            vent = VENT_MM,
            sink = VENT_SINK_MM,
            key = f0(KEY_WALL_SHARE * 100.0)
        ));
    }
    Ok((Report::new(out), notes))
}
