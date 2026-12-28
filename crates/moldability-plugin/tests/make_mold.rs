//! **Make mold** (CamCraftLabs#576): the plugin's path (the STEP text SolidCraft exported, read by
//! the web page's reader) plans the same mold as `mold make` (the CLI's `mold::make_file` on the
//! OpenCascade reader's `<part>.brep.json` of the same export) for the sample parts of the make
//! tests, runs the CLI script's commands, shows the fit findings in the panel, and refuses a mold
//! that does not fit the machine with the reason.

use machinability_plugin::report::Cell;
use moldability_plugin::make_mold::{self, FIT_RULES};
use serde_json::{Value, json};

fn data(rel: &str) -> String {
    format!("{}/../../data/mold/{rel}", env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(data(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The sample molds of the make tests (crates/mold/tests/make_common): name, part, the panel's
/// values.
fn cases() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        (
            "clean-morgan",
            "clean",
            json!({"machine": "morgan-g100t", "material": "pp"}),
        ),
        (
            "draft-tormach",
            "draft",
            json!({"machine": "tormach", "material": "abs"}),
        ),
        (
            "boss-pim",
            "boss",
            json!({"machine": "pim-150a", "material": "ps"}),
        ),
        // The gate types of CamCraftLabs#577.
        (
            "draft-tormach-fan",
            "draft",
            json!({"machine": "tormach", "material": "abs", "gate": "fan"}),
        ),
        (
            "draft-tormach-tab",
            "draft",
            json!({"machine": "tormach", "material": "abs", "gate": "tab"}),
        ),
        (
            "draft-tormach-tunnel",
            "draft",
            json!({"machine": "tormach", "material": "abs", "gate": "tunnel"}),
        ),
        (
            "thick-permanent",
            "thick",
            json!({"process": "gravity-permanent", "material": "aluminium-a356"}),
        ),
        (
            "thick-zamak",
            "thick",
            json!({"process": "zamak-gravity", "material": "zamak-3"}),
        ),
    ]
}

/// How close two numbers of a plan must be: within `abs` (mm) or the share `rel` of the larger.
#[derive(Clone, Copy)]
struct Tol {
    abs: f64,
    rel: f64,
}

/// An injection mold is sized from the part's box and faces: the two readers agree to 0.05 mm.
const INJECTION: Tol = Tol {
    abs: 0.05,
    rel: 0.0,
};
/// A gravity mold's riser is sized from the thickness sampled on the mesh (`mold::sample`), and
/// the two readers mesh the same STEP differently: its size and the feed volume differ by up to
/// about 6 % on the thick block, so they are compared within 10 % (the pieces and rules exactly).
const CASTING: Tol = Tol {
    abs: 0.5,
    rel: 0.10,
};

/// `a` and `b` agree: the same keys, texts and lengths, numbers within `tol`.
fn close(path: &str, a: &Value, b: &Value, tol: Tol, wrong: &mut Vec<String>) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            let d = (x - y).abs();
            if d > tol.abs && d > tol.rel * x.abs().max(y.abs()) {
                wrong.push(format!("{path}: {x} vs {y}"));
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                close(&format!("{path}/{i}"), p, q, tol, wrong);
            }
        }
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() => {
            for (k, p) in x {
                match y.get(k) {
                    Some(q) => close(&format!("{path}/{k}"), p, q, tol, wrong),
                    None => wrong.push(format!("{path}/{k}: only in the plugin's")),
                }
            }
        }
        _ if a == b => {}
        _ => wrong.push(format!("{path}: {a} vs {b}")),
    }
}

fn plan_json(made: &mold::make::Made) -> Value {
    let mut v = serde_json::to_value(&made.plan).expect("plan");
    // The part's name: the body name in the plugin, the file name in the CLI.
    v.as_object_mut().unwrap().remove("part");
    v
}

fn rules(r: &findings::Report) -> Vec<String> {
    let mut out: Vec<String> = r.findings.iter().map(|f| f.rule_id.clone()).collect();
    out.sort();
    out
}

#[test]
fn the_action_plans_the_same_mold_as_mold_make_on_the_sample_parts() {
    let mut wrong = Vec::new();
    for (name, part, values) in cases() {
        let s = moldability_plugin::options::settings(&values).expect("settings");
        let machine = moldability_plugin::options::machine(&values);
        let step = read(&format!("solidcraft/{part}.step"));
        let bodies = [part.to_string()];
        let gate = moldability_plugin::options::gate(&values);
        let planned = make_mold::plan(&step, &s, machine, gate, &bodies, &[])
            .unwrap_or_else(|e| panic!("{name}: plugin: {e}"));
        let ms = make_mold::settings(&s, machine, gate, part).expect("settings");
        let cli = mold::make_file(&data(&format!("solidcraft/{part}.brep.json")), &ms)
            .unwrap_or_else(|e| panic!("{name}: cli: {e}"));
        close(
            name,
            &plan_json(&planned.made),
            &plan_json(&cli),
            if s.process == "injection" {
                INJECTION
            } else {
                CASTING
            },
            &mut wrong,
        );
        if rules(&planned.made.report) != rules(&cli.report) {
            wrong.push(format!(
                "{name}: findings {:?} vs {:?}",
                rules(&planned.made.report),
                rules(&cli.report)
            ));
        }
        // The same refusal as the CLI's findings give; a refused mold runs nothing.
        assert_eq!(planned.refusal, make_mold::refusal(&cli.report), "{name}");
        let all = make_mold::commands(&planned.made.plan);
        match planned.refusal {
            Some(_) => assert!(planned.commands.is_empty(), "{name}"),
            None => assert_eq!(planned.commands, all, "{name}"),
        }
        // The commands are the CLI's script (without the optional draft), in order.
        let script = mold::make_script::script(&cli.plan, None);
        let names: Vec<&str> = script["commands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["command"].as_str().unwrap())
            .collect();
        let ours: Vec<&str> = all.iter().map(|(c, _)| c.as_str()).collect();
        assert_eq!(ours, names, "{name}");
        assert_eq!(ours.last(), Some(&"solid.split_body"), "{name}");
        for c in ours {
            assert!(
                moldability_plugin::manifest::COMMANDS.contains(&c),
                "{name}: {c} is not asked for"
            );
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn panel_text(cells: &[(String, Cell)]) -> String {
    cells
        .iter()
        .filter(|(path, _)| path.ends_with("/text"))
        .filter_map(|(_, c)| match c {
            Cell::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn planned(part: &str, values: Value) -> make_mold::Planned {
    let s = moldability_plugin::options::settings(&values).unwrap();
    let machine = moldability_plugin::options::machine(&values);
    let step = read(&format!("solidcraft/{part}.step"));
    let gate = moldability_plugin::options::gate(&values);
    make_mold::plan(&step, &s, machine, gate, &[part.to_string()], &[]).unwrap()
}

fn fit_findings(p: &make_mold::Planned) -> Vec<findings::Finding> {
    p.made
        .report
        .findings
        .iter()
        .filter(|f| FIT_RULES.contains(&f.rule_id.as_str()))
        .cloned()
        .collect()
}

/// The panel of `p` after **Show all**.
fn all_text(p: &make_mold::Planned) -> String {
    let mut panel = p.panel.clone();
    panel.all = true;
    panel_text(&panel.cells())
}

/// Every fit finding of `p` is in the reply and starts a sentence in the details of the panel, which
/// **Show all** lists; the table has a line for its rule (CamCraftLabs#1415).
fn shown(p: &make_mold::Planned) {
    let text = all_text(p);
    let lines = p.panel.overview.iter().flat_map(|e| &e.numbers);
    assert!(lines.count() >= p.reply["findings"].as_array().unwrap().len());
    let listed = p.reply["findings"].as_array().unwrap();
    for f in fit_findings(p) {
        assert!(
            listed.iter().any(|l| l["rule_id"] == f.rule_id.as_str()),
            "{}",
            f.rule_id
        );
        let start: String = f.what.chars().take(20).collect();
        assert!(
            text.contains(&start),
            "{}: {start} not in the panel",
            f.rule_id
        );
    }
}

#[test]
fn a_mold_that_fits_is_made_with_its_fit_findings_in_the_panel() {
    let p = planned("boss", json!({"machine": "pim-150a", "material": "ps"}));
    assert_eq!(p.refusal, None);
    assert_eq!(p.reply["refused"], Value::Null);
    assert_eq!(p.reply["mold"]["machine"], "pim-150a");
    assert_eq!(p.reply["mold"]["commands"], json!(p.commands.len()));
    assert!(!p.commands.is_empty());
    shown(&p);
    // The gate's place and why (CamCraftLabs#578): in the reply and as notes in the panel, with
    // the weld-line risk behind the boss's hole.
    let gate = &p.reply["mold"]["gate_place"];
    assert_eq!(p.reply["mold"]["gate"], "edge");
    assert_eq!(gate["side"], "-X");
    assert!(
        gate["reason"]
            .as_str()
            .is_some_and(|r| r.contains("edge gate")),
        "{gate}"
    );
    assert_eq!(gate["weld_lines"], json!(1));
    let text = all_text(&p);
    assert!(text.contains("Gate: edge gate"), "{text}");
    assert!(text.contains("Weld-line risk"), "{text}");
    let status = make_mold::status(&p.made.plan);
    assert!(status.starts_with("Made the mold: block "), "{status}");
    assert!(status.ends_with("Undo to go back."), "{status}");
}

#[test]
fn a_mold_that_does_not_fit_is_refused_with_the_reason() {
    // The clean part's mold on the Morgan-Press G-100T takes 19 % of its barrel, below the 20 to
    // 80 % that MOLD-SHOT asks for (will fail): it is refused, the reason names the rule and the
    // finding, the panel shows the finding, and no command is run.
    let p = planned(
        "clean",
        json!({"machine": "morgan-g100t", "material": "pp"}),
    );
    let why = p.refusal.clone().expect("refused");
    assert!(
        why.starts_with("The mold does not fit (MOLD-SHOT): The shot of "),
        "{why}"
    );
    assert!(why.contains("below the 20-80 % range"), "{why}");
    assert!(p.commands.is_empty());
    assert_eq!(p.reply["refused"], json!(why));
    assert!(fit_findings(&p).iter().any(|f| f.rule_id == "MOLD-SHOT"));
    shown(&p);
}

#[test]
fn only_a_fit_finding_that_will_fail_refuses_the_mold() {
    let p = planned("boss", json!({"machine": "pim-150a", "material": "ps"}));
    let mut report = p.made.report.clone();
    assert_eq!(make_mold::refusal(&report), None);
    // A part-check finding that will fail is not a fit: the mold is made and the panel shows it.
    let mut other = report.findings[0].clone();
    other.rule_id = "MOLD-UNDERCUT".into();
    other.severity = findings::Severity::WillFail;
    report.findings.push(other.clone());
    assert_eq!(make_mold::refusal(&report), None);
    let mut fit = other;
    fit.rule_id = "MOLD-CLAMP".into();
    fit.severity = findings::Severity::Costly;
    report.findings.push(fit.clone());
    assert_eq!(make_mold::refusal(&report), None);
    fit.severity = findings::Severity::WillFail;
    fit.what = "the clamp is too weak".into();
    report.findings.push(fit);
    assert_eq!(
        make_mold::refusal(&report).as_deref(),
        Some("The mold does not fit (MOLD-CLAMP): the clamp is too weak")
    );
}

#[test]
fn make_mold_asks_for_a_machine_and_one_body() {
    let s = mold::Settings::default();
    let step = read("solidcraft/clean.step");
    let e = make_mold::plan(&step, &s, None, None, &["clean".into()], &[])
        .err()
        .unwrap();
    assert!(e.contains("Choose the injection machine"), "{e}");
    let e = make_mold::plan(
        &step,
        &s,
        Some("tormach"),
        None,
        &["a".into(), "b".into()],
        &[],
    )
    .err()
    .unwrap();
    assert!(e.contains("one body"), "{e}");
    let e = make_mold::plan(&step, &s, Some("no-such"), None, &["clean".into()], &[])
        .err()
        .unwrap();
    assert!(e.contains("Machine 'no-such'"), "{e}");
}

#[test]
fn make_mold_refuses_rotational_molding_and_rubber_with_the_reason() {
    // CamCraftLabs#618 and #619: Make mold says why it makes nothing for these processes of the
    // panel, with or without a machine.
    let step = read("solidcraft/clean.step");
    for (process, reason) in [
        ("rotational", mold::rotational::make_refused()),
        ("rubber", mold::rubber::make_refused()),
    ] {
        let s = moldability_plugin::options::settings(&json!({ "process": process })).unwrap();
        for machine in [None, Some("tormach")] {
            let e = make_mold::plan(&step, &s, machine, None, &["clean".into()], &[])
                .err()
                .unwrap();
            assert_eq!(e, reason);
        }
    }
}

#[test]
fn the_gate_type_of_the_dialog_is_planned_or_refused() {
    // The dialog offers the names of `mold make --gate` (CamCraftLabs#577); edge is the default.
    let schema = moldability_plugin::options::check_schema().unwrap();
    let gate = &schema["properties"]["gate"];
    assert_eq!(gate["default"], "edge");
    for g in gate["oneOf"].as_array().unwrap() {
        mold::make_gate::GateKind::parse(g["const"].as_str().unwrap()).expect("a gate type");
    }
    let p = planned("boss", json!({"machine": "pim-150a", "material": "ps"}));
    assert_eq!(p.reply["mold"]["gate"], "edge");
    let p = planned(
        "draft",
        json!({"machine": "tormach", "material": "abs", "gate": "tab"}),
    );
    assert_eq!(p.reply["mold"]["gate"], "tab");
    assert!(p.commands.iter().any(|(_, a)| a["name"] == "Tab"));
    // A pin gate makes the three-plate mold (CamCraftLabs#608): two splits, and the strokes.
    let p = planned(
        "draft",
        json!({"machine": "tormach", "material": "abs", "gate": "pin"}),
    );
    assert_eq!(p.reply["mold"]["gate"], "pin");
    let t = &p.reply["mold"]["three_plate"];
    assert!(t["runner_stroke_mm"].as_f64().unwrap() > 10.0, "{t}");
    let splits = p.commands.iter().filter(|(c, _)| c == "solid.split_body");
    assert_eq!(splits.count(), 2);
    assert!(make_mold::status(&p.made.plan).contains("three plates"));
    // An unknown name is refused: nothing is made.
    let s = moldability_plugin::options::settings(&json!({"material": "abs"})).unwrap();
    let step = read("solidcraft/draft.step");
    let body = ["draft".to_string()];
    let e = make_mold::plan(&step, &s, Some("tormach"), Some("banana"), &body, &[])
        .err()
        .unwrap();
    assert!(e.starts_with("Gate type: gate 'banana'"), "{e}");
}

/// **Make mold** frames the mold after it makes it (CamCraftLabs#1515): the view would stay
/// where the part was, which is now inside the block. The run itself is wasm glue, so the
/// source is held here, as tests/unchecked.rs holds the listener's.
#[test]
fn make_mold_frames_the_mold_after_it_makes_it() {
    let source = include_str!("../src/component/make.rs");
    let made = source
        .find("for (command, args) in &planned.commands")
        .expect("the commands run");
    let fit = source.find("run(\"view.fit\"").expect("the view fit");
    assert!(fit > made, "the view must be framed after the commands run");
}
