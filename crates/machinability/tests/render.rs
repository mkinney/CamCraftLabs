//! The picture and the page for every test part: one numbered dot for each finding, marked faces
//! coloured by severity, every view works, and the page lists every finding with its citation.

mod common;

use common::{data, expected};
use machinability::render::{View, colour, esc, hex, svg};
use machinability::{Settings, analyze_with_brep, page};

#[test]
fn every_part_has_a_dot_for_each_finding_and_a_page_that_lists_them() {
    let exp = expected();
    for name in exp["parts"].as_object().expect("parts").keys() {
        let path = data(&format!("parts/{name}.brep.json"));
        let (b, a) = analyze_with_brep(&path, &Settings::default()).expect("analysis");
        let n = a.report.findings.len();
        for v in [
            "iso", "iso-back", "top", "bottom", "front", "back", "left", "right",
        ] {
            let s = svg(&b, &a, View::parse(v).expect("view"));
            assert!(
                s.starts_with("<svg") && s.trim_end().ends_with("</svg>"),
                "{name} {v}"
            );
            assert_eq!(s.matches("<circle").count(), n, "{name} {v}: dots");
            assert!(s.contains("<polygon"), "{name} {v}: surface drawn");
        }
        let p = page::html(&b, &a);
        assert_eq!(
            p.matches(r#"<li class="f""#).count(),
            n,
            "{name}: findings in the page"
        );
        for f in &a.report.findings {
            assert!(p.contains(&esc(&f.rule_id)), "{name}: {}", f.rule_id);
        }
        assert!(p.contains("Content-Security-Policy") && !p.contains("<script"));
        // The only address in the page is the SVG namespace name, which is not a request.
        assert_eq!(
            p.matches("http://").count(),
            p.matches("http://www.w3.org/2000/svg").count()
        );
    }
}

#[test]
fn a_marked_face_is_coloured_and_a_clean_part_is_grey() {
    let (b, a) = analyze_with_brep(&data("parts/undercut.brep.json"), &Settings::default())
        .expect("analysis");
    // The dot of an undercut finding has the colour of its severity.
    let f = &a.report.findings[0];
    let dot = hex(colour(f.severity));
    let s = svg(&b, &a, View::Iso);
    assert!(s.contains(&format!(r##"r="10" fill="{dot}""##)));
    let (b, a) =
        analyze_with_brep(&data("parts/clean.brep.json"), &Settings::default()).expect("analysis");
    let s = svg(&b, &a, View::Iso);
    assert!(!s.contains("<circle"));
    // Every polygon fill of a clean part is a grey: r = g = b.
    for fill in s.split(r#"fill=""#).skip(2) {
        let c = &fill[1..7];
        assert!(c[0..2] == c[2..4] && c[2..4] == c[4..6], "grey {c}");
    }
}

#[test]
fn unknown_view_is_an_error() {
    assert!(View::parse("sideways").is_err());
    assert_eq!(View::parse(" TOP ").expect("view"), View::Top);
}
