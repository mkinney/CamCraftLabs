//! "Ready to make" stands on top only when the whole check ran on the design as it is now
//! (CamCraftLabs#1386): a test for each state in which it must not. Moldability has no pass/fail
//! requirement, so none can fail here.
//! Provenance: our own tests on our own parts.

use machinability_plugin::rated::fingerprint;
use moldability_plugin::kept::{self, Kept};
use moldability_plugin::stale::{Last, Shown, changed};
use moldability_plugin::steps::{NEXT, make, open};
use moldability_plugin::{check, make_mold, mold_tab, options, read_step};
use plugin_panel::Cell;
use plugin_panel::lines::TabLine;
use serde_json::{Value, json};
use std::collections::BTreeMap;

mod table;
use table::table;

const READY: &str = "Ready to make";
const OPEN: &str = "Not ready: check incomplete";
const UNCHECKED: &str = "Not checked yet";

fn step_file(name: &str) -> String {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn panel(name: &str, values: Value) -> Kept {
    let s = options::settings(&values).expect("settings");
    let c = check(&step_file(name), &s, &["Body1".into()], &[]).expect("check");
    c.panel
}

fn rows(cells: &[(String, Cell)], bind: &str) -> Vec<String> {
    table(cells, bind).into_values().map(|(_, t)| t).collect()
}

/// The panel is not ready: the top, the tab Fix and the details say so, and nothing sends the user
/// on to the mold.
fn not_ready(p: &Kept, why: &str) {
    let cells = p.cells();
    let top = rows(&cells, "summary");
    assert_eq!(top[0], OPEN);
    assert!(!top.iter().any(|t| t == READY || t == "Nothing to fix"));
    let fix = rows(&cells, "step").join(" ");
    assert!(fix.contains(why), "{fix}");
    assert!(!fix.contains("No problem found") && !fix.contains("Next: "));
    assert!(rows(&cells, "findings").join(" ").contains(why));
}

#[test]
fn a_whole_check_without_a_finding_is_ready() {
    let p = panel("clean", json!({}));
    let cells = p.cells();
    assert_eq!(rows(&cells, "summary"), [READY, "Nothing to fix"]);
    assert_eq!(rows(&cells, "status")[0], "Only the shape was checked.");
    let fix = rows(&cells, "step").join(" ");
    assert!(fix.contains("No problem found for Polypropylene (PP)."));
    assert!(fix.contains("Next: open the tab Mold."), "{fix}");
}

/// Each reason that `open` knows, from a check that ran and lost a part of itself.
#[test]
fn a_part_of_the_check_that_did_not_run_is_not_ready() {
    let brep = read_step(&step_file("clean")).expect("step");
    let base = options::settings(&json!({})).expect("settings");
    let whole = mold::check("clean", &brep, &base).expect("check");
    assert_eq!(open::open(&whole, &base), Ok(Vec::new()));
    let make = |c: &mold::Check, s: &mold::Settings| {
        let steps = make::steps(&make::Checked {
            part: c,
            shown: c,
            settings: s,
            brep: &brep,
            rows: &[],
            bodies: 1,
        });
        Kept {
            steps: steps.expect("steps"),
            details: vec![c.rating.text.clone()],
            ..Kept::default()
        }
    };
    // No wall was measured: the mold crate leaves out the walls, ribs and bosses.
    let mut c = whole.clone();
    c.nominal_wall = None;
    let mut p = make(&c, &base);
    not_ready(&p, "No wall was measured");
    assert_eq!(p.steps.press(NEXT), Err("The tab Fix says why."));
    // A plastic without a wall range in the table, when there is one.
    let table = mold::data::materials().expect("materials");
    let bare = mold::material::ids(&table).into_iter().find(|id| {
        let (_, m) = mold::material::lookup(id).expect("material");
        m.wall_mm.is_none()
    });
    if let Some(id) = bare {
        let mut c = whole.clone();
        c.material = id;
        not_ready(&make(&c, &base), "The wall is not checked");
    }
    // Snap-fit arms in a plastic without a strain limit.
    let rules = mold::rules::rules().expect("rules");
    let soft = mold::material::ids(&table)
        .into_iter()
        .find(|id| mold::snap::limits(&rules, id).expect("limits").is_none())
        .expect("a plastic without a strain limit");
    let mut s = base.clone();
    s.snap_arms = vec![vec![0]];
    let mut c = whole.clone();
    c.material = soft;
    not_ready(&make(&c, &s), "The snap-fit arms are not checked");
}

/// A casting metal with no wall limit from a source.
#[test]
fn a_cast_wall_without_a_limit_is_not_ready() {
    let mut seen = 0;
    for process in mold::cast::CASTING {
        for metal in mold::cast::metals(process).expect("metals") {
            let p = panel("clean", json!({"process": process, "material": metal}));
            let unknown = p.findings.iter().any(|(_, t)| t.contains("no wall limit"));
            let open = !p.steps.open.is_empty();
            let top = p.steps.top()[0].clone();
            assert!(
                !open || (top != READY && !top.starts_with("Can be")),
                "{top}"
            );
            assert!(!unknown || open, "{process} {metal}");
            seen += usize::from(open);
        }
    }
    assert!(
        seen > 0,
        "no metal without a wall limit is left: drop this test"
    );
}

/// The dialog keeps a mark when the process changes. A process that does not check it says so, also
/// for a face that the part does not have.
#[test]
fn a_mark_that_the_process_does_not_check_is_not_ready() {
    let arms = "The snap-fit arms are not checked: this process";
    let show = "The show faces are not checked: this process";
    let texture = "The texture is not checked: this process";
    let casting: Vec<Value> = mold::cast::CASTING
        .iter()
        .map(|p| json!({"process": p, "material": mold::cast::metals(p).expect("metals")[0]}))
        .collect();
    let others = [
        json!({"process": "rubber", "material": "rubber"}),
        json!({"process": "rotational", "material": "hdpe"}),
    ];
    let mut cases = Vec::new();
    for base in casting.iter().chain(&others) {
        cases.push((base, "snap_arms", json!("F1,F2,F3,F4"), arms));
        cases.push((base, "snap_arms", json!("F1,F999"), arms));
        cases.push((base, "cosmetic_faces", json!("F1"), show));
    }
    for base in &casting {
        cases.push((base, "texture_depth", json!(0.05), texture));
    }
    for (base, field, value, why) in cases {
        let mut values = base.clone();
        values[field] = value;
        let p = panel("clean", values.clone());
        assert!(p.steps.open.iter().any(|x| x.starts_with(why)), "{values}");
        let top = p.steps.top()[0].clone();
        assert!(top == OPEN || top == "Can't be made yet", "{values}: {top}");
        let cells = p.cells();
        for bind in ["step", "findings"] {
            assert!(
                rows(&cells, bind).join(" ").contains(why),
                "{values}: {bind}"
            );
        }
    }
    // What injection molding checks is not open.
    let p = panel(
        "clean",
        json!({"cosmetic_faces": "F1", "texture_depth": 0.05}),
    );
    assert_eq!(p.steps.open, Vec::<String>::new());
}

/// The hints are advice, not counted with the findings (docs/decisions/571-mold-gate-weld-hints.md):
/// a plate with a hole and its weld line is ready, and the tab Fix says where the tips are.
#[test]
fn a_hint_is_a_tip_and_no_step() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/mold/parts/hole.step"
    );
    let text = std::fs::read_to_string(path).expect("hole.step");
    let s = options::settings(&json!({})).expect("settings");
    let c = check(&text, &s, &["Body1".into()], &[]).expect("check");
    assert!(c.check.hints.iter().any(|h| h.rule_id == "MOLD-WELD"));
    let steps = &c.panel.steps;
    assert!(steps.list.iter().all(|x| x.rule_id != "MOLD-WELD"));
    assert_eq!(steps.tips, c.check.hints.len());
    if steps.list.is_empty() {
        let fix = rows(&c.cells(), "step").join(" ");
        assert!(fix.contains("tips for the mold: see the tab All."), "{fix}");
    }
}

/// "Can't be made yet" stays with its counts, and the tab Fix still says what is open.
#[test]
fn what_is_open_stands_under_the_step_too() {
    let mut p = panel("wall", json!({}));
    p.steps.open = vec!["Something is not checked.".into()];
    let cells = p.cells();
    assert_eq!(rows(&cells, "summary")[0], "Can't be made yet");
    let fix = rows(&cells, "step").join(" ");
    assert!(fix.ends_with("Something is not checked."), "{fix}");
    p.steps.list.retain(|s| !s.to_fix);
    assert_eq!(p.steps.top()[0], OPEN);
}

/// **Make mold** draws the check with the findings of the mold: one that will fail is a step, and
/// the part is not ready.
#[test]
fn a_mold_that_does_not_fit_is_not_ready() {
    let s = options::settings(&json!({})).expect("settings");
    let text = step_file("clean");
    let bodies = ["Body1".to_string()];
    let machines = options::machines().expect("machines");
    let plan = |id: &str| make_mold::plan(&text, &s, Some(id), None, &bodies, &[]);
    let refused = machines
        .iter()
        .filter_map(|(id, _)| plan(id).ok())
        .find(|p| p.refusal.is_some())
        .expect("a machine that the mold does not fit");
    let steps = &refused.panel.steps;
    assert_eq!(steps.top()[0], "Can't be made yet");
    let first = steps.now().expect("a step");
    assert!(first.to_fix);
    assert_eq!(first.place, "the mold, not your part");
}

/// A fix after a refused **Make mold** is followed by a check of the part alone. It counts the
/// places of the part only, and it does not say that the mold fits now.
#[test]
fn a_fix_of_the_part_does_not_fix_the_mold() {
    let s = options::settings(&json!({})).expect("settings");
    let text = step_file("boss");
    let bodies = ["Body1".to_string()];
    let machines = options::machines().expect("machines");
    let refused = machines
        .iter()
        .filter_map(|(id, _)| make_mold::plan(&text, &s, Some(id), None, &bodies, &[]).ok())
        .find(|p| p.refusal.is_some())
        .expect("a machine that the mold does not fit");
    let mut old = refused.panel.steps;
    assert!(old.misfit);
    old.press(NEXT).expect("a step of the part");
    let part = panel("boss", json!({})).steps;
    assert_eq!((old.must, old.consider), (part.must, part.consider));
    // The same part again, twice: nothing was fixed, and the mold stays open.
    let mut before = old;
    for _ in 0..2 {
        let mut after = part.clone();
        let line = after.follow(&before);
        let n = part.consider;
        assert_eq!(line, format!("Fixed. Places to consider: {n} → {n}"));
        assert_eq!(after.top()[0], OPEN);
        let open = "The mold did not fit. Open the tab Mold and make it again.";
        assert_eq!(after.open, [open]);
        before = after;
    }
}

/// What the tab Make mold says is what the button would say.
#[test]
fn the_tab_make_mold_says_what_is_missing() {
    let about = |v: Value, machine, bodies, must| {
        let s = options::settings(&v).expect("settings");
        let missing = mold_tab::missing(&s, machine, None, bodies, must);
        let tab = mold_tab::tab(&s.process, missing, None);
        let text = |l: TabLine| [l.text, l.why.unwrap_or_default()].join(" ");
        tab.lines
            .into_iter()
            .map(text)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let machine = &options::machines().expect("machines")[0].0;
    assert!(about(json!({}), None, 1, 0).contains("Choose the injection machine in Settings"));
    // The part's own must-fix places stand beside what the button needs (CamCraftLabs#1515).
    assert!(about(json!({}), Some(machine), 1, 2).contains("The part has 2 to fix."));
    assert!(about(json!({}), Some(machine), 1, 0).contains("One Undo takes the mold back."));
    assert!(about(json!({}), Some(machine), 2, 0).contains("this one has 2"));
    let hollow = json!({"process": "rotational", "material": "hdpe"});
    assert!(about(hollow.clone(), None, 1, 0).contains("There is no mold to make here"));
    let p = panel("clean", hollow);
    assert!(!rows(&p.cells(), "step").join(" ").contains("Make mold"));
}

fn token(design: &str, n: u32) -> Value {
    json!({"document_id": design, "revision": format!("r{n}")})
}

fn shape(volume: f64) -> Option<String> {
    fingerprint(&json!({"bodies": [{"name": "Body1", "volume_mm3": volume}]}).to_string())
}

/// What the panel shows after `cells` are written over it; an empty row counts as none.
fn write(screen: &mut BTreeMap<String, String>, cells: Vec<(String, Cell)>) {
    for (path, cell) in cells {
        let shown = path.ends_with("/text") || path.starts_with("/summary/");
        if let (true, Cell::Text(t)) = (shown, cell) {
            screen.insert(path, t);
        }
    }
    screen.retain(|_, t| !t.is_empty());
}

/// An edit takes the answer and every row of the step away, and an undo brings them back whole:
/// from the record as user storage keeps it, on the panel as it stands.
#[test]
fn the_listener_takes_the_answer_and_the_steps_away_and_gives_them_back() {
    for name in ["clean", "wall", "boss"] {
        let mut p = panel(name, json!({}));
        for _ in 0..2 {
            let last = Last::new(&token("a", 1), shape(100.0), &p.status).unwrap();
            let last = Last::from_json(&last.with_steps(&p.steps).to_json()).unwrap();
            let cells = p.cells();
            let of_step = |(path, _): &(String, Cell)| {
                path.starts_with("/step") || path.starts_with("/summary")
            };
            let mut screen = BTreeMap::new();
            write(&mut screen, cells.into_iter().filter(of_step).collect());
            let drawn = screen.clone();
            let hear = |now: Value, volume| changed(Some(&last), &now, || shape(volume)).1;
            for (now, volume) in [(token("a", 2), 90.0), (token("b", 1), 100.0)] {
                let Shown { status, cells } = hear(now, volume).unwrap();
                assert!(status.contains("press Check part"), "{status}");
                write(&mut screen, cells);
                let left: Vec<&str> = screen.values().map(String::as_str).collect();
                assert_eq!(left.len(), 4, "{left:?}");
                assert_eq!(left[..2].join(" "), "Press Check part to see the steps.");
                assert_eq!(left[2..], [UNCHECKED, "Press Check part first"]);
            }
            let shown = hear(token("a", 3), 100.0).unwrap();
            assert_eq!(shown.status, p.status);
            write(&mut screen, shown.cells);
            assert_eq!(screen, drawn, "{name}");
            let _ = p.steps.press("step-why");
        }
    }
}

#[test]
fn a_panel_that_was_never_checked_and_one_that_failed_have_no_answer() {
    let first = kept::first_cells(&mold_tab::first(), None);
    let top = rows(&first, "summary");
    assert_eq!(top, [UNCHECKED, "Press Check part first"]);
    // The settings that it names are the ones that a check without a dialog takes.
    let s = options::settings(&json!({})).expect("settings");
    assert_eq!(
        (s.process.as_str(), s.material.as_str()),
        ("injection", "pp")
    );
    assert_eq!(s.pull, [0.0, 0.0, 1.0]);
    let failed = kept::failed_cells("It did not work.", "Press Check part.");
    assert_eq!(rows(&failed, "summary")[0], UNCHECKED);
    assert!(!rows(&failed, "step").join(" ").contains(READY));
}

#[test]
fn the_kept_panel_reads_back_and_a_broken_one_is_none() {
    let p = panel("wall", json!({"material": "pp"}));
    let bytes = serde_json::to_vec(&p).unwrap();
    assert_eq!(kept::parse(&bytes), Some(p));
    assert_eq!(kept::parse(b""), None);
    assert_eq!(kept::parse(b"{\"steps\": 1}"), None);
}

/// The tab Make mold stands beside the head (CamCraftLabs#1515): while the part has places
/// that must be fixed, the button is grey and the tab says what is missing, instead of saying
/// that nothing is missing and making the mold without a word about them.
#[test]
fn a_part_that_must_be_fixed_is_not_ready_for_a_mold() {
    let values = json!({"machine": options::machines().expect("machines")[0].0});
    let s = options::settings(&values).expect("settings");
    let mut p = panel("undercut", values.clone());
    assert!(
        p.steps.list.iter().any(|x| x.to_fix),
        "the undercut part must be fixed"
    );
    p.complete(values, &s, 1);
    assert!(!p.mold_ready);
    let text = rows(&p.cells(), "mold").join(" ");
    assert!(text.contains("The part has"), "{text}");
    // The say above the tab names it too, not "nothing is missing".
    let say = p.say()[2].join(" ");
    assert!(say.contains("The part has"), "{say}");
}
