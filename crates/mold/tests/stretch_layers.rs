//! What the stretch is compared with (CamCraftLabs#961): a face coat and its backing, the maker's
//! stress at 100 % stretch, the share of the elongation at break, and a neck that asks for no
//! stretch, each with numbers worked by hand. The command is in stretch_layers_cli.rs. Provenance: our own parts and sums; the values of
//! the named silicones are those of data/mold/materials.json.

mod turned;

use findings::Severity;
use machinability::brep::Brep;
use mold::stretch::{Silicone, Stretch, StretchSettings, stretch};
use turned::turned;

const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

/// A post of 20 mm radius with a groove down to `r` between 11 and 19 mm: 20 / r - 1.
fn post(r: f64) -> Brep {
    let outline = [
        (0.0, 0.0),
        (20.0, 0.0),
        (20.0, 11.0),
        (r, 11.0),
        (r, 19.0),
        (20.0, 19.0),
        (20.0, 30.0),
        (0.0, 30.0),
    ];
    turned(&outline, |p| p)
}

fn layer(name: &str, elongation_pct: Option<f64>, modulus_100_psi: Option<f64>) -> Silicone {
    Silicone {
        name: name.into(),
        elongation_pct,
        source: "sheet A".into(),
        modulus_100_psi,
        modulus_source: "sheet B".into(),
        ..Default::default()
    }
}

fn check(b: &Brep, silicone: Option<Silicone>, backing: Option<Silicone>) -> Stretch {
    let rules = mold::rules::rules().expect("rules");
    let settings = StretchSettings {
        out: DOWN,
        silicone,
        backing,
        board: true,
    };
    stretch(&rules, b, &settings).expect("stretch")
}

/// The severity, the limit and the reason of the one finding.
fn finding(s: &Stretch) -> (Severity, String, String) {
    assert_eq!(s.report.findings.len(), 1, "{:?}", s.report);
    let f = &s.report.findings[0];
    f.validate().expect("a whole finding");
    let limit = f.why.limit.clone().expect("a limit");
    (f.severity, limit, f.why.text.clone())
}

#[test]
fn the_stress_at_100_per_cent_is_named_only_up_to_that_stretch() {
    // 20 / 16 - 1 = 25 %: under 100 %, so the stress is under the 80 psi of the sheet, which is
    // 80 x 0.00689476 = 0.55 MPa. 25 of 200 % is 12.5 %.
    let s = check(
        &post(16.0),
        Some(layer("soft", Some(200.0), Some(80.0))),
        None,
    );
    let (severity, limit, why) = finding(&s);
    assert_eq!(severity, Severity::Note);
    assert_eq!(s.necks[0].stress_under_psi, Some(80.0));
    assert_eq!(s.necks[0].backing_stress_under_psi, None);
    assert!(
        why.contains("of soft at 100 % stretch is 80.0 psi (0.55 MPa; sheet B)"),
        "{why}"
    );
    assert!(
        why.contains("At 25.0 % the stress is under that value"),
        "{why}"
    );
    assert!(
        why.contains("as long as the stress rises with the stretch"),
        "{why}"
    );
    assert!(
        limit.contains("200.0 % (soft; sheet A), and the stretch is 12.5 % of it"),
        "{limit}"
    );
    // 20 / 10 - 1 = 100 %: the value of the sheet itself.
    let s = check(
        &post(10.0),
        Some(layer("soft", Some(200.0), Some(80.0))),
        None,
    );
    let (_, limit, why) = finding(&s);
    assert_eq!(s.necks[0].stress_under_psi, Some(80.0));
    assert!(why.contains("and that is the stretch here"), "{why}");
    assert!(limit.contains("the stretch is 50.0 % of it"), "{limit}");
    // 20 / 5 - 1 = 300 %: past what the sheet covers, so no stress, and never 3 x 80 psi.
    let s = check(
        &post(5.0),
        Some(layer("soft", Some(400.0), Some(80.0))),
        None,
    );
    let (severity, limit, why) = finding(&s);
    assert_eq!(severity, Severity::Note);
    assert_eq!(s.necks[0].stress_under_psi, None);
    assert!(
        why.contains("does not reach as far as 300.0 %, so no stress is given"),
        "{why}"
    );
    assert!(
        !why.contains("240") && !why.contains("under that value"),
        "{why}"
    );
    assert!(limit.contains("the stretch is 75.0 % of it"), "{limit}");
    // No value on the sheet: no sentence on the stress.
    let s = check(&post(16.0), Some(layer("soft", Some(200.0), None)), None);
    assert!(!finding(&s).2.contains("psi"), "{:?}", s.report);
    assert_eq!(s.necks[0].stress_under_psi, None);
}

#[test]
fn each_layer_is_compared_with_its_own_elongation_and_the_lower_one_sets_the_limit() {
    // 25 % stretch. Face coat 300 %, backing 1000 %: 8.3 % and 2.5 % of them.
    let b = post(16.0);
    let face = || Some(layer("hard", Some(300.0), Some(200.0)));
    let back = || Some(layer("soft", Some(1000.0), Some(22.0)));
    let s = check(&b, face(), back());
    let (severity, limit, why) = finding(&s);
    assert_eq!(severity, Severity::Note);
    assert!(
        limit.contains("face coat: elongation at break 300.0 % (hard; sheet A)"),
        "{limit}"
    );
    assert!(
        limit.contains("the stretch is 8.3 % of it; backing: elongation"),
        "{limit}"
    );
    assert!(
        limit.contains("1000.0 % (soft; sheet A), and the stretch is 2.5 % of it"),
        "{limit}"
    );
    assert!(limit.contains("so the face coat sets the limit"), "{limit}");
    // 200 psi = 1.38 MPa and 22 psi = 0.15 MPa, each for its own layer.
    assert!(
        why.contains("the face coat (hard) at 100 % stretch is 200.0 psi (1.38 MPa"),
        "{why}"
    );
    assert!(
        why.contains("the backing (soft) at 100 % stretch is 22.0 psi (0.15 MPa"),
        "{why}"
    );
    let n = &s.necks[0];
    assert_eq!(
        (n.stress_under_psi, n.backing_stress_under_psi),
        (Some(200.0), Some(22.0))
    );
    // The layers the other way round: the backing is the lower one.
    let (severity, limit, _) = finding(&check(&b, back(), face()));
    assert_eq!(severity, Severity::Note);
    assert!(limit.contains("so the backing sets the limit"), "{limit}");
    // The same value in both.
    let (_, limit, _) = finding(&check(&b, face(), face()));
    assert!(limit.contains("the same elongation at break"), "{limit}");
    // 25 % is over 20 %: whichever layer has it, the mold tears, and that layer is named.
    for (face_pct, back_pct, sets) in [
        (20.0, 500.0, "so the face coat sets the limit"),
        (500.0, 20.0, "so the backing sets the limit"),
    ] {
        let face = layer("hard", Some(face_pct), None);
        let back = layer("soft", Some(back_pct), None);
        let (severity, limit, _) = finding(&check(&b, Some(face), Some(back)));
        assert_eq!(severity, Severity::WillFail, "{limit}");
        assert!(limit.contains(sets), "{limit}");
        // 25 of 20 % is 125 %, 25 of 500 % is 5 %.
        assert!(
            limit.contains("is 125.0 % of it: at or over where it breaks"),
            "{limit}"
        );
        assert!(limit.contains("is 5.0 % of it"), "{limit}");
        assert_eq!(limit.matches("at or over").count(), 1, "{limit}");
    }
}

#[test]
fn a_layer_with_no_elongation_is_said_to_be_missing_and_does_not_hide_the_other() {
    let b = post(16.0);
    let none = |name: &str| Some(layer(name, None, None));
    // The backing tears at 20 %; the face coat has no value.
    let s = check(&b, none("hard"), Some(layer("soft", Some(20.0), None)));
    let (severity, limit, _) = finding(&s);
    assert_eq!(severity, Severity::WillFail);
    assert!(
        limit.contains("face coat: no elongation at break is known for hard"),
        "{limit}"
    );
    assert!(
        limit.contains("is 125.0 % of it: at or over where it breaks"),
        "{limit}"
    );
    assert!(
        limit.contains("not known while a value is missing"),
        "{limit}"
    );
    // The face coat holds; the backing has no value, and its own option is named.
    let s = check(&b, Some(layer("hard", Some(300.0), None)), none("soft"));
    let (severity, limit, _) = finding(&s);
    assert_eq!(severity, Severity::Note);
    assert!(
        limit.contains("known for soft, so its stretch is compared with nothing"),
        "{limit}"
    );
    assert!(
        limit.contains("face coat: elongation at break 300.0 %"),
        "{limit}"
    );
    // A backing alone is the one silicone of the mold.
    let s = check(&b, None, Some(layer("soft", Some(20.0), Some(22.0))));
    let (severity, limit, _) = finding(&s);
    assert_eq!(severity, Severity::WillFail);
    assert!(
        limit.starts_with("elongation at break 20.0 % (soft; sheet A)"),
        "{limit}"
    );
    assert_eq!(s.necks[0].stress_under_psi, Some(22.0));
}

#[test]
fn a_value_with_no_source_says_so() {
    let bare = Silicone {
        name: "bare".into(),
        elongation_pct: Some(300.0),
        modulus_100_psi: Some(50.0),
        ..Default::default()
    };
    let (_, limit, why) = finding(&check(&post(16.0), Some(bare), None));
    assert!(
        limit.contains("300.0 % (bare; no source is named)"),
        "{limit}"
    );
    // 50 psi = 0.34 MPa.
    assert!(
        why.contains("50.0 psi (0.34 MPa; no source is named)"),
        "{why}"
    );
}

#[test]
fn a_neck_that_asks_for_no_stretch_has_a_sentence_of_its_own() {
    // Each section is the same circle of 10 mm radius, moved 0.2 mm to the side for each mm of
    // height: 8 mm over 40 mm. Held on one side, but the loop need not grow.
    let straight = [(0.0, 0.0), (10.0, 0.0), (10.0, 40.0), (0.0, 40.0)];
    let b = turned(&straight, |p| [p[0] + 0.2 * p[2], p[1], p[2]]);
    let s = check(&b, Some(layer("soft", Some(200.0), Some(80.0))), None);
    let (severity, limit, why) = finding(&s);
    let what = &s.report.findings[0].what;
    assert_eq!(severity, Severity::Note);
    assert!(
        what.contains("the silicone need not stretch to come straight off"),
        "{what}"
    );
    assert!(
        what.contains("by moving sideways, without getting longer"),
        "{what}"
    );
    assert!(
        !what.contains("0.0 %") && !what.contains("at least"),
        "{what}"
    );
    // The numbers stay: 0 % of a loop that is as long as what passes it, and the stress it is
    // under.
    let n = &s.necks[0];
    assert!(
        n.stretch_pct.abs() < 0.01 && (n.depth_mm - 8.0).abs() < 0.05,
        "{n:?}"
    );
    assert!((n.loop_mm - n.passes_mm).abs() < 0.01, "{n:?}");
    assert_eq!(n.stress_under_psi, Some(80.0));
    assert!(limit.contains("the stretch is 0.0 % of it"), "{limit}");
    assert!(!why.contains("psi"), "{why}");
}
