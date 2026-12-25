//! The shop report (CamCraftLabs#574): the part, settings and verdict at the top, the findings most
//! serious first with their faces and first fix, one line each, and nothing that breaks the
//! Markdown (a line break in a sentence, a `|` in a table cell).

use findings::{Finding, Location, MAX_FACES, Severity, ShopReport, Source, Suggestion, Why};

fn finding(rule: &str, severity: Severity, fix: Option<&str>) -> Finding {
    Finding {
        tool: "test".into(),
        rule_id: rule.into(),
        severity,
        what: format!("what of {rule}"),
        location: Location {
            detail: Some("face 1".into()),
            ..Location::default()
        },
        why: Why {
            text: "why".into(),
            measured: None,
            limit: None,
            source: Source {
                document: Some("our notes".into()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: fix
            .map(|f| Suggestion {
                fix: f.into(),
                trade_off: "trade".into(),
                confidence: Default::default(),
            })
            .into_iter()
            .collect(),
        no_safe_suggestion: fix.is_none().then(|| "the tool cannot tell".to_string()),
    }
}

fn settings() -> Vec<(String, String)> {
    vec![
        ("Material".into(), "pp".into()),
        ("Pull".into(), "+Z".into()),
    ]
}

#[test]
fn the_report_reads_part_settings_verdict_then_findings_most_serious_first() {
    let list = [
        finding("A-NOTE", Severity::Note, Some("Nothing to do.")),
        finding("B-FAIL", Severity::WillFail, Some("Open the slot.")),
    ];
    let faces = vec![
        vec!["face 3".to_string()],
        vec!["Body1 face 7".into(), "face 9".into()],
    ];
    let md = ShopReport::new(
        "Moldability",
        "box.step",
        "Score 80.",
        settings(),
        &list,
        &faces,
    )
    .to_markdown();
    let want = "# Moldability report: box.step

Score 80.

## Settings

| Setting | Value |
|---|---|
| Material | pp |
| Pull | +Z |

## Findings

2 findings, the most serious first.

1. **will fail** `B-FAIL`: what of B-FAIL
   - Faces: Body1 face 7, face 9
   - Fix: Open the slot.
2. **note** `A-NOTE`: what of A-NOTE
   - Faces: face 3
   - Fix: Nothing to do.
";
    assert_eq!(md, want);
}

#[test]
fn a_section_shows_between_the_settings_and_the_findings() {
    let list = [finding("F", Severity::Note, Some("Nothing to do."))];
    let mut r = ShopReport::new(
        "Machinability",
        "p.step",
        "Score 90.",
        settings(),
        &list,
        &[],
    );
    r.add_section("How to hold", vec!["top: a vise; or step jaws.".into()]);
    let md = r.to_markdown();
    let want = "# Machinability report: p.step

Score 90.

## Settings

| Setting | Value |
|---|---|
| Material | pp |
| Pull | +Z |

## How to hold

- top: a vise; or step jaws.

## Findings

1 finding, the most serious first.

1. **note** `F`: what of F
   - Faces: not named
   - Fix: Nothing to do.
";
    assert_eq!(md, want);
}

#[test]
fn a_closing_block_shows_after_the_findings() {
    let of = |list: &[Finding]| {
        let mut r = ShopReport::new("T", "p", "v", vec![], list, &[]);
        r.add_closing("Open", vec!["Is it\nso?".into()]);
        r.to_markdown()
    };
    let none = of(&[]);
    let end = "No findings.\n\n## Open\n\n- Is it so?\n";
    assert!(none.ends_with(end), "{none}");
    let one = of(&[finding("F", Severity::Note, Some("Nothing to do."))]);
    let end = "   - Fix: Nothing to do.\n\n## Open\n\n- Is it so?\n";
    assert!(one.ends_with(end), "{one}");
}

#[test]
fn a_part_with_no_findings_says_so() {
    let md = ShopReport::new(
        "Machinability",
        "p.step",
        "Score 100.",
        settings(),
        &[],
        &[],
    )
    .to_markdown();
    assert!(md.ends_with("## Findings\n\nNo findings.\n"), "{md}");
}

#[test]
fn a_finding_without_a_fix_says_why_and_one_without_faces_says_so() {
    let list = [finding("C", Severity::Costly, None)];
    let md = ShopReport::new("T", "p", "v", vec![], &list, &[]).to_markdown();
    assert!(md.contains("   - Faces: not named\n"), "{md}");
    assert!(
        md.contains("   - Fix: no safe fix: the tool cannot tell\n"),
        "{md}"
    );
}

#[test]
fn a_long_face_list_is_cut_and_counted() {
    let list = [finding("D", Severity::Costly, Some("Fix."))];
    let many: Vec<String> = (0..MAX_FACES + 5).map(|k| format!("face {k}")).collect();
    let md = ShopReport::new("T", "p", "v", vec![], &list, &[many]).to_markdown();
    let line = md
        .lines()
        .find(|l| l.contains("Faces:"))
        .expect("faces line");
    assert!(
        line.ends_with(&format!("face {} and 5 more", MAX_FACES - 1)),
        "{line}"
    );
}

#[test]
fn line_breaks_and_bars_do_not_break_the_markdown() {
    let mut f = finding("E", Severity::Unsafe, Some("Round it,\nthen check."));
    f.what = "two\nlines".into();
    let set = vec![("Setups".to_string(), "top | bottom\nfront".to_string())];
    let md = ShopReport::new("T", "a\nb", "v", set, &[f], &[]).to_markdown();
    assert!(md.starts_with("# T report: a b\n"), "{md}");
    assert!(md.contains("| Setups | top \\| bottom front |\n"), "{md}");
    assert!(md.contains("`E`: two lines\n"), "{md}");
    assert!(md.contains("   - Fix: Round it, then check.\n"), "{md}");
}

#[test]
fn the_part_name_drops_the_folder() {
    assert_eq!(findings::part_name("/some/folder/part.step"), "part.step");
    assert_eq!(findings::part_name("part.step"), "part.step");
    assert_eq!(findings::part_name("design"), "design");
}
