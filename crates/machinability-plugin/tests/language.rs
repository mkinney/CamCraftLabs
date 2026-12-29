//! A kept panel stays in the language that it was made in (CamCraftLabs#1504): every tab and the lines
//! above the lists are the same whatever the Settings say by then, and the run that saves a language
//! speaks it already.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::Settings;
use machinability::text::with_language;
use machinability_plugin::fixarea;
use machinability_plugin::language::{language_of, of_run, with_tag};
use machinability_plugin::list::{FIXABLE, Saved, parse_saved};
use machinability_plugin::make_it::{self, clicked};
use machinability_plugin::options::PANEL;
use machinability_plugin::report::{Cell, screen};
use machinability_plugin::steps::{NEXT, OTHER, WHY};
use machinability_plugin::text::{t, tf};
use machinability_plugin::{failure::Plain, rated, saved, unrated};
use serde_json::{Value, json};

/// The language that the panel is made in, and the one of the Settings at the click.
const PAIRS: [(&str, &str); 4] = [("en", "de"), ("de", "en"), ("en", "ja"), ("hu", "de")];
const TABS: [&str; 7] = [
    "summary", "status", "say-fix", "step", "say-all", "findings", "make",
];

/// The panel of a rating in `language`, read back as the work folder keeps it.
fn panel(name: &str, page: bool, language: &str) -> Saved {
    let path = format!(
        "{}/../../data/machinability/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let made = with_language(language, || {
        let s = Settings::default();
        let rated = machinability_plugin::rate(&step, &s, &["Part".into()], &[]);
        let mut p = Saved::new(rated.expect("rate").model, t("status.rated"));
        if page {
            let (answers, _) = make_it::answers(&json!({})).expect("answers");
            let sheet = make_it::sheet(&step, "Part", &s, &answers).expect("sheet");
            p.model.make_it = Some(make_it::tab(&sheet));
        }
        p
    });
    let back = parse_saved(&serde_json::to_vec(&made).expect("json"));
    assert_eq!(back, Ok(Some(made.clone())));
    made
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
fn clicks(p: &Saved) -> Vec<(String, Saved)> {
    let after = |change: &dyn Fn(&mut Saved)| {
        let mut p = p.clone();
        change(&mut p);
        p
    };
    let press = |entry: &'static str| {
        after(&|p| {
            if let Some(steps) = p.model.steps.as_mut() {
                let _ = steps.press(entry);
            }
        })
    };
    let mut out = vec![
        ("as it was".into(), p.clone()),
        ("Next".into(), press(NEXT)),
        ("Why?".into(), press(WHY)),
        ("Other way".into(), press(OTHER)),
        ("Show all".into(), after(&|p| p.view.all = true)),
        (
            "a changed design".into(),
            after(&|p| {
                if let Some(steps) = p.model.steps.as_mut() {
                    steps.old = true;
                }
            }),
        ),
        (
            "a line of Make it".into(),
            after(&|p| p.model.make_it = p.model.make_it.as_ref().map(|tab| clicked(tab, 1))),
        ),
    ];
    for rule in &p.model.rules {
        let id = rule.id.clone();
        out.push((
            format!("the row of {}", rule.rule_id),
            after(&|p| p.chosen = Some(id.clone())),
        ));
    }
    out
}

#[test]
fn every_tab_stays_in_the_language_of_its_rating() {
    for (name, page) in [
        ("solidcraft/machinability_demo", false),
        ("make-it/bracket", true),
    ] {
        for (made, now) in PAIRS {
            for (click, p) in clicks(&panel(name, page, made)) {
                let what = format!("{name}, {made} clicked in {now}, {click}");
                let own = with_language(made, || screen(&p));
                let drawn = with_language(now, || screen(&p));
                for tab in TABS {
                    assert!(!rows(&own, tab).is_empty(), "{what}: {tab}");
                    assert_eq!(rows(&drawn, tab), rows(&own, tab), "{what}: {tab}");
                }
                assert_eq!(drawn, own, "{what}");
                let said = with_language(made, || fixarea::chosen(&p));
                assert_eq!(with_language(now, || fixarea::chosen(&p)), said, "{what}");
            }
        }
    }
}

/// A long reason is cut short above the list by its start, which is a text of the panel's language.
#[test]
fn a_long_reason_is_cut_short_in_the_language_of_the_panel() {
    let long = "x".repeat(20) + &" the wall is narrow".repeat(12);
    for (made, now) in PAIRS {
        let mut p = panel("solidcraft/machinability_demo", false, made);
        let whole = with_language(made, || tf("step.blocked", &[("why", &long)]));
        for row in &mut p.model.on.as_mut().expect("on").rows {
            row.ways.clear();
            row.why = Some(whole.clone());
        }
        let rule = p.model.rules.iter().find(|r| r.rule_id == FIXABLE);
        p.chosen = Some(rule.expect("corners").id.clone());
        let cells = with_language(now, || screen(&p));
        let above = rows(&cells, "say-all").join(" ");
        assert!(!above.contains("narrow"), "{made} in {now}: {above}");
    }
}

/// A version before the setting knew only English.
#[test]
fn a_panel_of_an_older_version_is_english() {
    let p = panel("solidcraft/machinability_demo", false, "en");
    let mut old = serde_json::to_value(&p).expect("json");
    old.as_object_mut().expect("object").remove("language");
    let old = parse_saved(old.to_string().as_bytes()).expect("reads");
    let old = old.expect("a panel");
    assert_eq!(with_language("de", || screen(&old)), screen(&p));
}

/// Each design has a panel of its own, so the language of a click is that of the open design's rating.
#[test]
fn each_design_keeps_the_language_of_its_rating() {
    let token = |id: &str| json!({"document_id": id, "revision": "r1"});
    let rate = |all: Option<&Value>, id: &str, language: &str| {
        let record = with_language(language, || rated::record(&token(id), None, "x"));
        rated::with_rating(all, &token(id), record)
    };
    let all = rate(None, "a", "en");
    let all = rate(Some(&all), "b", "de");
    let of = |all: &Value, id: &str| rated::language(Some(all), &token(id));
    assert_eq!(of(&all, "a").as_deref(), Some("en"));
    assert_eq!(of(&all, "b").as_deref(), Some("de"));
    assert_eq!(of(&all, "c"), None);
    assert_eq!(rated::language(None, &token("a")), None);
    let old = json!({"order": ["a"], "designs": {"a": {"status": "Rated."}}});
    assert_eq!(of(&old, "a").as_deref(), Some("en"));
    let failed = rated::with_rating(Some(&all), &token("b"), Value::Null);
    assert_eq!(of(&failed, "b"), None);
}

/// What the last press said on a design without a rating, drawn again by the listener.
#[test]
fn the_first_page_stays_in_the_language_of_what_it_says() {
    let token = json!({"document_id": "a", "revision": "r1"});
    let why = Plain {
        problem: "P.".into(),
        todo: "T.".into(),
    };
    for (made, now) in PAIRS {
        for said in [
            with_language(made, || unrated::said(&token, "S.", None, None)),
            with_language(made, || unrated::failed(&token, &why, None)),
        ] {
            let draw = || unrated::unrated(Some(&said), &token, || None, "none");
            assert_eq!(with_language(now, draw), with_language(made, draw));
        }
    }
}

#[test]
fn a_rating_speaks_what_it_saves_and_a_click_what_the_panel_speaks() {
    let run = |entry: &str, params: Value, panel: Option<&str>| {
        let panel = panel.map(String::from);
        of_run(entry, &params.to_string(), || "de".into(), || panel)
    };
    let press = json!({"panel": PANEL, "event": "press"});
    // The run that saves a language is in it.
    assert_eq!(run("rate", json!({"language": "ja"}), Some("en")), "ja");
    assert_eq!(run("rate", json!({"language": "en"}), Some("de")), "en");
    assert_eq!(run("rate", json!({"language": "xx"}), None), "en");
    // Another rating is in the saved one, whatever the panel is in.
    for params in [press.clone(), json!({}), json!({"directions": "6"})] {
        for entry in ["rate", "report-save", "make-it"] {
            assert_eq!(run(entry, params.clone(), Some("en")), "de", "{params}");
        }
    }
    // A press that names a language saves nothing.
    let mut odd = press.clone();
    odd["language"] = json!("ja");
    assert_eq!(run("rate", odd, Some("en")), "de");
    // Every other run is in the language of the panel, and in the saved one without a panel.
    for entry in [
        "show",
        "show-all",
        "fix",
        "fix-row",
        "fix-like",
        "fix-all",
        "step-back",
        "step-next",
        "step-why",
        "step-other",
        "tap-confirm",
        "show-jaws",
        "log-save",
        "set-intent",
        "changed",
    ] {
        assert_eq!(run(entry, press.clone(), Some("en")), "en", "{entry}");
        assert_eq!(run(entry, press.clone(), None), "de", "{entry}");
    }
}

#[test]
fn the_language_is_the_users_and_not_a_setting_of_the_part() {
    let brass = json!({"material": "brass-360"});
    let kept = with_language("de", || with_tag(brass.clone()));
    assert_eq!(kept, json!({"material": "brass-360", "language": "de"}));
    assert_eq!(with_tag(brass.clone()), brass);
    let given = json!({"language": "en"});
    assert_eq!(with_language("de", || with_tag(given.clone())), given);
    assert_eq!(language_of(&json!({"language": "zh-cn"})), Some("zh-cn"));
    assert_eq!(language_of(&brass), None);
}

/// Whether **Fix chosen** still works without a panel that reads is known from the row, not from the
/// sentence that says so.
#[test]
fn a_place_still_fixes_by_its_row() {
    for (row, fixes) in [("3|0.1,0.2", true), ("g3|0.1", false), ("r1|0.1", false)] {
        assert_eq!(saved::still_fixes(row), fixes, "{row}");
        let said = saved::click_status(row, "why") == t("status.place_still_fixes");
        assert_eq!(said, fixes, "{row}");
    }
}

/// The host calls, which only the component has: the run's language is chosen before anything else, and
/// each drawing from the first row notes its own.
#[test]
fn the_component_asks_for_the_language_first_and_notes_what_it_draws() {
    let component = include_str!("../src/component.rs");
    let call = "with_language(&language::of_run(&entry, &params), || {";
    assert_eq!(component.matches(call).count(), 1);
    for source in [component, include_str!("../src/component/tell.rs")] {
        for after in source.split("ui::clear_data(PANEL)?;").skip(1) {
            let next = after.trim_start();
            assert!(next.starts_with("language::note_drawn()?;"), "{next:.60}");
        }
    }
}
