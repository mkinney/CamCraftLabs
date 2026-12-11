//! The panel's rows after the review of PR #352 (CamCraftLabs#309): a group fix takes exactly
//! the group's places, a click on the clean part's sentence is not an error, a saved panel that
//! does not read says so, and a run that cannot be logged still stands.

use machinability::Settings;
use machinability::fix::Pick;
use machinability_plugin::list::{self, Saved, View};
use machinability_plugin::{fix, rate, runlog};

fn read(rel: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// Two sharp-corner groups with the same measured value: by `Pick::Like` (rule, measured value,
/// limit) they would be one; the groups of CamCraftLabs#263 also match severity and reason.
fn two_groups() -> list::Model {
    let place = |n: usize| list::Place {
        id: format!("{n}|F{n}"),
        text: format!("{n}. corner"),
    };
    let problem = |id: &str, severity: &str, ns: &[usize]| list::Problem {
        id: id.into(),
        severity: severity.into(),
        count: ns.len(),
        measured: Some("R0".into()),
        places: ns.iter().map(|&n| place(n)).collect(),
        findings: ns.to_vec(),
    };
    list::Model {
        rules: vec![list::Rule {
            id: "r1|F1".into(),
            rule_id: list::FIXABLE.into(),
            title: "Sharp inside corner".into(),
            count: 5,
            points: 10.0,
            problems: vec![
                problem("g1|F1", "Costly", &[1, 3]),
                problem("g2|F2", "Cannot be made as designed", &[2, 4, 5]),
            ],
        }],
        radius: 3.9,
        rating: Vec::new(),
        fixes: Vec::new(),
    }
}

/// A fix of a group's row takes its own places, never a place of a sibling group that has the
/// same measured value and limit; the fix area counts the same places.
#[test]
fn a_group_fix_takes_only_the_groups_places() {
    let m = two_groups();
    assert_eq!(
        fix::row_pick("g2|F2", false, Some(&m)),
        Ok(Pick::Numbers(vec![2, 4, 5]))
    );
    assert_eq!(
        fix::row_pick("3|F3", true, Some(&m)),
        Ok(Pick::Numbers(vec![1, 3]))
    );
    assert_eq!(
        fix::row_pick("3|F3", false, Some(&m)),
        Ok(Pick::Numbers(vec![3]))
    );
    assert_eq!(fix::row_pick("r1|F1", false, Some(&m)), Ok(Pick::All));
    assert_eq!(
        list::chosen(&m, Some("g2|F2")),
        ["Fix chosen rounds all 3 corners like this with R3.9. Undo goes back."]
    );
    // A list saved before the numbers were kept still reads, and falls back to the row id.
    let mut old = serde_json::to_value(&m).expect("json");
    old["rules"][0]["problems"][1]
        .as_object_mut()
        .expect("problem")
        .remove("findings");
    let old: list::Model = serde_json::from_value(old).expect("old list reads");
    assert_eq!(fix::row_pick("g2|F2", false, Some(&old)), Ok(Pick::Like(2)));
}

/// The clean part's list is a sentence: a click on one of its rows is neither a finding nor
/// an error.
#[test]
fn a_click_on_the_clean_sentence_is_not_an_error() {
    let r = rate(
        &read("solidcraft/clean.step"),
        &Settings::default(),
        &["Body1".into()],
        &[],
    )
    .expect("rate");
    let cells = list::rows(&r.model, &View::default());
    let ids: Vec<&str> = cells
        .iter()
        .filter(|(p, _)| p.ends_with("/id"))
        .filter_map(|(_, c)| match c {
            machinability_plugin::report::Cell::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert!(!ids.is_empty());
    for id in ids {
        assert!(list::is_info_row(id), "{id}");
        assert_eq!(list::kind(id), None);
    }
    for id in ["x", "none", "none1x", "1|F1", "g1|F1", "r1|F1"] {
        assert!(!list::is_info_row(id), "{id}");
    }
}

/// A saved panel that is empty is no panel; one that does not read says what to do.
#[test]
fn a_saved_panel_that_does_not_read_says_so() {
    assert_eq!(list::parse_saved(b""), Ok(None));
    assert_eq!(list::parse_saved(b" \n"), Ok(None));
    let e = list::parse_saved(b"{not json").expect_err("corrupt");
    assert!(e.ends_with("press Rate again."), "{e}");
    let saved = Saved {
        model: two_groups(),
        view: View::default(),
        chosen: Some("g2|F2".into()),
        status: "Rated the design as it is now.".into(),
    };
    let bytes = serde_json::to_vec(&saved).expect("json");
    assert_eq!(list::parse_saved(&bytes), Ok(Some(saved)));
}

/// A run whose log line cannot be stored still stands; SolidCraft's log says so.
#[test]
fn a_run_that_cannot_be_logged_says_so() {
    let why = runlog::not_logged("fix-all", "LimitExceeded(\"storage\")");
    assert!(
        why.starts_with("machinability: the fix-all run worked"),
        "{why}"
    );
    assert!(why.len() <= fix::LOG_BYTES);
}
