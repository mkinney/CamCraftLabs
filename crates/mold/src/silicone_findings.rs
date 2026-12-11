//! The findings and notes of a silicone mold (CamCraftLabs#236): RESIN-BOX (the wall, spout,
//! vents and keys as made), RESIN-DEGAS, RESIN-INHIBIT, the shrinkage (MOLD-SHRINK or
//! CAST-SHRINK) and for a metal CAST-DRY, each where the process row lists the rule.
//! Provenance: our own code; the rule texts and numbers are in data/mold/.

use crate::data::Row;
use crate::fit::{Tables, cite, known};
use crate::silicone::{
    GATE_MM, KEY_WALL_SHARE, SPOUT_MM, SiliconePlan, VENT_MM, VENT_SINK_MM, note,
};
use findings::Report;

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
    let detail = format!("{} in {}", mat.name, sil.name);
    let applies = |id: &str| process.rules.iter().any(|r| r == id);
    let mut out = Vec::new();
    let mut notes = Vec::new();
    let mut add = |id: &str, what: String, values: &[&crate::data::Value]| {
        if applies(id)
            && let Some(f) = note(rules, file, id, what, values, &detail)
        {
            out.push(f);
        }
    };

    let vents = plan
        .cuts
        .iter()
        .filter(|c| c.piece.starts_with("Vent"))
        .count();
    let wall = known(process, "mold_wall");
    // The gate is on the parting plane; that is the cavity's low point only when the plane is
    // at the part's lowest point (the default).
    let above = plan.parting - (plan.block_min[2] + plan.wall_mm);
    let gate = if above > 1e-3 {
        format!("the gate is {above:.1} mm above the lowest point of the cavity")
    } else {
        "the fill starts at the low point of the cavity".to_string()
    };
    add(
        "RESIN-BOX",
        format!(
            "Silicone {:.1} mm round the part on every side, above and below; split at the parting plane (Z {:.3}). The pour spout in the -X wall runs down to a gate at the parting plane, so {gate}; {vents} vent(s) rise from the high points of the cavity to the top; {} keys on the lower half's parting face, at three corners, so the halves close one way only",
            plan.wall_mm,
            plan.parting,
            plan.keys.len()
        ),
        &wall.into_iter().collect::<Vec<_>>(),
    );
    let degas: Vec<_> = ["degas", "pressure_cure"]
        .iter()
        .filter_map(|k| known(process, k))
        .collect();
    add(
        "RESIN-DEGAS",
        format!(
            "Degas the {} before the pour{}",
            sil.name,
            if mat.kind == "resin" {
                ", and cure the resin under pressure"
            } else {
                ""
            }
        ),
        &degas,
    );
    let work = known(sil, "work_temp");
    add(
        "RESIN-INHIBIT",
        format!(
            "Keep the master, the box and the clay free of what stops {} from curing, and work warm and dry",
            sil.name
        ),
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
        format!(
            "The cavity is scaled by the {:.3} % given, about the middle of the part's footprint on the parting plane. The master is the part scaled by this (--part-out)",
            plan.shrink_pct
        )
    } else {
        format!(
            "The cavity is scaled by {:.3} %: the shrinkage of {} plus that of {} (the middle of each range), about the middle of the part's footprint on the parting plane. The master is the part scaled by this (--part-out)",
            plan.shrink_pct, mat.name, sil.name
        )
    };
    add("MOLD-SHRINK", what.clone(), &shrink);
    add("CAST-SHRINK", what, &shrink);
    if let Some(gap) = plan.pour_gap_c {
        let post = known(sil, "post_cure");
        add(
            "CAST-DRY",
            format!(
                "Post-cure {} to drive out moisture, and dry the mold and the tools, before the metal is poured",
                sil.name
            ),
            &post.into_iter().collect::<Vec<_>>(),
        );
        notes.push(format!(
            "The pour of {} is {gap:.1} C below the rating of {}. No source gives a safe margin between them (OPEN-PEWTER-MARGIN): the tool adds none",
            mat.name, sil.name
        ));
    }
    // A rating that is not in C or F gives no note, rather than a made-up 0 C.
    if let Some(v) = known(sil, "service")
        && let Some(c) = v.max_celsius()
    {
        notes.push(format!(
            "{} is rated to {c:.0} C ({})",
            sil.name,
            cite(rules, v)
        ));
    }
    notes.push(format!(
        "Our own sizes, which no source gives: pour spout {SPOUT_MM} mm, gate {GATE_MM} mm, vents {VENT_MM} mm (a vent at a peak or dome starts {VENT_SINK_MM} mm below its top, so that it meets the cavity), keys of {:.0} % of the wall in radius. Change them by hand if the casting needs it",
        KEY_WALL_SHARE * 100.0
    ));
    Ok((Report::new(out), notes))
}
