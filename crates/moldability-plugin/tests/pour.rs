//! The advice of the tab Pour (CamCraftLabs#1406, part B): one line for each step, a click that opens and closes one, and one line for any other process.
//! Provenance: our own tests.

use moldability_plugin::Checked;
use moldability_plugin::kept::parse;
use moldability_plugin::pour::step;
use moldability_plugin::report::{NONE_ROW, parse_row};
use plugin_panel::WIDTH;

mod table;
use table::table;

fn checked(process: &str, material: &str) -> Checked {
    let p = format!(
        "{}/../../data/mold/solidcraft/boss.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let part = std::fs::read_to_string(p).expect("boss");
    let s = mold::Settings {
        process: process.into(),
        material: material.into(),
        ..mold::Settings::default()
    };
    moldability_plugin::check(&part, &s, &["Box".to_string()], &[]).expect("check")
}

#[test]
fn each_step_has_a_line_and_a_click_opens_one() {
    for (process, material) in [
        ("gravity-sand", "aluminium-a356"),
        ("gravity-permanent", "aluminium-a356"),
        ("zamak-gravity", "zamak-3"),
    ] {
        let mut panel = checked(process, material).panel;
        let shut = table(&panel.cells(), "pour");
        let steps = panel.pour.advice.clone().expect("advice").steps;
        for k in 0..steps.len() {
            let head = format!("+ {}. ", k + 1);
            assert!(shut.values().any(|(_, t)| t.starts_with(&head)), "{head}");
            assert!(panel.pour.press(k));
            // A press survives the file that keeps the panel.
            let kept = parse(&serde_json::to_vec(&panel).expect("json")).expect("a panel");
            let open = table(&kept.cells(), "pour");
            assert!(open.len() > shut.len());
            let text: Vec<&str> = open.values().map(|(_, t)| t.as_str()).collect();
            let more = steps[k].more.split_whitespace().collect::<Vec<_>>();
            assert!(text.join(" ").contains(&more.join(" ")), "{text:?}");
            assert!(text.iter().all(|t| t.chars().count() <= WIDTH), "{text:?}");
            // Only one step is open, and a row's id names its step and no face.
            assert_eq!(text.iter().filter(|t| t.starts_with("- ")).count(), 1);
            let mut ids: Vec<&str> = open.values().map(|(id, _)| id.as_str()).collect();
            ids.retain(|id| *id != NONE_ROW);
            assert!(
                ids.iter()
                    .all(|id| step(id).is_some_and(|k| k < steps.len()))
            );
            assert!(ids.iter().all(|id| parse_row(id).is_err()));
            let n = ids.len();
            ids.sort_unstable();
            ids.dedup();
            assert_eq!(ids.len(), n);
        }
        let last = steps.len() - 1;
        assert!(!panel.pour.press(last), "a second click closes it");
        assert_eq!(table(&panel.cells(), "pour"), shut);
        assert!(!panel.pour.press(steps.len()), "no such step");
    }
}

#[test]
fn no_step_has_its_number_on_a_row_of_its_own_in_any_language() {
    for (lang, _) in moldability_plugin::text::LANGUAGES {
        machinability::text::with_language(lang, || {
            for process in ["gravity-sand", "gravity-permanent"] {
                let shown = moldability_plugin::pour::Shown::of(process).expect("shown");
                for (_, text) in shown.rows() {
                    assert!(text.chars().count() <= WIDTH, "{lang}: {text}");
                    let bare = |c: char| "+-. ".contains(c) || c.is_ascii_digit();
                    assert!(!text.chars().all(bare), "{lang}: {text}");
                }
            }
        });
    }
}

#[test]
fn the_place_in_a_video_stands_whole_in_the_open_step() {
    let mut panel = checked("gravity-sand", "aluminium-a356").panel;
    let steps = panel.pour.advice.clone().expect("advice").steps;
    let mut seen = 0;
    for (k, s) in steps.iter().enumerate() {
        panel.pour.open = Some(k);
        let rows = table(&panel.cells(), "pour");
        for url in s.sources.iter().filter_map(|x| x.url.as_ref()) {
            let bare = url.trim_start_matches("https://");
            if bare.starts_with("youtu.be/") {
                assert!(rows.values().any(|(_, t)| t == bare), "{url}");
                seen += 1;
            }
        }
    }
    assert!(seen > 5);
}

#[test]
fn another_process_has_one_line_and_its_reply_none() {
    for (process, material) in [("injection", "pp"), ("gravity-plaster", "aluminium-a356")] {
        let c = checked(process, material);
        let rows = table(&c.cells(), "pour");
        assert!(rows.values().all(|(id, _)| id == NONE_ROW), "{process}");
        assert!(rows[&0].1.starts_with("Only for casting"), "{process}");
        assert!(c.reply.get("pour").is_none(), "{process}");
    }
    let reply = checked("gravity-sand", "aluminium-a356").reply;
    assert_eq!(reply["pour"]["steps"][0]["safety"], true);
}

#[test]
fn a_panel_that_an_older_version_kept_still_opens() {
    let panel = checked("gravity-sand", "aluminium-a356").panel;
    let mut old = serde_json::to_value(&panel).expect("json");
    old.as_object_mut().expect("object").remove("pour");
    let kept = parse(old.to_string().as_bytes()).expect("a panel");
    assert!(kept.pour.advice.is_none());
}

#[test]
fn only_a_row_of_the_advice_names_a_step() {
    assert_eq!(step("pour|3|1"), Some(3));
    for other in ["3|0.4|1", "pour", "pour|x", NONE_ROW] {
        assert_eq!(step(other), None, "{other}");
    }
}

#[test]
fn without_a_check_the_tab_says_which_processes_it_is_for() {
    use moldability_plugin::kept::first_cells;
    let rows = table(&first_cells(&Default::default(), None), "pour");
    assert!(rows[&0].1.starts_with("Only for casting"), "{rows:?}");
}

/// A check that did not finish: the tab Pour gives the reason and the doing, as the other tabs do
/// (CamCraftLabs#1512).
#[test]
fn a_failed_check_gives_the_pour_tab_its_reason() {
    use moldability_plugin::kept::failed_cells;
    let rows = table(&failed_cells("No.", "Do this."), "pour");
    let texts: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
    assert!(texts.contains(&"No."), "{texts:?}");
    assert!(texts.contains(&"Do this."), "{texts:?}");
}
