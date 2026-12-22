//! MOLD-WALL-VAR (CamCraftLabs#649): the issue's boxes (60 x 40 x 20, side walls and floor of
//! two thicknesses), and plates 60 x 40 whose top follows a profile along X: a taper, a small
//! pad, a flow leader.
//! Provenance: our own analytic shapes and regression cases (CamCraftLabs#649, #1034).

#[path = "support/open_box.rs"]
mod open_box;

use findings::{Finding, Severity};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, len, sub, unit};
use mold::material::{Family, lookup};
use mold::{Check, Settings};
use open_box::{drafted, open_box, walled_box};

const RULE: &str = "MOLD-WALL-VAR";

fn run(b: &Brep, s: &Settings) -> Check {
    mold::check("part", b, s).expect("check")
}

fn with(material: &str) -> Settings {
    Settings {
        material: material.into(),
        ..Settings::default()
    }
}

fn of<'a>(c: &'a Check, rule: &str) -> Vec<&'a Finding> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

/// The measured text of the one MOLD-WALL-VAR finding; None when there is none.
fn variation(b: &Brep, s: &Settings) -> Option<String> {
    let c = run(b, s);
    let found = of(&c, RULE);
    assert!(found.len() < 2, "{found:#?}");
    found.first().map(|f| {
        assert_eq!(f.severity, Severity::Costly);
        f.why.measured.clone().unwrap_or_default()
    })
}

/// A plate from x -30 to 30 and y -20 to 20, flat below at z 0, whose top goes through the
/// (x, z) points. Face 0 is the bottom; the faces of the top follow in order from 1.
fn plate(top: &[[f64; 2]]) -> Brep {
    let mut faces: Vec<Face> = Vec::new();
    let mut quads = |quads: &[[V; 4]]| {
        let [a, b, c, _] = quads[0];
        let mut f = Face {
            id: faces.len(),
            kind: "plane".into(),
            area: 0.0,
            normal: unit(cross(sub(b, a), sub(c, a))),
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        for q in quads {
            let at = f.vertices.len();
            f.vertices.extend(q);
            f.triangles.push([at, at + 1, at + 2]);
            f.triangles.push([at, at + 2, at + 3]);
            f.area += len(cross(sub(q[2], q[0]), sub(q[3], q[1]))) / 2.0;
        }
        faces.push(f);
    };
    let (y0, y1) = (-20.0, 20.0);
    let (a, z) = (top[0], top[top.len() - 1]);
    quads(&[[
        [a[0], y0, 0.0],
        [a[0], y1, 0.0],
        [z[0], y1, 0.0],
        [z[0], y0, 0.0],
    ]]);
    for w in top.windows(2) {
        let ([x, h], [u, k]) = (w[0], w[1]);
        quads(&[[[x, y0, h], [u, y0, k], [u, y1, k], [x, y1, h]]]);
    }
    let slabs: Vec<_> = top.windows(2).filter(|w| w[1][0] > w[0][0]).collect();
    for y in [y0, y1] {
        let side: Vec<[V; 4]> = slabs
            .iter()
            .map(|w| {
                let ([x, h], [u, k]) = (w[0], w[1]);
                let q = [[x, y, 0.0], [u, y, 0.0], [u, y, k], [x, y, h]];
                if y < 0.0 { q } else { [q[0], q[3], q[2], q[1]] }
            })
            .collect();
        quads(&side);
    }
    for (p, left) in [(a, true), (z, false)] {
        let q = [
            [p[0], y0, 0.0],
            [p[0], y0, p[1]],
            [p[0], y1, p[1]],
            [p[0], y1, 0.0],
        ];
        quads(&[if left { q } else { [q[0], q[3], q[2], q[1]] }]);
    }
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

#[test]
fn the_four_boxes_of_the_issue() {
    // The two older wall rules pass this box.
    let c = run(&walled_box(0.0, 0.0, 2.0, 2.6), &with("pp"));
    assert!(of(&c, "MOLD-WALL-UNIFORM").is_empty() && of(&c, "MOLD-THICK").is_empty());
    // Most of the wall area is the side walls, so the nominal wall is 2.0.
    let m = variation(&walled_box(0.0, 0.0, 2.0, 2.6), &with("pp")).expect("PP 2.0 and 2.6");
    assert!(m.contains("variation 30.0 %"), "{m}");
    assert!(m.contains("2.00 to 2.60 mm"), "{m}");
    assert_eq!(
        variation(&walled_box(0.0, 0.0, 2.0, 2.2), &with("pp")),
        None
    );
    assert_eq!(
        variation(&walled_box(0.0, 0.0, 2.0, 2.4), &with("abs")),
        None
    );
    let m = variation(&walled_box(0.0, 0.0, 2.0, 2.6), &with("abs")).expect("ABS 2.0 and 2.6");
    assert!(m.contains("variation 30.0 %"), "{m}");
}

#[test]
fn a_thin_floor_is_found_as_a_thick_one_is() {
    let c = run(&walled_box(0.0, 0.0, 2.6, 2.0), &with("pp"));
    let f = of(&c, RULE);
    assert_eq!(f.len(), 1, "{f:#?}");
    let where_ = f[0].location.detail.clone().unwrap_or_default();
    assert!(where_.contains("thinner walls"), "{where_}");
    // The marks are the floor, from below (F0) and from inside (F1).
    let k = c
        .marks
        .iter()
        .position(|m| m.rule_id == RULE)
        .expect("mark");
    assert_eq!(c.marks[k].faces, [0, 1]);
}

#[test]
fn an_even_box_gives_nothing_square_or_rounded() {
    for (ri, ro) in [(0.0, 0.0), (1.0, 0.0), (1.0, 3.0), (4.0, 0.0), (4.0, 6.0)] {
        for m in ["pp", "abs"] {
            assert_eq!(
                variation(&open_box(ri, ro), &with(m)),
                None,
                "{ri} {ro} {m}"
            );
        }
    }
}

#[test]
fn the_taper_of_the_required_draft_is_not_variation() {
    let b = |base: f64, deg: (f64, f64)| drafted(walled_box(0.0, 0.0, 2.0, base), 2.0, deg);
    // Drafted as MOLD-DRAFT asks: the walls go from about 1.95 at the floor to 1.48 at the rim.
    let c = run(&b(2.0, (0.5, 1.0)), &with("pp"));
    assert!(of(&c, "MOLD-DRAFT").is_empty(), "{:#?}", c.report.findings);
    assert!(of(&c, RULE).is_empty(), "{:#?}", c.report.findings);
    // Twice the required draft: the taper beyond the need counts.
    assert!(variation(&b(2.0, (1.0, 2.0)), &with("pp")).is_some());
    // A floor that is too thick for the drafted walls is still found, by its own thickness.
    let m = variation(&b(2.6, (0.5, 1.0)), &with("pp")).expect("floor 2.6");
    assert!(m.contains("to 2.60 mm"), "{m}");
    // A textured face needs more draft, so the same taper is then explained. 0.025 mm deep.
    let textured = Settings {
        texture_depth: Some(0.025),
        ..with("pp")
    };
    assert_eq!(variation(&b(2.0, (1.0, 2.0)), &textured), None);
}

#[test]
fn the_family_of_the_resin_sets_the_limit() {
    // 20 %: above the limit of a semicrystalline resin, below that of the others.
    let b = walled_box(0.0, 0.0, 2.0, 2.4);
    for m in ["pp", "hdpe", "ldpe", "pom", "pa66", "pa6", "tpu"] {
        assert_eq!(lookup(m).expect(m).1.family, Some(Family::Semicrystalline));
        assert!(variation(&b, &with(m)).is_some(), "{m}");
    }
    for m in ["ps", "abs", "pc", "pa66-gf", "pa6-gf"] {
        assert_ne!(lookup(m).expect(m).1.family, Some(Family::Semicrystalline));
        assert_eq!(variation(&b, &with(m)), None, "{m}");
    }
}

#[test]
fn a_gentle_taper_passes_the_step_rule_but_not_this_one() {
    let c = run(&plate(&[[-30.0, 2.0], [30.0, 3.0]]), &with("abs"));
    assert!(of(&c, "MOLD-WALL-UNIFORM").is_empty());
    assert!(of(&c, "MOLD-THICK").is_empty());
    let f = of(&c, RULE);
    assert_eq!(f.len(), 1, "{:#?}", c.report.findings);
    assert!(
        f[0].what.contains("main walls go from 2.0"),
        "{}",
        f[0].what
    );
}

#[test]
fn a_small_pad_is_not_a_main_wall_and_a_wide_one_is() {
    // A strip 2 mm wide is 3 % of the wall area, one 12 mm wide is 20 %.
    let pad = |w: f64| {
        plate(&[
            [-30.0, 2.0],
            [0.0, 2.0],
            [0.0, 2.6],
            [w, 2.6],
            [w, 2.0],
            [30.0, 2.0],
        ])
    };
    assert_eq!(variation(&pad(2.0), &with("pp")), None);
    assert!(variation(&pad(12.0), &with("pp")).is_some());
    // The same on samples 3 mm apart, as a large part gets them.
    let wide = Settings {
        spacing: 3.0,
        ..with("pp")
    };
    assert_eq!(variation(&pad(2.0), &wide), None);
    assert!(variation(&pad(12.0), &wide).is_some());
}

#[test]
fn a_thick_section_stays_with_its_own_rule() {
    let b = plate(&[
        [-30.0, 2.0],
        [0.0, 2.0],
        [0.0, 6.0],
        [20.0, 6.0],
        [20.0, 2.0],
        [30.0, 2.0],
    ]);
    let c = run(&b, &with("pp"));
    assert!(!of(&c, "MOLD-THICK").is_empty(), "{:#?}", c.report.findings);
    assert!(of(&c, RULE).is_empty(), "{:#?}", c.report.findings);
}

/// A plate 2 mm thick with a channel 10 mm wide and `t` thick along its middle. Its top is F3.
fn channel(t: f64) -> Brep {
    plate(&[
        [-30.0, 2.0],
        [-5.0, 2.0],
        [-5.0, t],
        [5.0, t],
        [5.0, 2.0],
        [30.0, 2.0],
    ])
}

#[test]
fn a_marked_flow_leader_is_left_out_up_to_its_own_limit() {
    let marked = |m: &str| Settings {
        flow_leaders: vec![3],
        ..with(m)
    };
    assert!(variation(&channel(2.4), &with("pp")).is_some());
    let c = run(&channel(2.4), &marked("pp"));
    assert!(of(&c, RULE).is_empty(), "{:#?}", c.report.findings);
    // 40 % thicker than the wall: over Bayer's 25 %, a note and not a costly finding.
    let c = run(&channel(2.8), &marked("abs"));
    let f = of(&c, RULE);
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(f[0].severity, Severity::Note);
    assert!(f[0].what.contains("40 % thicker"), "{}", f[0].what);
    let limit = f[0].why.limit.clone().unwrap_or_default();
    assert!(limit.contains("2.50 mm"), "{limit}");
}

#[test]
fn a_mark_that_would_do_nothing_is_refused() {
    // F2 is the riser of the channel: no wall is measured through it. F99 is not a face.
    for (f, says) in [(2, "measures no wall"), (99, "not a face")] {
        let s = Settings {
            flow_leaders: vec![f],
            ..with("pp")
        };
        let e = mold::check("part", &channel(2.4), &s).expect_err("refused");
        assert!(e.contains("flow-leader") && e.contains(says), "{e}");
    }
}

#[test]
fn a_gate_in_the_thin_wall_is_named() {
    let b = walled_box(0.0, 0.0, 2.0, 2.6);
    let gated = |at: V| Settings {
        gates: vec![at],
        ..with("pp")
    };
    let text = |s: &Settings| of(&run(&b, s), RULE)[0].why.text.clone();
    let side = text(&gated([30.0, 0.0, 12.0]));
    assert!(side.contains("Gate 1 as set"), "{side}");
    assert!(side.contains("thinner wall (2.00 mm)"), "{side}");
    let floor = text(&gated([0.0, 0.0, 0.0]));
    assert!(!floor.contains("Gate 1"), "{floor}");
}

#[test]
fn the_finding_cites_the_pages_of_both_limits() {
    let c = run(&walled_box(0.0, 0.0, 2.0, 2.6), &with("pp"));
    let f = of(&c, RULE)[0];
    let doc = f.why.source.document.clone().unwrap_or_default();
    assert!(doc.contains("Bayer") && doc.contains("pp. 20-22"), "{doc}");
    assert!(f.why.text.contains("Bayer p. 21"), "{}", f.why.text);
    assert!(!f.why.text.contains("our own reading"), "{}", f.why.text);
}

#[test]
fn a_plastic_without_a_family_and_a_metal_with_one_are_reported() {
    let mut t = mold::data::materials().expect("materials");
    assert!(mold::material::check_table(&t).is_empty());
    t.rows.get_mut("pp").expect("pp").family = None;
    t.rows.get_mut("zamak-3").expect("zamak-3").family = Some("filled".into());
    let p = mold::material::check_table(&t);
    assert!(p.iter().any(|e| e.contains("'pp': family (none)")), "{p:?}");
    assert!(p.iter().any(|e| e.contains("zamak-3: a metal")), "{p:?}");
}

#[test]
fn the_tools_take_the_flow_leader_mark() {
    let s = mold::mcp::settings_from(&serde_json::json!({ "flow_leaders": [3, 4] })).expect("mcp");
    assert_eq!(s.flow_leaders, [3, 4]);
    let mut s = Settings::default();
    let args = ["F3,F4".to_string()];
    assert_eq!(
        mold::render_cli::check_option("--flow-leader", &mut args.iter(), &mut s),
        Ok(true)
    );
    assert_eq!(s.flow_leaders, [3, 4]);
}

#[test]
fn a_solid_blocks_height_is_not_another_main_wall() {
    let mut b = plate(&[[-30.0, 13.0], [30.0, 13.0]]);
    for face in &mut b.faces {
        for v in &mut face.vertices {
            v[0] *= 2.0 / 3.0;
            v[1] *= 0.25;
        }
        face.area = face
            .triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| face.vertices[i]);
                len(cross(sub(b, a), sub(c, a))) / 2.0
            })
            .sum();
    }
    for pull in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        assert_eq!(variation(&b, &Settings { pull, ..with("pp") }), None);
    }
}

#[test]
fn tapered_main_walls_keep_variation_at_finer_spacing() {
    for (length, low, high, spacing) in [
        (22.0, 8.0, 12.0, 1.0),
        (20.0, 8.0, 12.0, 1.0),
        (30.0, 10.0, 15.0, 1.0),
        (30.0, 12.0, 17.0, 1.0),
        (12.0, 4.0, 6.0, 0.5),
        (20.0, 6.0, 9.0, 0.5),
    ] {
        let b = plate(&[[-length / 2.0, low], [length / 2.0, high]]);
        let s = Settings {
            spacing,
            ..with("pp")
        };
        assert!(
            variation(&b, &s).is_some(),
            "{length} {low} {high} {spacing}"
        );
    }
}
