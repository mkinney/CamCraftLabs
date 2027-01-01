//! The **Make mold** action (CamCraftLabs#576): the mold of `mold make` for the open design, with
//! the panel's settings (process, material, machine, pull, parting plane). The plan is the one the
//! CLI makes: both call `mold::make::make`, and the commands are those of the CLI's script
//! (`mold::make_script::script`). The panel shows the part check with the mold's findings after it
//! (shot, clamp, flow and size, or the casting feed checks); a mold that does not fit the machine
//! is refused with the reason, and nothing is changed.
//! Provenance: our own code on the mold crate's `make` (docs/decisions/234-mold-make.md,
//! docs/decisions/576-make-mold-action.md).

use crate::kept::Kept;
use crate::steps::make::{Checked, steps};
use crate::steps::whys;
use crate::text::{label, t, tf};
use crate::{options, report};
use findings::{Finding, Report, Severity};
use machinability::brep::Brep;
use machinability_plugin::Memory;
use mold::make::{Made, MakeSettings, Plan, make_of};
use mold::make_gate::GateKind;
use mold::make_runner_shape::Runner;
use plugin_panel::lines::TabLine;
use serde_json::{Value, json};

/// The rules of the machine fit (`mold::fit`): a finding of these that will fail refuses the mold.
pub const FIT_RULES: [&str; 4] = ["MOLD-SHOT", "MOLD-CLAMP", "MOLD-FLOW", "MOLD-SIZE"];

/// The settings of `mold make` from the panel's: the check's settings, the machine (needed for
/// an injection mold; a casting mold takes none), the gate type (none: the edge gate,
/// CamCraftLabs#577; an unknown name is refused) and the part's body name in SolidCraft.
pub fn settings(
    check: &mold::Settings,
    machine: Option<&str>,
    gate: Option<&str>,
    part_body: &str,
) -> Result<MakeSettings, String> {
    // Rotational molding has no mold of `mold make` (CamCraftLabs#618).
    mold::rotational::refuse_make(&check.process)?;
    // Molded rubber has no mold of `mold make` (CamCraftLabs#619).
    mold::rubber::refuse_make(&check.process)?;
    // The block of a silicone mold is `mold make` of the command line (CamCraftLabs#236).
    mold::silicone_check::refuse_make(&check.process)?;
    let gate = match gate {
        Some(g) => GateKind::parse(g).map_err(|e| tf("error.gate", &[("reason", &e)]))?,
        None => GateKind::default(),
    };
    let machine = match (mold::cast::is_casting(&check.process), machine) {
        (true, _) => String::new(),
        (false, Some(m)) => m.to_string(),
        (false, None) => {
            return Err(t("error.machine").into());
        }
    };
    Ok(MakeSettings {
        cavities: 1,
        check: check.clone(),
        process: check.process.clone(),
        mold_material: None,
        machine,
        crucible: None,
        crucible_cm3: None,
        add_draft: false,
        shrink_pct: None,
        part_body: part_body.to_string(),
        // The panel has no gate-place or cosmetic setting yet: the place is chosen from the part.
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate,
        open_mold: false,
    })
}

/// The first fit finding that will fail (or is unsafe), or none.
fn misfit(report: &Report) -> Option<&Finding> {
    report.findings.iter().find(|f| {
        FIT_RULES.contains(&f.rule_id.as_str())
            && matches!(f.severity, Severity::Unsafe | Severity::WillFail)
    })
}

/// Why the mold is refused: its [`misfit`], or none.
pub fn refusal(report: &Report) -> Option<String> {
    misfit(report).map(|f| tf("make.refused", &[("rule", &f.rule_id), ("what", &f.what)]))
}

/// The line of the tab Make mold when a press would make no mold of the part `body` that `check` just
/// checked with `s` (CamCraftLabs#1546): the plan is the one of the press. A mold that does not go with its
/// machine has a short line, and the whole reason under it.
pub fn refused_before(
    (body, brep, check): (&str, &Brep, &mold::Check),
    s: &mold::Settings,
    marks: &[Value],
    values: &Value,
) -> Option<TabLine> {
    let (machine, gate) = (options::machine(values), options::gate(values));
    let made = crate::hinge::with_marks(s, brep, marks)
        .and_then(|s| settings(&s, machine, gate, body))
        .and_then(|s| make_of(body, brep, &s, &Runner::default(), Some(check.clone())));
    let made = match made {
        Ok(made) => made,
        Err(why) => {
            let button = label("button.make-mold");
            return Some(TabLine::heading(mold::catalog::without_command(
                &why, button,
            )));
        }
    };
    let report = &made.report;
    let short = whys::short(&misfit(report)?.rule_id, "", made.shot_under);
    let line = tf("mold.misfit", &[("why", &short)]);
    Some(TabLine::new(line, refusal(report)?))
}

/// The SolidCraft commands of the plan, in order: the CLI's script without the offered draft
/// (the panel's **Fix draft** adds that).
pub fn commands(plan: &Plan) -> Vec<(String, Value)> {
    let script = mold::make_script::script(plan, None);
    script["commands"]
        .as_array()
        .map(|steps| {
            steps
                .iter()
                .filter_map(|s| Some((s["command"].as_str()?.to_string(), s["params"].clone())))
                .collect()
        })
        .unwrap_or_default()
}

/// A planned mold: the plan, why it is refused (if it is), the commands that make it, the reply
/// and the panel's cells.
pub struct Planned {
    pub made: Made,
    pub refusal: Option<String>,
    pub commands: Vec<(String, Value)>,
    pub reply: Value,
    pub panel: Kept,
}

/// The line of the tab Make mold for a machine whose data gives no nozzle seat
/// (CamCraftLabs#1503): the notice before the press, which the plan would refuse with. `None`
/// for a casting process (which takes no machine), a machine the data does not know, or one
/// with a known seat. A machine gets a seat only from its maker's data; none is guessed here.
pub fn no_seat(check: &mold::Settings, machine: Option<&str>) -> Option<String> {
    let machine = machine?;
    if mold::cast::is_casting(&check.process) {
        return None;
    }
    let table = mold::data::machines().ok()?;
    let id = mold::data::find_id(&table, machine)?;
    let row = table.rows.get(&id).filter(|r| r.kind == "machine")?;
    (!mold::make_feed::has_seat(row)).then(|| tf("make.about.noseat", &[("name", &row.name)]))
}

/// Why a design with none or several `bodies` is refused.
pub fn one_body(bodies: &[String]) -> String {
    tf("make.one_body", &[("n", &bodies.len())])
}

/// The block's size, mm.
pub fn block_mm(plan: &Plan) -> [f64; 3] {
    [0, 1, 2].map(|k| plan.block_max[k] - plan.block_min[k])
}

/// The panel's status after the mold is made.
pub fn status(plan: &Plan) -> String {
    let [x, y, z] = block_mm(plan).map(machinability_plugin::panel::mm);
    let id = if plan.three_plate.is_some() {
        "make.three_plate"
    } else {
        "make.two_plate"
    };
    let cuts = plan.cuts.len();
    tf(id, &[("x", &x), ("y", &y), ("z", &z), ("cuts", &cuts)])
}

/// [`status`], and that the part has `must` steps to fix when it has some: a script can make the mold
/// of such a part, and the grey button is not in its way (CamCraftLabs#1515).
pub fn made(plan: &Plan, must: usize) -> String {
    let made = status(plan);
    if must == 0 {
        return made;
    }
    format!("{made} {}", tf("mold.must_fix", &[("n", &must)]))
}

/// Plans the mold of the exported design (one body) with `s`, `machine` and `gate`, and names
/// the faces of its findings from the `model.faces` reply.
pub fn plan(
    step_text: &str,
    s: &mold::Settings,
    machine: Option<&str>,
    gate: Option<&str>,
    bodies: &[String],
    model_faces: &[Value],
) -> Result<Planned, String> {
    plan_marked(step_text, s, &[], (machine, gate), bodies, model_faces)
}

/// [`plan`] with the living hinges that `marks` name (hinge.rs), so the part check beside the
/// mold's findings is the one of the panel.
pub fn plan_marked(
    step_text: &str,
    s: &mold::Settings,
    marks: &[Value],
    choice: (Option<&str>, Option<&str>),
    bodies: &[String],
    model_faces: &[Value],
) -> Result<Planned, String> {
    plan_within(step_text, s, marks, choice, bodies, model_faces, None)
}

/// [`plan_marked`], refused before the plan when it would need more than `memory` has left
/// (CamCraftLabs#760).
pub fn plan_within(
    step_text: &str,
    s: &mold::Settings,
    marks: &[Value],
    (machine, gate): (Option<&str>, Option<&str>),
    bodies: &[String],
    model_faces: &[Value],
    memory: Option<Memory>,
) -> Result<Planned, String> {
    let [body] = bodies else {
        return Err(one_body(bodies));
    };
    let brep = crate::read_step(step_text)?;
    crate::memory::check(&brep, s, memory)?;
    let s = &crate::hinge::with_marks(s, &brep, marks)?;
    let made = mold::make::make(body, &brep, &settings(s, machine, gate, body)?)?;
    let refusal = refusal(&made.report);
    let commands = match refusal {
        Some(_) => Vec::new(),
        None => commands(&made.plan),
    };
    // The part check with the mold's findings after it: rows past the check's own name no faces.
    let mut shown = made.check.clone();
    shown.report = made.report.clone();
    let (sc, matched) = crate::named_faces(&brep, model_faces);
    let rows = report::rows(&shown, &sc, &matched, bodies);
    let named = matched.iter().filter(|m| m.is_some()).count();
    let mut reply = report::reply(&shown, &rows, brep.faces.len(), named);
    let p = &made.plan;
    reply["made"] = json!(false);
    reply["refused"] = json!(refusal);
    reply["mold"] = json!({
        "process": p.process,
        "machine": p.machine,
        "gate": p.gate_type.map(|g| g.name()),
        "material": p.material,
        "shrink_pct": p.shrink_pct,
        "parting": p.parting,
        "block_mm": block_mm(p),
        "cuts": p.cuts.iter().map(|c| json!({"piece": c.piece, "rule": c.rule})).collect::<Vec<_>>(),
        "commands": commands.len(),
        "notes": p.notes,
        // Where the gate is and why (CamCraftLabs#578); the findings list has it as a MOLD-GATE
        // note. `gate` above is the gate type (CamCraftLabs#577).
        "gate_place": p.gate_place.as_ref().map(|g| json!({
            "side": g.chosen.side.label(),
            "at": g.chosen.at,
            "face": g.chosen.face,
            "reason": g.reason,
            "weld_lines": g.weld_lines.len(),
        })),
        // The runner plane, the gate's place and the opening strokes of a pin gate's mold
        // (CamCraftLabs#608); null for a two-plate mold.
        "three_plate": p.three_plate,
    });
    let mut panel = report::panel(&shown, &rows, bodies, brep.faces.len());
    let of = Checked {
        part: &made.check,
        shown: &shown,
        settings: s,
        brep: &brep,
        rows: &rows,
        bodies: bodies.len(),
        shot_under: made.shot_under,
    };
    panel.steps = steps(&of)?;
    panel.status = panel.steps.resting();
    let hint_rows = crate::hints::rows(&shown, &sc, &matched, bodies);
    crate::overview::fill(&mut panel, &of, &hint_rows)?;
    Ok(Planned {
        made,
        refusal,
        commands,
        reply,
        panel,
    })
}
