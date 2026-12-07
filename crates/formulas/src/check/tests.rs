use super::*;
use findings::{render_markdown, render_text};

/// CamCraft's function for each label (harness/camcraft-oracle/results.md).
fn camcraft_fn(label: &str) -> &'static str {
    match label {
        "scallop-ball-flat (inverse)" | "scallop-ball-flat (cusp left)" => {
            "motion::finishing3d::scallop_stepover"
        }
        "engagement-angle" => "motion::load::degrees_of_load",
        "engagement-angle (inverse)" => "motion::load::load_of_degrees",
        "mean-chip-thickness" => "tools::cutting::mean_chip",
        "chord-sagitta" => "geometry::profile_mesh::profile_chord_error",
        "spindle-speed-feed (n)" => "tools::cutting::rpm_for",
        _ => "tools::cutting::feed_for",
    }
}

fn seeded(label: &str) -> Comparison {
    Comparison {
        label: label.into(),
        camcraft_fn: camcraft_fn(label).into(),
        cases: 2604,
        max_rel: 0.1547,
        worst: "r=4.491, tol/r=0.4999".into(),
    }
}

#[test]
fn each_rule_has_a_seeded_case_with_all_fields() {
    assert_eq!(rule_ids().len(), LABELS.len());
    for label in LABELS {
        let f = finding(&seeded(label), AGREE)
            .expect("comparison")
            .unwrap_or_else(|| panic!("{label}: no finding"));
        f.validate().unwrap_or_else(|e| panic!("{e}"));
        assert!(f.rule_id.starts_with("FORMULA-"));
        assert!(!f.suggestions.is_empty(), "{label}: no suggestion");
        let text = render_text(&f);
        for part in [
            f.rule_id.as_str(),
            f.severity.label(),
            camcraft_fn(label),
            "worst input r=4.491",
            "why:",
            "measured: relative difference 1.547e-1 (worst of 2604 inputs); limit: 1e-9",
            "source:",
            "suggestion 1:",
            "trade-off:",
        ] {
            assert!(text.contains(part), "{label}: `{part}` missing in\n{text}");
        }
        assert!(render_markdown(std::slice::from_ref(&f)).contains(&f.rule_id));
    }
}

#[test]
fn rule_ids_are_unique_and_labels_match_the_table() {
    let ids = rule_ids();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len());
    for (r, l) in RULES.iter().zip(LABELS) {
        assert_eq!(r.label, l);
    }
}

#[test]
fn agreement_is_not_a_finding() {
    let mut c = seeded("chord-sagitta");
    c.max_rel = 2.277e-12;
    assert_eq!(finding(&c, AGREE), Ok(None));
    c.max_rel = AGREE;
    assert_eq!(finding(&c, AGREE), Ok(None));
    c.max_rel = AGREE * 2.0;
    assert!(matches!(finding(&c, AGREE), Ok(Some(_))));
}

#[test]
fn the_limit_is_printed_exactly() {
    let mut c = seeded("chord-sagitta");
    c.max_rel = 1.0;
    let f = finding(&c, 1.5e-9).expect("comparison").expect("finding");
    assert_eq!(f.why.limit.as_deref(), Some("1.5e-9"));
}

#[test]
fn a_comparison_that_could_not_be_made_is_an_error() {
    let mut c = seeded("chord-sagitta");
    c.max_rel = f64::NAN;
    assert!(finding(&c, AGREE).is_err());
    let mut c = seeded("chord-sagitta");
    c.cases = 0;
    assert!(finding(&c, AGREE).is_err());
    assert!(finding(&seeded("no-such-formula"), AGREE).is_err());
    assert!(findings(&[seeded("chord-sagitta"), seeded("nope")], AGREE).is_err());
}

#[test]
fn only_differing_comparisons_give_findings() {
    let mut ok = seeded("engagement-angle");
    ok.max_rel = 1.983e-16;
    let list = vec![seeded("scallop-ball-flat (inverse)"), ok];
    let out = findings(&list, AGREE).expect("findings");
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].rule_id, "FORMULA-SCALLOP-STEPOVER");
}

#[test]
fn the_report_round_trips_as_json() {
    let out = findings(&[seeded("mean-chip-thickness")], AGREE).expect("findings");
    let json = findings::Report::new(out).to_json().expect("json");
    assert!(findings::Report::from_json(&json).is_ok());
}

/// The README shows this rendering; the test keeps the two the same.
#[test]
fn readme_example_is_current() {
    let f = finding(&seeded("scallop-ball-flat (inverse)"), AGREE)
        .expect("comparison")
        .expect("finding");
    let text = render_text(&f);
    let readme = include_str!("../../../../README.md");
    assert!(
        readme.contains(text.trim_end()),
        "README example of the formula checks is out of date; it should be:\n{text}"
    );
}
