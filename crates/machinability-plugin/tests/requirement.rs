//! The pass/fail requirement of a design (CamCraftLabs#398): its syntax, how a call changes the
//! line kept in the design, and the verdict (Passed, Failed, Needs review) in the reply and the
//! panel. The same runs through SolidCraft headless in CI (package-tests/rate-requirement-*.json,
//! sequence-tests/requirement-in-design.json).

use machinability::Settings;
use machinability_plugin::manifest::{COMMANDS, manifest};
use machinability_plugin::options;
use machinability_plugin::requirement::{
    self, Change, Clause, Op, Verdict, What, apply_change, change, judge, parse,
};
use machinability_plugin::{Rated, rate};
use serde_json::{Value, json};

/// The manifest asks for design storage, with a data format, and only the plugin's own data.
#[test]
fn the_plugin_keeps_its_data_in_the_design() {
    let m = manifest("1.2.3").expect("manifest");
    let caps = m["capabilities"].as_array().expect("capabilities");
    assert!(caps.contains(&json!("storage@0.1")), "{caps:?}");
    assert_eq!(m["runtime"]["data_format"], 1);
    let storage: Vec<&str> = COMMANDS
        .iter()
        .copied()
        .filter(|c| c.starts_with("storage."))
        .collect();
    assert_eq!(storage, ["storage.get", "storage.set"]);
}

/// The dialog's field: text, empty by default (keep), with the syntax and `none` in its help,
/// and never one of the user's saved settings.
#[test]
fn the_dialog_field_is_not_a_setting() {
    let schema = options::rate_schema().expect("schema");
    let req = &schema["properties"][requirement::KEY];
    assert_eq!(req["type"], "string");
    assert_eq!(req["default"], "");
    assert_eq!(req["x-solidcraft-section"], "Requirement");
    let help = req["description"].as_str().expect("description");
    assert!(help.contains(requirement::EXAMPLE), "{help}");
    assert!(help.contains("none: remove it"), "{help}");
    assert!(!options::FIELDS.contains(&requirement::KEY));
    let call = json!({"material": "steel-1018", "requirement": "score>=70"});
    assert_eq!(
        options::dialog_values(&call),
        json!({"material": "steel-1018"})
    );
    assert_eq!(
        options::settings_to_save(&json!({"requirement": "score>=70"})),
        None
    );
    let s = options::settings(&call).expect("the field does not change the settings");
    assert_eq!(s.material, "steel-1018");
}

fn read(rel: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn six_sides(stock: Option<[f64; 3]>) -> Settings {
    Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        stock,
        ..Settings::default()
    }
}

/// A test part of data/machinability/solidcraft, rated at six sides with a 1 mm tool.
fn rated(part: &str, stock: Option<[f64; 3]>) -> Rated {
    rate(
        &read(&format!("solidcraft/{part}.step")),
        &six_sides(stock),
        &["Body1".into()],
        &[],
    )
    .expect("rate")
}

const ISSUE: &str = "score>=70 setups<=2 no \"cannot be made\"";

#[test]
fn the_issue_line_reads() {
    let r = parse(ISSUE).expect("reads").expect("not blank");
    assert_eq!(r.text, ISSUE);
    assert_eq!(
        r.clauses,
        [
            Clause::Score(Op::Ge, 70.0),
            Clause::Setups(Op::Le, 2.0),
            Clause::No(What::Severity("will_fail")),
        ]
    );
    let texts: Vec<String> = r.clauses.iter().map(Clause::text).collect();
    assert_eq!(texts, ["score>=70", "setups<=2", "no \"cannot be made\""]);
}

#[test]
fn spaces_commas_and_case_do_not_matter() {
    let a = parse("Score >= 70, and SETUPS < 3 , no costly no mach-stock no findings")
        .expect("reads")
        .expect("not blank");
    assert_eq!(
        a.clauses,
        [
            Clause::Score(Op::Ge, 70.0),
            Clause::Setups(Op::Lt, 3.0),
            Clause::No(What::Severity("costly")),
            Clause::No(What::Rule("MACH-STOCK".into())),
            Clause::No(What::Any),
        ]
    );
    for (line, sev) in [
        ("no will_fail", "will_fail"),
        ("no \"Cannot be made as designed\"", "will_fail"),
        ("no notes", "note"),
        ("no unsafe", "unsafe"),
    ] {
        let r = parse(line).expect(line).expect(line);
        assert_eq!(r.clauses, [Clause::No(What::Severity(sev))], "{line}");
    }
    assert_eq!(
        parse("score=100").expect("reads").expect("x").clauses[0].text(),
        "score=100"
    );
    assert_eq!(parse("  ").expect("blank"), None);
}

#[test]
fn a_line_that_does_not_read_says_why() {
    for (line, says) in [
        ("score 70", "give >=, >, <=, < or ="),
        ("score>=", "score: give a number"),
        ("score>=-5", "score: give a number"),
        ("setups<=two", "setups: give a number"),
        ("no", "no: say what"),
        ("no MACH-NOTHING", "no MACH-NOTHING: there is no such rule"),
        ("no rust", "no rust: give findings"),
        ("faces<9", "`faces` is not a term"),
        ("score>=70; setups<2", "`;` is not part of a requirement"),
    ] {
        let e = parse(line).expect_err(line);
        assert!(e.contains(says), "{line}: {e}");
    }
    let long = "score>=1 ".repeat(30);
    assert!(parse(&long).expect_err("long").contains("at most 200"));
}

#[test]
fn a_call_keeps_sets_or_clears_the_design_line() {
    assert_eq!(change(&json!({})), Ok(Change::Keep));
    assert_eq!(change(&json!({"requirement": null})), Ok(Change::Keep));
    assert_eq!(change(&json!({"requirement": "  "})), Ok(Change::Keep));
    // A click in the panel (Check part) never changes it.
    let click = json!({"panel": "machinability", "event": "press", "requirement": "none"});
    assert_eq!(change(&click), Ok(Change::Keep));
    assert_eq!(change(&json!({"requirement": "None"})), Ok(Change::Clear));
    assert_eq!(
        change(&json!({"requirement": " score>=70 "})),
        Ok(Change::Set("score>=70".into()))
    );
    assert!(change(&json!({"requirement": "score>70%"})).is_err());
    assert!(change(&json!({"requirement": 70})).is_err());
}

#[test]
fn the_design_document_is_written_only_when_the_line_changes() {
    let doc = json!({"requirement": "score>=70", "other": 1});
    let keep = apply_change(&doc, &Change::Keep);
    assert_eq!(keep, (Some("score>=70".into()), None));
    let same = apply_change(&doc, &Change::Set("score>=70".into()));
    assert_eq!(
        same,
        (Some("score>=70".into()), None),
        "no write, no undo step"
    );
    let (now, write) = apply_change(&doc, &Change::Set("setups<=1".into()));
    assert_eq!(now.as_deref(), Some("setups<=1"));
    assert_eq!(write, Some(json!({"requirement": "setups<=1", "other": 1})));
    let (now, write) = apply_change(&doc, &Change::Clear);
    assert_eq!((now, write), (None, Some(json!({"other": 1}))));
    // A design with no data of the plugin yet (`document` null).
    assert_eq!(apply_change(&Value::Null, &Change::Clear), (None, None));
    assert_eq!(
        apply_change(&Value::Null, &Change::Set("no findings".into())).1,
        Some(json!({"requirement": "no findings"}))
    );
    assert_eq!(requirement::stored(&json!({"requirement": " "})), None);
}

#[test]
fn the_clean_part_passes_the_issue_line() {
    let mut r = rated("clean", None);
    assert_eq!(r.reply["requirement"], Value::Null, "none before add");
    requirement::add(&mut r, Some(ISSUE));
    let q = &r.reply["requirement"];
    assert_eq!(q["verdict"], "passed");
    assert_eq!(q["label"], "Passed");
    assert_eq!(q["text"], ISSUE);
    let checks = q["checks"].as_array().expect("checks");
    assert_eq!(checks.len(), 3);
    assert_eq!(
        checks[0],
        json!({"clause": "score>=70", "verdict": "passed", "why": "score 100"})
    );
    assert_eq!(checks[1]["why"], "1 setup");
    assert_eq!(checks[2]["why"], "0 findings cannot be made as designed");
    // The panel: the verdict first in the score row, so it shows above the score, and the
    // terms first under the status rows.
    assert!(
        r.model.rating[0].starts_with("Passed. Score 100 of 100"),
        "{:?}",
        r.model.rating
    );
    assert!(
        r.model.rating[1].starts_with("Requirement passed: score>=70, setups<=2"),
        "{:?}",
        r.model.rating
    );
    let shown = |(p, c): &(String, machinability_plugin::report::Cell)| {
        p.starts_with("/findings/")
            && matches!(c, machinability_plugin::report::Cell::Text(t) if t.starts_with("Passed. Score"))
    };
    assert!(r.cells.iter().any(shown));
}

#[test]
fn the_slot_plate_fails_and_says_which_terms() {
    let mut r = rated("slot_plate", None);
    requirement::add(&mut r, Some(ISSUE));
    let q = &r.reply["requirement"];
    assert_eq!(q["verdict"], "failed");
    let failed: Vec<&str> = q["checks"]
        .as_array()
        .expect("checks")
        .iter()
        .filter(|c| c["verdict"] == "failed")
        .map(|c| c["clause"].as_str().expect("clause"))
        .collect();
    assert_eq!(failed, ["score>=70", "no \"cannot be made\""]);
    let summary = q["summary"].as_str().expect("summary");
    assert!(
        summary.starts_with("Failed: score>=70 (score "),
        "{summary}"
    );
    assert!(
        summary.contains("72 findings cannot be made as designed"),
        "{summary}"
    );
    assert!(r.model.rating[0].starts_with("Failed. Score "));
    // The whole sentence of the failed terms fits its rows, with nothing cut; the other way to make
    // the plate (CamCraftLabs#1296) follows it.
    let rows: Vec<&String> = r.model.rating[1..]
        .iter()
        .take_while(|t| !t.starts_with("Another way to make it: "))
        .collect();
    let joined = rows
        .iter()
        .map(|t| t.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        joined.starts_with("Requirement failed: score>=70 (score "),
        "{joined}"
    );
    assert!(joined.ends_with("as designed)."), "{joined}");
    assert!(rows.len() <= requirement::ROWS);
    // Each panel row fits the panel.
    for row in &r.model.rating[1..] {
        assert!(
            row.chars().count() <= machinability_plugin::panel::WIDTH,
            "{row}"
        );
    }
}

#[test]
fn a_term_this_rating_cannot_decide_needs_review() {
    // MACH-STOCK runs only with a stock size: without one, `no MACH-STOCK` is not rated.
    let a = rated("clean", None).analysis;
    let j = judge("score>=70 no MACH-STOCK", &a);
    assert_eq!(j.verdict, Verdict::NeedsReview);
    assert_eq!(
        j.checks[1].why,
        "MACH-STOCK not rated: no stock size is given"
    );
    assert_eq!(
        j.summary,
        "Needs review: no MACH-STOCK (MACH-STOCK not rated: no stock size is given)."
    );
    // With a stock that holds the part, it is rated and passes.
    let big = rated("clean", Some([1000.0, 1000.0, 1000.0])).analysis;
    assert_eq!(
        judge("score>=70 no MACH-STOCK", &big).verdict,
        Verdict::Passed
    );
    // A term that fails wins over one that cannot be decided.
    let plate = rated("slot_plate", None).analysis;
    assert_eq!(
        judge("no MACH-TRAVEL no findings", &plate).verdict,
        Verdict::Failed
    );
    // A stored line that no longer reads (edited outside the plugin) is not a pass.
    let bad = judge("score>>", &a);
    assert_eq!(bad.verdict, Verdict::NeedsReview);
    assert!(
        bad.summary
            .starts_with("Needs review: the requirement does not read")
    );
}

#[test]
fn the_score_term_uses_the_score_the_panel_shows() {
    let a = rated("slot_plate", None).analysis;
    let shown = a.score.round();
    assert_eq!(
        judge(&format!("score={shown}"), &a).verdict,
        Verdict::Passed
    );
    assert_eq!(
        judge(&format!("score>{shown}"), &a).verdict,
        Verdict::Failed
    );
    assert_eq!(
        judge(&format!("setups={}", a.setups), &a).verdict,
        Verdict::Passed
    );
    assert_eq!(judge("setups<1", &a).verdict, Verdict::Failed);
}

#[test]
fn no_requirement_leaves_the_rating_as_it_was() {
    let mut r = rated("clean", None);
    let rating = r.model.rating.clone();
    requirement::add(&mut r, None);
    assert_eq!(r.reply["requirement"], Value::Null);
    assert_eq!(r.model.rating, rating);
}
