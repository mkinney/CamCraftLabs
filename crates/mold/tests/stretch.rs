//! The stretch that lets a part out of a one-piece silicone mold (CamCraftLabs#961,
//! RESIN-STRETCH), on the example parts of CamCraftLabs#970 and on turned parts, each with an
//! answer worked by hand. Provenance: our own parts and sums.

mod common;
mod filled;

use common::data;
use findings::Severity;
use machinability::brep::{Brep, Face};
use mold::stretch::{RULE, Silicone, Stretch, StretchSettings, stretch};
use std::f64::consts::PI;

type P = [f64; 3];
const DOWN: P = [0.0, 0.0, -1.0];
const UP: P = [0.0, 0.0, 1.0];

fn check(b: &Brep, out: P, elongation_pct: Option<f64>) -> Stretch {
    let silicone = elongation_pct.map(|e| Silicone {
        name: "test silicone".into(),
        elongation_pct: Some(e),
        source: "test".into(),
    });
    let rules = mold::rules::rules().expect("rules");
    stretch(&rules, b, &StretchSettings { out, silicone }).expect("stretch")
}

fn example(name: &str) -> Brep {
    machinability::reader::load(&data(&format!("examples/{name}.brep.json"))).expect("part")
}

/// The part turned round Z from its closed outline of (radius, height), one face for each side,
/// after `place` has moved every point.
fn turned(outline: &[(f64, f64)], place: impl Fn(P) -> P) -> Brep {
    let around = 60usize;
    let at = |(r, z): (f64, f64), i: usize| {
        let (s, c) = (2.0 * PI * (i % around) as f64 / around as f64).sin_cos();
        place([r * c, r * s, z])
    };
    let mut faces = Vec::new();
    for (id, a) in outline.iter().enumerate() {
        let b = outline[(id + 1) % outline.len()];
        if a.0 == 0.0 && b.0 == 0.0 {
            continue;
        }
        let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
        for i in 0..around {
            let n = vertices.len();
            vertices.extend([at(*a, i), at(*a, i + 1), at(b, i + 1), at(b, i)]);
            triangles.extend([[n, n + 1, n + 2], [n, n + 2, n + 3]]);
        }
        faces.push(Face {
            id,
            kind: "other".into(),
            area: 0.0,
            normal: UP,
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            tolerance: 0.0,
            vertices,
            triangles,
        });
    }
    Brep {
        volume: 0.0,
        faces,
        edges: Vec::new(),
    }
}

/// A post of 20 mm radius with a groove down to `r` between 11 and 19 mm.
fn post(r: f64) -> [(f64, f64); 8] {
    [
        (0.0, 0.0),
        (20.0, 0.0),
        (20.0, 11.0),
        (r, 11.0),
        (r, 19.0),
        (20.0, 19.0),
        (20.0, 30.0),
        (0.0, 30.0),
    ]
}

fn assert_near(got: f64, want: f64, by: f64) {
    assert!((got - want).abs() <= by, "{got}, not {want} within {by}");
}

#[test]
fn the_grooved_ring_stretches_a_silicone_sleeve_by_a_quarter() {
    // CamCraftLabs#970: a groove 4 mm deep, 32 to 40 mm diameter: 40 / 32 - 1 = 25 %, both ways.
    let b = example("grooved-ring");
    for out in [DOWN, UP] {
        let s = check(&b, out, None);
        assert_eq!(s.necks.len(), 1, "{:?}", s.necks);
        let n = &s.necks[0];
        assert_near(n.stretch_pct, 25.0, 0.3);
        assert_near(n.depth_mm, 4.0, 0.1);
        assert_near(n.to_mm - n.from_mm, 8.0, 0.01);
        // The floor of the groove (F4) and its two sides (F0 at 19 mm, F3 at 11 mm).
        assert_eq!(n.faces, [0, 3, 4]);
        assert!(s.not_measured.is_empty(), "{:?}", s.not_measured);
    }
}

#[test]
fn the_fluted_cup_stretches_its_mold_only_over_the_rounded_edge_at_the_opening() {
    // CamCraftLabs#961: only the 1 mm rounded edge at the open side. The flutes are circles of
    // 7.5 mm at 36 mm from the axis, their crests rounded by 1 mm: the centers of the crest circles
    // lie 8.5 mm from two flute centers, at 30.520 mm. The hull round 16 of them is 32 x 30.520 x
    // sin(11.25 deg) + 2 pi; the lip lies 1 mm inside it, which takes 2 pi off its length.
    let c = 36.0 * (PI / 16.0).cos();
    let crest = c - (c * c - 36.0 * 36.0 + 8.5 * 8.5).sqrt();
    let lip = 32.0 * crest * (PI / 16.0).sin();
    let s = check(&example("fluted-cup"), DOWN, None);
    assert_eq!(s.necks.len(), 1, "{:?}", s.necks);
    let n = &s.necks[0];
    assert_near(n.stretch_pct, 100.0 * 2.0 * PI / lip, 0.3);
    assert_near(n.depth_mm, 1.0, 0.1);
    assert!(n.from_mm > -1.0 && n.to_mm <= 0.0, "{n:?}");
    // The core of 1.5 degrees taper leaves the cup freely.
    assert!(s.not_measured.is_empty(), "{:?}", s.not_measured);
}

#[test]
fn a_part_with_no_undercut_needs_no_stretch() {
    for name in ["medallion", "blind-pocket"] {
        let out = if name == "medallion" { DOWN } else { UP };
        let s = check(&example(name), out, None);
        // The pocket of the block opens downward: pulled up, its core of silicone holds nothing.
        assert!(s.necks.is_empty(), "{name}: {:?}", s.necks);
        assert!(s.report.findings.is_empty(), "{name}: {:?}", s.report);
    }
}

#[test]
fn the_bottle_has_a_neck_at_the_lip_and_one_at_the_base() {
    // Out through the base: the 14 mm lip passes the 9.43 mm neck, then the belly the 16 mm base.
    let s = check(&example("bottle-shape"), DOWN, None);
    assert_eq!(s.necks.len(), 2, "{:?}", s.necks);
    assert_near(s.necks[0].stretch_pct, (14.0 / 9.43 - 1.0) * 100.0, 1.5);
    assert_near(s.necks[1].stretch_pct, (27.0 / 16.0 - 1.0) * 100.0, 1.5);
    // Its smooth side has no hole and no hollow, whichever way it leaves.
    assert!(s.not_measured.is_empty(), "{:?}", s.not_measured);
    let s = check(&example("bottle-shape"), UP, None);
    assert_eq!(s.necks.len(), 1, "{:?}", s.necks);
    assert_near(s.necks[0].stretch_pct, (27.0 / 9.43 - 1.0) * 100.0, 1.5);
    assert!(s.not_measured.is_empty(), "{:?}", s.not_measured);
}

#[test]
fn the_side_hole_of_the_housing_is_said_to_be_not_measured() {
    // Its open side stands in the mold, where the core is joined, so it leaves along +Z. The
    // silicone in the 8 mm hole (face 15) holds it, and no loop goes round that.
    let s = check(&example("housing-side-hole"), UP, None);
    assert!(s.necks.is_empty(), "{:?}", s.necks);
    assert_eq!(s.not_measured, [15]);
    let f = &s.report.findings[0];
    assert_eq!((s.report.findings.len(), f.severity), (1, Severity::Costly));
    assert!(f.why.text.contains("is not measured"), "{f:?}");
}

#[test]
fn a_stretch_at_the_elongation_at_break_fails_and_one_below_it_is_a_note() {
    // 20 / 5 - 1 = 300 %.
    let b = turned(&post(5.0), |p| p);
    for (breaks, want) in [
        (None, Severity::Note),
        (Some(301.0), Severity::Note),
        (Some(299.9), Severity::WillFail),
    ] {
        let s = check(&b, DOWN, breaks);
        assert_eq!(s.report.findings.len(), 1, "{:?}", s.report);
        let f = &s.report.findings[0];
        assert_eq!((f.rule_id.as_str(), f.severity), (RULE, want), "{breaks:?}");
        f.validate().expect("a whole finding");
        assert_near(s.necks[0].stretch_pct, 300.0, 0.01);
    }
}

#[test]
fn a_part_turned_with_its_way_out_keeps_its_stretch() {
    let ((s, c), (s2, c2)) = (0.4f64.sin_cos(), 0.7f64.sin_cos());
    let turn = |p: P| {
        let q = [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]];
        [c2 * q[0] + s2 * q[2], q[1], c2 * q[2] - s2 * q[0]]
    };
    let r = check(&turned(&post(16.0), turn), turn(DOWN), None);
    assert_eq!(r.necks.len(), 1, "{:?}", r.necks);
    assert_near(r.necks[0].stretch_pct, 25.0, 0.01);
    assert_near(r.necks[0].depth_mm, 4.0, 0.01);
}

#[test]
fn a_leaning_post_is_an_undercut_that_a_loop_passes_with_no_stretch() {
    // Each section is the same circle, moved to the side: held, but no loop must grow.
    let straight = [(0.0, 0.0), (10.0, 0.0), (10.0, 40.0), (0.0, 40.0)];
    let s = check(
        &turned(&straight, |p| [p[0] + 0.2 * p[2], p[1], p[2]]),
        DOWN,
        None,
    );
    assert_eq!(s.necks.len(), 1, "{:?}", s.necks);
    assert_near(s.necks[0].stretch_pct, 0.0, 0.01);
    assert_near(s.necks[0].depth_mm, 8.0, 0.05);
}

/// Turned posts of five sizes with one groove of five depths between `lo` and `hi`: the stretch
/// is (D - d) / d on every one.
fn sweep(lo: f64, hi: f64, tall: f64) {
    let mut seen = 0;
    for big in [6.0, 12.5, 20.0, 45.0, 80.0] {
        for share in [0.03, 0.1, 0.25, 0.5, 0.8] {
            let small = big * (1.0 - share);
            let outline = [
                (0.0, 0.0),
                (big, 0.0),
                (big, lo),
                (small, lo),
                (small, hi),
                (big, hi),
                (big, tall),
                (0.0, tall),
            ];
            let s = check(&turned(&outline, |p| p), DOWN, None);
            let label = format!("R{big} to R{small}, {lo} to {hi} of {tall}: {s:?}");
            assert_eq!(s.necks.len(), 1, "{label}");
            let want = (big / small - 1.0) * 100.0;
            assert!((s.necks[0].stretch_pct - want).abs() < 0.01, "{label}");
            assert!(s.not_measured.is_empty(), "{label}");
            seen += 1;
        }
    }
    assert_eq!(seen, 25);
}

#[test]
fn a_sweep_of_narrow_grooves_gives_the_stretch_by_hand() {
    sweep(1.0, 3.0, 5.0);
}

#[test]
fn a_sweep_of_middle_grooves_gives_the_stretch_by_hand() {
    sweep(11.0, 19.0, 30.0);
}

#[test]
fn a_sweep_of_wide_grooves_gives_the_stretch_by_hand() {
    sweep(15.0, 45.0, 60.0);
}

#[test]
fn a_hole_in_the_side_of_a_groove_is_still_said_to_be_not_measured() {
    // The housing's side hole beside a neck: the box stands on a plate that is 5 mm wider, so its
    // walls are a neck 5 mm deep, and the 8 mm hole in one of them stays a finding of its own.
    let mut b = example("housing-side-hole");
    let id = b.faces.len();
    let plate = turned(
        &[(0.0, 20.0), (60.0, 20.0), (60.0, 25.0), (0.0, 25.0)],
        |p| [p[0] + 30.0, p[1] + 20.0, p[2]],
    );
    b.faces.extend(plate.faces.into_iter().map(|mut f| {
        f.id += id;
        f
    }));
    let s = check(&b, DOWN, None);
    assert_eq!(s.necks.len(), 1, "{:?}", s.necks);
    assert!(s.not_measured.contains(&15), "{:?}", s.not_measured);
}

#[test]
fn the_command_compares_the_stretch_with_the_silicone() {
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::stretch_cli::run(&args)
    };
    let ring = data("examples/grooved-ring.brep.json");
    let mut texts = Vec::new();
    for (options, want) in [
        (&["--silicone", "mold-star-30"][..], "break 339.0 % (Smooth"),
        (&["--silicone", "mold-star-30"], "PDF p. 1"),
        (&["--silicone", "mold-max-60"], "no elongation at break"),
        (&["--elongation", "20"], "will fail [RESIN-STRETCH]"),
        (&["--elongation", "20"], "your silicone; your value"),
        (&[], "not compared"),
        (&[], "1 undercut(s) round the outside, stretch at least 25"),
    ] {
        let text = run(&[&[ring.as_str()], options].concat()).expect("text");
        assert!(text.contains(want), "{options:?}: {text}");
        texts.push(text);
    }
    let housing = data("examples/housing-side-hole.brep.json");
    texts.push(run(&[&housing]).expect("text"));
    for (args, want) in [
        (&["--nope"][..], "unknown argument --nope"),
        (&[&ring, "--elongation", "-1"], "above 0"),
        (&[&ring, "--silicone", "pp"], "not a silicone"),
        (&[&ring, "--out", "q"], "pull 'q'"),
        (&[&ring, "--out"], "--out needs a value"),
        (&[&ring, "--format", "xml"], "xml"),
        (&[], "mold stretch <part"),
    ] {
        let e = run(args).expect_err("refused");
        assert!(e.contains(want), "{args:?}: {e}");
        texts.push(e);
    }
    filled::assert_filled(&texts);
    let json = run(&[&ring, "--format", "json"]).expect("json");
    let v: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    assert_eq!(v["necks"][0]["faces"], serde_json::json!([0, 3, 4]));
    assert_eq!(v["report"]["findings"][0]["rule_id"], RULE);
}
