//! One face that cannot be read does not take the rating of the part away (MACH-FACE-UNREAD,
//! CamCraftLabs#1630): the others are rated, and the report names the face and says that it is not
//! checked. What measures or changes a part still refuses it.
//! Provenance: our own tests and test geometry.

#[allow(dead_code)] // the other test files use the rest
mod stepgen;

use machinability::brep::UNREAD;
use machinability::{Settings, analyze};
use machinability_web::{analyze_json, step};
use serde_json::Value;

const RULE: &str = "MACH-FACE-UNREAD";
const TOP: [f64; 4] = [20.0, 24.0, 20.0, 24.0];

/// The block whose top lies 3 mm off its own edges.
fn torn() -> String {
    stepgen::saddle_block(TOP, 3.0)
}

/// The block whose top is an offset of its patch, a kind of surface that the reader does not take.
fn offset() -> String {
    let text = stepgen::saddle_block(TOP, 0.0);
    let line = text.lines().find(|l| l.contains("B_SPLINE_SURFACE"));
    let (patch, _) = line.and_then(|l| l.split_once('=')).expect("patch");
    let face = format!(",{patch},.T.)");
    assert!(text.contains(&face));
    let other = format!("DATA;\n#9001=OFFSET_SURFACE('',{patch},0.0,.F.);");
    text.replace(&face, ",#9001,.T.)")
        .replacen("DATA;", &other, 1)
}

#[test]
fn the_other_faces_are_rated_and_the_report_names_the_one_that_is_not() {
    for (what, text) in [("torn", torn()), ("offset", offset())] {
        let b = step::read_to_rate(&text).expect(what);
        let kinds: Vec<&str> = b.faces.iter().map(|f| f.kind.as_str()).collect();
        assert_eq!(kinds, [UNREAD, "plane", "plane", "plane", "plane", "plane"]);
        assert!(b.volume > 40.0 * 30.0 * 20.0 && b.volume < 40.0 * 30.0 * 27.1);
        let a = analyze("block", &b, &Settings::default()).expect("analyze");
        let named = a.report.findings.iter().zip(&a.marks);
        let named: Vec<_> = named.filter(|(_, m)| m.faces.contains(&0)).collect();
        assert_eq!(named.len(), 1, "{what}: {:?}", a.report.findings);
        let (f, _) = named[0];
        assert_eq!(f.rule_id, "MACH-FACE-UNREAD");
        assert!(f.what.contains("not checked"), "{}", f.what);
        f.validate().expect("complete finding");
        // No score at all: nobody knows the whole part.
        assert!(a.score.is_nan() && a.unread == [0], "{what}: {}", a.score);
    }
}

#[test]
fn the_page_rates_it_too() {
    let v: Value = serde_json::from_str(&analyze_json("block.step", &torn(), "{}")).expect("json");
    assert!(v.get("error").is_none(), "{v}");
    assert!(v.to_string().contains("MACH-FACE-UNREAD"));
}

#[test]
fn what_measures_or_changes_a_part_refuses_it_and_names_the_face() {
    let e = step::read(&torn()).expect_err("torn");
    assert!(e.contains("face 0"), "{e}");
    let e = step::read(&offset()).expect_err("offset");
    assert!(e.to_lowercase().contains("offset"), "{e}");
}

#[test]
fn a_part_with_no_face_that_can_be_read_is_an_error() {
    let text = stepgen::domes(0, 20.0, 5.0, true);
    let only = text.replace("PLANE(", "OFFSET_SURFACE(");
    assert!(step::read_to_rate(&only).is_err());
}

/// The corner between two walls and the crossing holes of our own parts, with one of the faces unread:
/// nobody can say what is there, so the part is not "easy", and the reason says that a check beside the
/// face can be incomplete. The findings on the other faces stay.
#[test]
fn a_finding_beside_an_unread_face_leaves_no_easy_part() {
    for (part, faces) in [("thick_outline", &[5, 6][..]), ("turned_pin", &[7])] {
        let dir = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/machinability/other-ways"
        );
        let text = std::fs::read_to_string(format!("{dir}/{part}.step")).expect(part);
        let analyzed = |text: &str| {
            let b = step::read_to_rate(text).expect(part);
            analyze(part, &b, &Settings::default()).expect(part)
        };
        let whole = analyzed(&text);
        let kept = |a: &machinability::Analysis, out: usize| -> Vec<Vec<usize>> {
            let marks = a.marks.iter().filter(|m| !m.faces.contains(&out));
            let corners = marks.filter(|m| m.rule_id == "MACH-SHARP-CORNER");
            corners.map(|m| m.faces.clone()).collect()
        };
        for &k in faces {
            let hurt = stepgen::damage::damage(&text, k, stepgen::damage::Damage::Offset, 900_001);
            let a = analyzed(&hurt);
            assert_eq!(a.unread, [k], "{part}");
            assert!(a.score.is_nan() && !a.verdict.contains("easy"), "{part}");
            let own = a.report.findings.iter().find(|f| f.rule_id == RULE);
            let why = &own.expect("finding").why.text;
            assert!(why.contains("beside it can be incomplete"), "{why}");
            assert_eq!(kept(&a, k), kept(&whole, k), "{part} {k}");
        }
    }
}

/// Each form of the report says that there is no number and why, in each language.
#[test]
fn no_report_has_a_number_of_the_whole_part() {
    use machinability::text::{full_stop, with_language};
    let b = step::read_to_rate(&offset()).expect("read");
    for code in ["en", "de", "ja", "ar", "zh-CN"] {
        with_language(code, || {
            let a = analyze("block", &b, &Settings::default()).expect("analyze");
            let options = machinability::textout::Options::default();
            let shop = machinability::shop::report(&a, &machinability::shop::face_numbers(&a));
            for (what, text) in [
                ("page", machinability::page::html(&b, &a)),
                ("text", machinability::textout::text(&a, options)),
                ("markdown", machinability::textout::markdown(&a, options)),
                ("shop", shop.to_markdown()),
            ] {
                assert!(!text.contains("NaN"), "{code} {what}: {text}");
            }
            assert!(a.setups_text.contains('0'), "{}", a.setups_text);
            assert!(!a.setups_text.ends_with(full_stop()), "{}", a.setups_text);
        });
    }
}
