//! A kept panel stays in the language that it was made in (CamCraftLabs#1504): every tab, the lines above
//! the lists and the listener's record are the same whatever the Settings say by then, and the run
//! that saves a language speaks it already.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::text::with_language;
use moldability_plugin::kept::{Failed, Kept, parse, unchecked_cells};
use moldability_plugin::language::{language_of, of_run, same_check, with_tag};
use moldability_plugin::steps::{NEXT, OTHER, WHY};
use moldability_plugin::text::{LANGUAGES, t};
use moldability_plugin::{mold_tab, options};
use plugin_panel::Cell;
use serde_json::{Value, json};

/// The language that the panel is made in, and the one of the Settings at the click.
const PAIRS: [(&str, &str); 4] = [("en", "de"), ("de", "en"), ("en", "ja"), ("hu", "de")];
const TABS: [&str; 9] = [
    "summary", "status", "say-fix", "step", "say-all", "findings", "say-mold", "mold", "pour",
];

/// The panel of a check in `language`, read back as the work folder keeps it.
fn panel(name: &str, values: &Value, language: &str) -> Kept {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let made = with_language(language, || {
        let s = options::settings(values).expect("settings");
        let checked = moldability_plugin::check(&step, &s, &["Body1".to_string()], &[]);
        let mut p = checked.expect("check").panel;
        let missing = mold_tab::missing(&s, options::machine(values), None, 1, 0);
        p.mold_ready = missing.is_empty();
        p.mold = mold_tab::tab(&s.process, missing, None);
        p
    });
    let back = parse(&serde_json::to_vec(&made).expect("json")).expect("reads");
    assert_eq!(back, made);
    back
}

/// The rows of the table or list `bind`.
fn rows(cells: &[(String, Cell)], bind: &str) -> Vec<String> {
    let start = format!("/{bind}/");
    let of_bind = cells.iter().filter_map(|(p, c)| match c {
        Cell::Text(t) if p.starts_with(&start) && !p.ends_with("/id") => Some(t.clone()),
        _ => None,
    });
    of_bind.collect()
}

/// The panel after each click that draws it again.
fn clicks(p: &Kept) -> Vec<(&'static str, Kept)> {
    let after = |change: &dyn Fn(&mut Kept)| {
        let mut p = p.clone();
        change(&mut p);
        p
    };
    vec![
        ("as it was", p.clone()),
        ("Next", after(&|p| _ = p.steps.press(NEXT))),
        ("Why?", after(&|p| _ = p.steps.press(WHY))),
        ("Other way", after(&|p| _ = p.steps.press(OTHER))),
        ("Show all", after(&|p| p.all = true)),
        ("a line of All", after(&|p| p.chosen = Some(0))),
        ("a line of Mold", after(&|p| p.mold.open = Some(3))),
        ("a line of Pour", after(&|p| _ = p.pour.press(0))),
    ]
}

#[test]
fn every_tab_stays_in_the_language_of_its_check() {
    let ready = json!({"machine": "pim-150a", "material": "ps"});
    let sand = json!({"process": "gravity-sand", "material": "aluminium-a356"});
    let parts = [
        ("draft", json!({})),
        ("clean", json!({})),
        ("boss", ready),
        ("clean", sand),
    ];
    for (name, values) in parts {
        for (made, now) in PAIRS {
            for (click, p) in clicks(&panel(name, &values, made)) {
                let what = format!("{name}, {made} clicked in {now}, {click}");
                let own = with_language(made, || p.cells());
                let drawn = with_language(now, || p.cells());
                for tab in TABS {
                    assert!(!rows(&own, tab).is_empty(), "{what}: {tab}");
                    assert_eq!(rows(&drawn, tab), rows(&own, tab), "{what}: {tab}");
                }
                assert_eq!(drawn, own, "{what}");
                assert_eq!(
                    with_language(now, || p.say()),
                    with_language(made, || p.say())
                );
                let token = json!({"document_id": "a", "revision": "r1"});
                let record = || p.record(&token, Some("shape".into()));
                let own = with_language(made, record);
                assert!(own.is_some());
                assert_eq!(with_language(now, record), own, "{what}");
            }
        }
    }
}

/// The case of the review: the whole tab stood above the list, with the Undo of a mold that nobody made.
#[test]
fn only_what_is_missing_stands_above_the_list_of_the_tab_mold() {
    for (made, now) in PAIRS {
        let p = panel("draft", &json!({}), made);
        let own = with_language(made, || {
            format!("{} {}", t("mold.missing"), t("mold.machine"))
        });
        let cells = with_language(now, || p.cells());
        assert_eq!(
            p.say()[2],
            std::slice::from_ref(&own),
            "{made} clicked in {now}"
        );
        let undo = with_language(made, || t("make.about.undo"));
        assert!(!rows(&cells, "say-mold").join(" ").contains(undo));
        // Not only because the panel knows its language: no line is found by its text.
        let said = with_language(now, || mold_tab::say(&p.mold, false));
        assert_eq!(said, own, "{made} read in {now}");
    }
    let p = panel("draft", &json!({}), "en");
    let cells = with_language("de", || p.cells());
    assert_eq!(rows(&cells, "say-mold").len(), 4);
}

#[test]
fn the_lines_above_the_steps_are_found_in_every_language_and_process() {
    for tag in LANGUAGES.iter().map(|(tag, _)| *tag).chain(["en"]) {
        for (process, missing) in [
            ("injection", vec![]),
            ("injection", vec!["one"]),
            ("injection", vec!["one", "two"]),
            ("rubber", vec!["one"]),
            ("rotational", vec!["one"]),
        ] {
            let lines = missing
                .iter()
                .map(|x| plugin_panel::lines::TabLine::new(*x, "why"));
            let tab = with_language(tag, || mold_tab::tab(process, lines.collect(), None));
            let mut want = missing;
            if !want.is_empty() {
                want.insert(0, with_language(tag, || t("mold.missing")));
            }
            assert_eq!(
                mold_tab::say(&tab, false),
                want.join(" "),
                "{tag} {process}"
            );
        }
    }
}

/// A second refusal takes the place of the first one, whatever language each was said in.
#[test]
fn a_second_refusal_replaces_one_in_another_language() {
    let ready = json!({"machine": "pim-150a", "material": "ps"});
    for (first, second) in PAIRS {
        let mut p = panel("boss", &ready, first);
        let before = p.mold.lines.len();
        with_language(first, || mold_tab::told(&mut p.mold, "Too small."));
        with_language(second, || mold_tab::told(&mut p.mold, "Too large."));
        assert_eq!(p.mold.lines.len(), before + 1, "{first}, then {second}");
        assert_eq!(p.mold.lines[0].why.as_deref(), Some("Too large."));
        let head = with_language(second, || t("mold.told"));
        assert_eq!(mold_tab::say(&p.mold, false), head);
    }
}

/// A version before the setting knew only English.
#[test]
fn a_panel_of_an_older_version_is_english() {
    let p = panel("draft", &json!({}), "en");
    let mut old = serde_json::to_value(&p).expect("json");
    old.as_object_mut().expect("object").remove("language");
    let old = parse(old.to_string().as_bytes()).expect("reads");
    assert_eq!(with_language("de", || old.cells()), p.cells());
}

#[test]
fn a_check_speaks_what_it_saves_and_a_click_what_the_panel_speaks() {
    let run = |entry: &str, params: Value, panel: Option<&str>| {
        let panel = panel.map(String::from);
        of_run(entry, &params.to_string(), || "de".into(), || panel)
    };
    let press = json!({"panel": options::PANEL, "event": "press"});
    // The run that saves a language is in it.
    assert_eq!(run("check", json!({"language": "ja"}), Some("en")), "ja");
    assert_eq!(run("check", json!({"language": "en"}), Some("de")), "en");
    assert_eq!(run("check", json!({"language": "xx"}), None), "en");
    // Another check is in the saved one, whatever the panel is in.
    for params in [press.clone(), json!({}), json!({"material": "ps"})] {
        for entry in ["check", "export-report"] {
            assert_eq!(run(entry, params.clone(), Some("en")), "de", "{params}");
        }
    }
    // A press that names a language saves nothing.
    let mut odd = press.clone();
    odd["language"] = json!("ja");
    assert_eq!(run("check", odd, Some("en")), "de");
    // Every other run is in the language of the panel, and in the saved one without a panel.
    for entry in [
        "show",
        "show-all",
        "fix-draft",
        "fix-corners",
        "make-mold",
        "step-fix",
        "step-back",
        "step-next",
        "step-why",
        "step-other",
        "changed",
    ] {
        assert_eq!(run(entry, press.clone(), Some("en")), "en", "{entry}");
        assert_eq!(run(entry, press.clone(), None), "de", "{entry}");
    }
}

#[test]
fn the_language_is_the_users_and_not_a_setting_of_the_part() {
    let polystyrene = json!({"material": "ps"});
    let kept = with_language("de", || with_tag(polystyrene.clone()));
    assert_eq!(kept, json!({"material": "ps", "language": "de"}));
    assert_eq!(with_tag(polystyrene.clone()), polystyrene);
    let given = json!({"language": "en"});
    assert_eq!(with_language("de", || with_tag(given.clone())), given);
    assert_eq!(language_of(&json!({"language": "zh-CN"})), Some("zh-CN"));
    assert_eq!(language_of(&polystyrene), None);
    // Another language is no other check: Fix this still works on it.
    assert!(same_check(&kept, &polystyrene));
    assert!(!same_check(
        &kept,
        &json!({"material": "pp", "language": "de"})
    ));
}

/// A script's call with settings and no language: `language` gives `zh-cn`, the Settings have `zh-CN`.
#[test]
fn every_language_stays_when_a_call_names_none() {
    for (tag, _) in LANGUAGES {
        let kept = with_language(tag, || with_tag(json!({"material": "ps"})));
        assert_eq!(kept, json!({"material": "ps", "language": tag}));
        assert_eq!(language_of(&kept), Some(*tag));
        let lower = json!({"language": tag.to_lowercase()});
        assert_eq!(language_of(&lower), Some(*tag));
    }
}

/// Why a check failed, drawn again on its design after a check of another design in another language.
#[test]
fn the_page_of_a_failed_check_stays_in_the_language_of_its_reason() {
    let token = json!({"document_id": "a", "revision": "r1"});
    let other = json!({"document_id": "b", "revision": "r1"});
    let tab = mold_tab::top();
    // Wrapped rows: Japanese breaks a line without a space.
    let bare = |text: &str| text.replace(' ', "");
    let status = |cells: &[(String, Cell)]| bare(&rows(cells, "status").concat());
    for (made, now) in PAIRS {
        let failed = with_language(made, || Failed::new(&token, ("P.", "T."), None, &[]));
        let stored = serde_json::to_value(&failed).expect("json");
        let failed: Failed = serde_json::from_value(stored).expect("reads");
        for noted in [None, Some("")] {
            let draw = |on: &Value| unchecked_cells(Some(&failed), on, &tab, noted, None);
            let own = with_language(made, || draw(&token));
            let said = with_language(made, || bare(t("status.not_checked")));
            assert_eq!(status(&own), said, "{made}");
            assert_eq!(with_language(now, || draw(&token)), own, "{made} in {now}");
            // The first page of another design is in the language of the run.
            let first = with_language(now, || bare(t("status.not_checked_yet")));
            let page = with_language(now, || draw(&other));
            assert_eq!(status(&page), first, "{made} in {now}");
        }
    }
}

/// A version before the setting kept the reason alone: it was English.
#[test]
fn a_reason_of_an_older_version_is_english() {
    let old = json!({"design": "a", "problem": "P.", "todo": "T."});
    let old: Failed = serde_json::from_value(old).expect("reads");
    assert_eq!(old.language, "en");
}

/// The host calls, which only the component has: the run's language is chosen before anything else, and
/// each drawing from the first row notes its own.
#[test]
fn the_component_asks_for_the_language_first_and_notes_what_it_draws() {
    let component = include_str!("../src/component.rs");
    let call = "with_language(&language::of_run(&entry, &params), || {";
    assert_eq!(component.matches(call).count(), 1);
    let drawn = include_str!("../src/component/drawn.rs");
    let draw = drawn.split("pub(super) fn draw(").nth(1).expect("draw");
    let draw = draw.split("\n}\n").next().expect("its end");
    assert!(draw.contains("ui::clear_data(PANEL)?;\n    language::note_drawn()?;"));
}
