//! The tap by the kind of the hole, in a tough, a soft and a short-chipping material, in the finding
//! and in the shop report (CamCraftLabs#1288), on the block 40 x 40 x 30 of tests.rs.

use super::*;
use crate::analysis::analyze;
use crate::settings::parse_thread;
use crate::tapped::NamedThread;
use crate::{Analysis, cyl, shop};

/// The 1/4-20 tap drill, No. 7: 0.2010 inch.
const DRILL: f64 = 0.2010 * 25.4;
const POINT: &str = "Through hole: in the machine a spiral-point tap";
const FLUTE: &str = "Blind hole: in the machine a spiral-flute tap";
const HAND: &str = "by hand a plain hand tap";
const STRAIGHT: &str = "Blind hole: a plain hand tap with straight flutes";
const OPEN: &str = "Can the hole go right through?";

fn rate(b: &Brep, material: &str, thread: Option<&str>) -> Analysis {
    let mut s = Settings {
        material: material.into(),
        ..Settings::default()
    };
    match thread {
        Some(t) => s.threads = vec![parse_thread(t).unwrap_or_else(|e| panic!("{e}"))],
        None => s.tapped = vec!["1/4-20".into()],
    }
    analyze("tapped", b, &s).unwrap_or_else(|e| panic!("{e}"))
}

fn block(depth: f64) -> Brep {
    crate::tests::block_with_hole(DRILL, depth)
}

/// Every MACH-THREAD finding (there is one or more) and the shop report say all of `said` and none
/// of `not`.
fn says(a: &Analysis, said: &[&str], not: &[&str]) {
    let of = |f: &findings::Finding| {
        let fixes = f.suggestions.iter().map(|g| g.fix.clone());
        [f.why.text.clone()].into_iter().chain(fixes).collect()
    };
    let all: Vec<Vec<String>> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-THREAD")
        .map(of)
        .collect();
    assert!(!all.is_empty());
    let mut texts: Vec<String> = all.iter().map(|t| t.join("\n")).collect();
    texts.push(shop::report(a, &shop::face_numbers(a)).to_markdown());
    for text in texts {
        for w in said {
            assert!(text.contains(w), "no `{w}`: {text}");
        }
        for w in not {
            assert!(!text.contains(w), "`{w}`: {text}");
        }
    }
}

#[test]
fn a_through_hole_takes_a_spiral_point_tap() {
    for (material, thread) in [("stainless-304", "M6x1:12"), ("aluminum-6061", "M6x1:20")] {
        let a = rate(&block(16.0), material, Some(thread));
        says(&a, &[POINT, HAND], &["Blind hole:", "spiral-flute", OPEN]);
    }
}

/// The four D6 holes of a plate, tapped M7x0.75 (a tap less often stocked, so a finding in every
/// material): one line of the shop report for the four.
#[test]
fn a_drilled_through_hole_takes_a_spiral_point_tap() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/machinability/parts/through_holes.brep.json"
    );
    let b = crate::reader::load(path).unwrap_or_else(|e| panic!("{e}"));
    let named: Vec<NamedThread> = cyl::groups(&b)
        .iter()
        .filter(|g| g.is_hole())
        .map(|g| NamedThread {
            face: g.faces[0],
            thread: "M7x0.75".into(),
        })
        .collect();
    assert_eq!(named.len(), 4);
    for material in ["stainless-304", "aluminum-6061"] {
        let s = Settings {
            material: material.into(),
            hole_threads: named.clone(),
            ..Settings::default()
        };
        let a = analyze("plate", &b, &s).unwrap_or_else(|e| panic!("{e}"));
        says(&a, &[POINT, HAND], &["Blind hole:", "spiral-flute", OPEN]);
        let report = shop::report(&a, &shop::face_numbers(&a)).to_markdown();
        assert_eq!(report.matches(POINT).count(), 1, "{report}");
    }
}

#[test]
fn a_blind_hole_takes_a_spiral_flute_tap() {
    for (material, thread) in [
        ("stainless-304", "M6x1:12:18"),
        ("aluminum-6061", "M6x1:12:16"),
    ] {
        let a = rate(&block(16.0), material, Some(thread));
        says(&a, &[FLUTE, HAND], &["Through hole", OPEN]);
        // The same for a tapped hole of the part.
        says(
            &rate(&block(16.0), material, None),
            &[FLUTE, HAND],
            &["Through hole"],
        );
    }
}

#[test]
fn short_chips_take_straight_flutes_in_a_blind_hole() {
    for material in ["brass-c360", "cast-iron-gray"] {
        let a = rate(&block(16.0), material, Some("M6x1:12:16"));
        says(&a, &[STRAIGHT], &["a spiral-flute tap", "Through hole"]);
    }
}

#[test]
fn a_pipe_thread_gets_no_advice_of_a_plain_tap() {
    let a = rate(&block(16.0), "stainless-304", Some("1/8-27 NPT:10:16"));
    says(&a, &[], &["spiral-", "hand tap"]);
}

/// `b` with the flat floor of its hole made a drill point, `tip` deep.
fn pointed(mut b: Brep, tip: f64) -> Brep {
    let floor = b
        .faces
        .iter()
        .position(|f| {
            let wide = f
                .vertices
                .iter()
                .map(|v| v[0].hypot(v[1]))
                .fold(0.0, f64::max);
            f.kind == "plane" && wide < DRILL
        })
        .unwrap_or_else(|| panic!("no floor"));
    let f = &mut b.faces[floor];
    let mut rim = f.vertices.clone();
    rim.retain(|v| v[0].hypot(v[1]) > DRILL / 4.0);
    rim.sort_by(|p, q| p[1].atan2(p[0]).total_cmp(&q[1].atan2(q[0])));
    let n = rim.len();
    f.kind = "cone".into();
    f.triangles = (0..n).map(|i| [i, (i + 1) % n, n]).collect();
    rim.push([0.0, 0.0, rim[0][2] - tip]);
    f.vertices = rim;
    b
}

#[test]
fn a_hole_with_little_below_it_is_asked_to_go_through() {
    // 30 thick: 14 and 11 mm are left, under 3 x the drill of 5.1 mm; 20 mm are not.
    for b in [block(16.0), block(19.0), pointed(block(16.0), 1.5)] {
        says(&rate(&b, "aluminum-6061", None), &[OPEN], &[]);
    }
    says(
        &rate(&block(10.0), "aluminum-6061", None),
        &[FLUTE],
        &[OPEN],
    );
}

#[test]
fn a_hole_that_would_come_out_on_a_slant_is_not_asked() {
    let mut b = block(16.0);
    let find = |b: &Brep| {
        let hole = cyl::groups(b).into_iter().find(CylGroup::is_hole);
        hole.unwrap_or_else(|| panic!("no hole"))
    };
    let s = Settings::default();
    assert!(could_go_through(&b, &Mesh::from_brep(&b), &find(&b), &s));
    for f in &mut b.faces {
        for v in f.vertices.iter_mut().filter(|v| v[2] < 1e-6) {
            v[2] = 2.0 + v[0] / 10.0;
        }
        if f.normal[2] < -0.9999 {
            f.normal = unit([0.1, 0.0, -1.0]);
        }
    }
    assert!(!could_go_through(&b, &Mesh::from_brep(&b), &find(&b), &s));
}
