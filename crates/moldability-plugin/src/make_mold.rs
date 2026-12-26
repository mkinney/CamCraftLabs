//! The **Make mold** action (CamCraftLabs#576): the mold of `mold make` for the open design, with
//! the panel's settings (process, material, machine, pull, parting plane). The plan is the one the
//! CLI makes: both call `mold::make::make`, and the commands are those of the CLI's script
//! (`mold::make_script::script`). The panel shows the part check with the mold's findings after it
//! (shot, clamp, flow and size, or the casting feed checks); a mold that does not fit the machine
//! is refused with the reason, and nothing is changed.
//! Provenance: our own code on the mold crate's `make` (docs/decisions/234-mold-make.md,
//! docs/decisions/576-make-mold-action.md).

use crate::kept::Kept;
use crate::report;
use crate::steps::make::{Checked, steps};
use crate::text::{t, tf};
use findings::{Report, Severity};
use machinability_plugin::Memory;
use mold::make::{Made, MakeSettings, Plan};
use mold::make_gate::GateKind;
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

/// Why the mold is refused: the first fit finding that will fail (or is unsafe), or none.
pub fn refusal(report: &Report) -> Option<String> {
    report
        .findings
        .iter()
        .find(|f| {
            FIT_RULES.contains(&f.rule_id.as_str())
                && matches!(f.severity, Severity::Unsafe | Severity::WillFail)
        })
        .map(|f| tf("make.refused", &[("rule", &f.rule_id), ("what", &f.what)]))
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

/// What the tab Make mold says of a design with `bodies` (CamCraftLabs#1386): what the button does,
/// or why it cannot, which is what the button would say.
pub fn about(
    check: &mold::Settings,
    machine: Option<&str>,
    gate: Option<&str>,
    bodies: usize,
) -> Vec<String> {
    let process = &check.process;
    if mold::rotational::is_rotational(process) || mold::rubber::is_rubber(process) {
        return vec![t("make.about.no_mold").into()];
    }
    let mut out = vec![t("make.about").to_string(), t("make.about.fit").into()];
    if bodies != 1 {
        out.push(tf("make.one_body", &[("n", &bodies)]));
    }
    match settings(check, machine, gate, "") {
        Err(why) => out.push(why),
        Ok(_) => out.push(t("make.about.undo").into()),
    }
    out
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
    };
    panel.steps = steps(&of)?;
    panel.status = panel.steps.resting().into();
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
