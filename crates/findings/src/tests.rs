use super::*;

fn sample() -> Finding {
    Finding {
        tool: "demo".into(),
        rule_id: "DEMO-01".into(),
        severity: Severity::WillFail,
        what: "G01 has no feed rate".into(),
        location: Location {
            file: Some("a.nc".into()),
            line: Some(4),
            block: Some("G01 X5.".into()),
            detail: None,
        },
        why: Why {
            text: "The control stops with an alarm.".into(),
            measured: Some("no F".into()),
            limit: Some("F > 0".into()),
            source: Source {
                document: Some("DOC".into()),
                page: Some(9),
                ncfact: None,
            },
        },
        suggestions: vec![Suggestion {
            fix: "Add F".into(),
            trade_off: "none".into(),
            confidence: Confidence::Sure,
        }],
        no_safe_suggestion: None,
    }
}

#[test]
fn a_full_finding_is_valid_and_renders_every_field() {
    let f = sample();
    f.validate().unwrap();
    let t = render_text(&f);
    for part in [
        "a.nc:4",
        "will fail",
        "DEMO-01",
        "G01 X5.",
        "alarm",
        "no F",
        "F > 0",
        "DOC p.9",
        "Add F",
        "none",
    ] {
        assert!(t.contains(part), "{part} missing in {t}");
    }
    let m = render_markdown(&[f]);
    for part in [
        "will fail",
        "DEMO-01",
        "`a.nc`",
        "line 4",
        "alarm",
        "DOC p.9",
        "Add F",
    ] {
        assert!(m.contains(part), "{part} missing in {m}");
    }
}

#[test]
fn each_missing_field_is_rejected() {
    type Change = fn(&mut Finding);
    let cases: [(&str, Change); 8] = [
        ("what", |f| f.what.clear()),
        ("why", |f| f.why.text.clear()),
        ("location", |f| f.location = Location::default()),
        ("source", |f| f.why.source = Source::default()),
        ("limit", |f| f.why.limit = None),
        ("suggestion", |f| f.suggestions.clear()),
        ("trade-off", |f| f.suggestions[0].trade_off.clear()),
        ("both", |f| f.no_safe_suggestion = Some("x".into())),
    ];
    for (name, change) in cases {
        let mut f = sample();
        change(&mut f);
        assert!(f.validate().is_err(), "{name} was accepted");
    }
}

#[test]
fn no_safe_suggestion_needs_a_reason_and_renders() {
    let mut f = sample();
    f.suggestions.clear();
    f.no_safe_suggestion = Some("depends on the part".into());
    f.validate().unwrap();
    assert!(render_text(&f).contains("no safe suggestion: depends on the part"));
}

#[test]
fn unsure_is_shown_and_markdown_sorts_by_severity() {
    let mut a = sample();
    a.suggestions[0].confidence = Confidence::Unsure;
    assert!(render_text(&a).contains("not sure"));
    let mut b = sample();
    b.rule_id = "DEMO-02".into();
    b.severity = Severity::Unsafe;
    let m = render_markdown(&[a, b]);
    assert!(m.find("DEMO-02").unwrap() < m.find("DEMO-01").unwrap());
    assert_eq!(render_markdown(&[]), "No findings.\n");
}

#[test]
fn json_round_trip_and_version_check() {
    let r = Report::new(vec![sample()]);
    let json = r.to_json().unwrap();
    assert_eq!(r, Report::from_json(&json).unwrap());
    assert!(json.contains("\"will_fail\""));
    let bad = json.replace("\"schema_version\": 1", "\"schema_version\": 9");
    assert!(Report::from_json(&bad).is_err());
}

#[test]
fn a_catalog_in_parts_is_one_table() {
    use crate::catalog::{Catalogs, Entries, count, join};
    const PARTS: &[Entries] = &[&[("a.one", "A"), ("b.two", "B")], &[], &[("c.three", "C")]];
    const ALL: [(&str, &str); count(PARTS)] = join(PARTS);
    let catalogs = |english| Catalogs {
        english,
        others: &[],
    };
    let good = catalogs(&ALL);
    assert_eq!(good.problems(), Vec::<String>::new());
    for (id, text) in [("a.one", "A"), ("b.two", "B"), ("c.three", "C")] {
        assert_eq!(good.text("en", id), text);
    }
    // Parts in the wrong order are a problem, not a text that is silently not found.
    const WRONG: [(&str, &str); 2] = join(&[&[("b.two", "B")], &[("a.one", "A")]]);
    assert_eq!(catalogs(&WRONG).problems().len(), 1);
}
