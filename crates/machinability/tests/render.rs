//! The picture and the page for every test part: one numbered dot for each finding, marked faces
//! coloured by severity, every view works, and the page lists every problem with its citation
//! and every place of a repeated problem (CamCraftLabs#263).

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
        // One card for each problem (group), with a place line for each finding of a larger group.
        assert_eq!(
            p.matches(r#"<li class="f "#).count(),
            a.groups.len(),
            "{name}: problems in the page"
        );
        let listed: usize = a
            .groups
            .iter()
            .filter(|g| g.count > 1)
            .map(|g| g.count)
            .sum();
        assert_eq!(
            p.matches(r#"<li class="p">"#).count(),
            listed,
            "{name}: places"
        );
        for f in &a.report.findings {
            assert!(p.contains(&esc(&f.rule_id)), "{name}: {}", f.rule_id);
        }
        assert!(p.contains("Content-Security-Policy") && !p.contains("<script"));
        // CamCraftLabs#1106: each text can get the marks of a right-to-left page.
        assert!(findings::bidi::unmarked(&p).is_empty(), "{name}: an entity");
        // Outside the source links (anchors, which a reader follows by choice), the only address
        // in the page is the SVG namespace name, which is not a request.
        let mut rest = p.as_str();
        let mut outside = String::new();
        while let Some(i) = rest.find("<a href=") {
            outside.push_str(&rest[..i]);
            rest = rest[i..].split_once("</a>").map_or("", |(_, r)| r);
        }
        outside.push_str(rest);
        assert_eq!(
            outside.matches("://").count(),
            outside.matches("http://www.w3.org/2000/svg").count(),
            "{name}: an address outside a link"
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

/// The fill of every polygon as (r, g, b).
fn polygon_fills(s: &str) -> Vec<(f64, f64, f64)> {
    s.lines()
        .filter(|l| l.starts_with("<polygon"))
        .filter_map(|l| {
            let c = l.split(r#"fill=""#).nth(1)?.get(1..7)?;
            let h = |i: usize| u8::from_str_radix(&c[i..i + 2], 16).ok().map(f64::from);
            Some((h(0)?, h(2)?, h(4)?))
        })
        .collect()
}

#[test]
fn marked_faces_are_filled_with_the_hue_of_their_severity() {
    let (b, a) = analyze_with_brep(&data("parts/undercut.brep.json"), &Settings::default())
        .expect("analysis");
    let palette: Vec<(f64, f64, f64)> = a
        .report
        .findings
        .iter()
        .map(|f| colour(f.severity))
        .map(|(r, g, b)| (f64::from(r), f64::from(g), f64::from(b)))
        .collect();
    // Shading scales each channel by 0.65 to 1.0, so compare against the colour's own channels.
    let coloured: Vec<_> = polygon_fills(&svg(&b, &a, View::Iso))
        .into_iter()
        .filter(|&(r, g, b)| !(r == g && g == b))
        .collect();
    assert!(!coloured.is_empty(), "no polygon is coloured");
    for (r, g, b) in coloured {
        // Some finding's colour, scaled by one factor, gives this fill.
        let ok = palette.iter().any(|&(cr, cg, cb)| {
            let k = r / cr;
            (0.62..=1.0).contains(&k) && (g - cg * k).abs() <= 2.0 && (b - cb * k).abs() <= 2.0
        });
        assert!(ok, "fill {r} {g} {b} is no severity colour");
    }
}

fn attr(t: &str, key: &str) -> f64 {
    t.split(key)
        .nth(1)
        .and_then(|r| r.split('"').next())
        .and_then(|r| r.parse().ok())
        .expect("attribute")
}

#[test]
fn dots_sit_inside_the_picture() {
    let (b, a) = analyze_with_brep(&data("parts/undercut.brep.json"), &Settings::default())
        .expect("analysis");
    for view in [View::Iso, View::Top] {
        let s = svg(&b, &a, view);
        let (w, h) = (attr(&s, r#"width=""#), attr(&s, r#"height=""#));
        let dots: Vec<_> = s.split("<circle").skip(1).collect();
        assert_eq!(dots.len(), a.report.findings.len());
        for c in dots {
            let (x, y) = (attr(c, r#"cx=""#), attr(c, r#"cy=""#));
            assert!((0.0..=w).contains(&x) && (0.0..=h).contains(&y), "{x},{y}");
        }
    }
}

#[test]
fn dots_of_different_findings_are_apart() {
    let exp = expected();
    for name in exp["parts"].as_object().expect("parts").keys() {
        let path = data(&format!("parts/{name}.brep.json"));
        let (b, a) = analyze_with_brep(&path, &Settings::default()).expect("analysis");
        if !a.marks.windows(2).any(|w| w[0].at != w[1].at) {
            continue;
        }
        let s = svg(&b, &a, View::Iso);
        let pts: Vec<_> = s
            .split("<circle")
            .skip(1)
            .map(|c| (attr(c, r#"cx=""#), attr(c, r#"cy=""#)))
            .collect();
        assert!(pts.windows(2).any(|w| w[0] != w[1]), "{name}: one point");
    }
}

#[test]
fn the_page_carries_the_suggestions() {
    let exp = expected();
    let mut seen = 0;
    for name in exp["parts"].as_object().expect("parts").keys() {
        let path = data(&format!("parts/{name}.brep.json"));
        let (b, a) = analyze_with_brep(&path, &Settings::default()).expect("analysis");
        let p = page::html(&b, &a);
        for f in &a.report.findings {
            for g in &f.suggestions {
                assert!(p.contains(&esc(&g.fix)), "{name}: {}", g.fix);
                assert!(p.contains(&esc(&g.trade_off)), "{name}: {}", g.trade_off);
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "no suggestion was checked");
}

#[test]
fn render_rejects_format_and_view_with_page() {
    let exe = env!("CARGO_BIN_EXE_machinability");
    let part = data("parts/undercut.brep.json");
    let bad: [&[&str]; 2] = [&["--format", "json"], &["--page", "--view", "top"]];
    for extra in bad {
        let out = std::process::Command::new(exe)
            .args(["render", &part])
            .args(extra)
            .output()
            .expect("run");
        assert!(!out.status.success(), "{extra:?} was accepted");
    }
}

/// `picture` draws any scene (CamCraftLabs#237): faces in their colour, the lines inside the
/// frame (the camera fits them too), and the dots with the numbers they are given.
#[test]
fn a_scene_draws_its_colours_lines_and_dots() {
    use findings::Severity;
    use machinability::render::{Dot, Scene, picture};
    let b = machinability::reader::load(&data("parts/undercut.brep.json")).expect("part");
    let mesh = machinability::geom::Mesh::from_brep(&b);
    let far = [mesh.hi[0] + 100.0, mesh.hi[1], mesh.hi[2]];
    // A face seen from the top.
    let face = mesh
        .tris
        .iter()
        .find(|t| t.n[2] > 0.9)
        .expect("an upward face")
        .face;
    let s = picture(
        &Scene {
            mesh: &mesh,
            colours: [(face, (0, 158, 115))].into_iter().collect(),
            dots: vec![Dot {
                at: mesh.lo,
                number: 7,
                severity: Severity::Note,
                title: "seven <x>".into(),
            }],
            lines: vec![(mesh.lo, far)],
            label: "a & b".into(),
        },
        View::Top,
    );
    assert!(s.contains(r#"aria-label="a &amp; b""#));
    assert!(s.contains("<title>seven &lt;x&gt;</title>") && s.contains(">7</text>"));
    assert_eq!(s.matches("<line class=\"mv-line\"").count(), 1);
    let l = s.split("<line").nth(1).expect("line");
    for k in [r#"x1=""#, r#"y1=""#, r#"x2=""#, r#"y2=""#] {
        let v = attr(l, k);
        assert!((0.0..=640.0).contains(&v), "{k}{v}");
    }
    // The far end of the line sets the right edge of the frame (margin 28 of 640).
    assert!((attr(l, r#"x2=""#) - 612.0).abs() < 0.2, "{l}");
    assert!(
        polygon_fills(&s)
            .iter()
            .any(|&(r, g, b)| r == 0.0 && g > 90.0 && b > 70.0),
        "the coloured face"
    );
}

#[test]
fn a_card_without_pictures_has_no_picture_row() {
    let (b, a) = analyze_with_brep(&data("parts/undercut.brep.json"), &Settings::default())
        .expect("analysis");
    let f = &a.report.findings[0];
    let g = &a.groups[0];
    let (title, rest) = machinability::card::title(f);
    let k = machinability::card::Card {
        title: title.into(),
        rest: rest.into(),
        sources: machinability::card::sources(f),
        closeup: String::new(),
        sketch: String::new(),
    };
    let mut s = String::new();
    page::finding(&mut s, g, f, &k, &a.report.findings);
    assert!(!s.contains("class=\"cp\"") && s.contains(&esc(&f.rule_id)));
    assert!(s.contains(page::class(f.severity)));
    // The page itself keeps its close-ups.
    assert!(page::html(&b, &a).contains("<div class=\"cp\"><svg"));
}

#[test]
fn unknown_view_is_an_error() {
    assert!(View::parse("sideways").is_err());
    assert_eq!(View::parse(" TOP ").expect("view"), View::Top);
}
