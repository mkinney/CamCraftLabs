//! The trapped-air check after its review (CamCraftLabs#961): level roof below the opening, a small
//! round pocket on closer lines, the master on a board, a vacuum after the pour, and the command's
//! options, each with a number worked by hand.
//! Provenance: our own parts and sums.

mod common;
#[path = "support/cut_box.rs"]
mod cut_box;

use common::data;
use cut_box::{P, UP, brep, cut_box, face};
use machinability::brep::Brep;
use mold::air::{Air, AirSettings, after_vacuum, air, pressed};
use std::f64::consts::{PI, TAU};

const DOWN: P = [0.0, 0.0, -1.0];

fn check(b: &Brep, s: &AirSettings) -> Air {
    air(&mold::rules::rules().expect("rules"), b, s).expect("air")
}

fn near(got: f64, want: f64, share: f64) {
    assert!((got / want - 1.0).abs() <= share, "{got}, not {want}");
}

/// A body turned round Z from this outline (radius, z), which turns to the left, in 72 facets.
fn turned(outline: &[[f64; 2]]) -> Brep {
    const AROUND: usize = 72;
    let at = |[r, z]: [f64; 2], i: usize| {
        let a = TAU * (i % AROUND) as f64 / AROUND as f64;
        [r * a.cos(), r * a.sin(), z]
    };
    let n = outline.len();
    let faces = (0..n).map(|k| {
        let (p, q) = (outline[k], outline[(k + 1) % n]);
        let (mut v, mut t) = (Vec::new(), Vec::new());
        for i in 0..AROUND {
            let m = v.len();
            v.extend([at(p, i), at(p, i + 1), at(q, i + 1), at(q, i)]);
            // On the axis a side has no length.
            if p[0] > 0.0 {
                t.push([m, m + 1, m + 2]);
            }
            if q[0] > 0.0 {
                t.push([m, m + 2, m + 3]);
            }
        }
        face(k, v, t)
    });
    brep(faces.filter(|f| !f.triangles.is_empty()).collect())
}

/// A plate 100 x 100 x 5 mm with a boss 10 x 10 mm in its middle, 10 mm high.
fn plate_with_boss() -> Brep {
    cut_box(
        [100.0, 100.0, 15.0],
        &[
            ([0.0, 0.0, 5.0], [45.0, 100.0, 15.0]),
            ([55.0, 0.0, 5.0], [100.0, 100.0, 15.0]),
            ([45.0, 0.0, 5.0], [55.0, 45.0, 15.0]),
            ([45.0, 55.0, 5.0], [55.0, 100.0, 15.0]),
        ],
    )
}

/// A cup that stands mouth down: 40 x 40 x 30 mm outside, 30 x 30 x 25 mm inside.
fn cup() -> Brep {
    cut_box([40.0, 40.0, 30.0], &[([5.0, 5.0, 0.0], [35.0, 35.0, 25.0])])
}

/// Saves a part as a file that the reader takes, and gives its path.
fn save(name: &str, b: &Brep) -> String {
    let dir = std::env::temp_dir().join(format!("mold-air-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let one = |f: &machinability::brep::Face| {
        serde_json::json!({
            "id": f.id, "kind": f.kind, "area": f.area, "normal": f.normal,
            "vertices": f.vertices, "triangles": f.triangles,
        })
    };
    let faces: Vec<_> = b.faces.iter().map(one).collect();
    let text = serde_json::json!({"volume": 0.0, "faces": faces, "edges": []}).to_string();
    let path = dir.join(name);
    std::fs::write(&path, text).expect("a file");
    path.to_string_lossy().into_owned()
}

fn run(args: &[&str]) -> Result<String, String> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    mold::air_cli::run(&args)
}

#[test]
fn a_level_roof_below_the_opening_is_measured() {
    // Filled with the boss up, the boss is the opening. The top of the plate is a level roof 10 mm
    // below it: 100 x 100 less the 10 x 10 of the boss, 99 cm2. No pocket: the air could leave,
    // if it ran along the roof.
    let s = AirSettings {
        silicone_up: DOWN,
        fill_up: Some(UP),
        ..AirSettings::default()
    };
    let b = plate_with_boss();
    let a = check(&b, &s);
    assert!(a.fill.pockets.is_empty(), "{:?}", a.fill.pockets);
    // The grid's step is 0.5 mm; the outline of the roof is 440 mm long.
    near(a.fill.level_roof_cm2, 99.0, 0.025);
    assert!(!a.fill.level_roof_faces.is_empty());
    // The silicone is poured boss down, with silicone under the master: the top of the plate and
    // the end of the boss both face straight down, 100 cm2.
    near(a.silicone.level_roof_cm2, 100.0, 0.025);
    let part = save("plate.json", &b);
    let text = run(&[&part, "--silicone-up", "-z", "--fill-up", "+z"]).expect("text");
    assert!(
        text.contains("filling the mold, +Z up: 0 pocket(s)"),
        "{text}"
    );
    assert!(text.contains("note: with +Z up, 99."), "{text}");
    assert!(
        text.contains("cm2 of level roof lie below the opening"),
        "{text}"
    );
    // On the board the end of the boss has no silicone under it: 99 cm2 are left.
    let on_board = AirSettings {
        board: true,
        ..s.clone()
    };
    let a = check(&b, &on_board);
    near(a.silicone.level_roof_cm2, 99.0, 0.025);
    assert_eq!(a.silicone.board_cm3, 0.0);
    assert!(a.silicone.small.is_empty(), "{:?}", a.silicone.small);
    // A slanted roof is no level roof: the plate filled 2 degrees off.
    let lean = 2.0f64.to_radians();
    let s = AirSettings {
        fill_up: Some([lean.sin(), 0.0, lean.cos()]),
        ..s
    };
    assert!(check(&b, &s).fill.level_roof_cm2 < 0.1);
}

#[test]
fn a_small_round_hole_has_its_own_closer_lines() {
    // A blind hole 3 mm across and 5 mm deep, facing down, in a disc 200 mm across: the grid's
    // step is 1 mm, so the hole covers 4 to 9 columns (20 to 45 mm3). By hand: pi x 1.5^2 x 5 =
    // 35.3 mm3, less 0.13 per cent for the 72 facets.
    let exact = PI * 1.5 * 1.5 * 5.0 / 1000.0;
    for out in [100.0, 100.3, 100.45] {
        let b = turned(&[
            [1.5, 0.0],
            [out, 0.0],
            [out, 20.0],
            [0.0, 20.0],
            [0.0, 5.0],
            [1.5, 5.0],
        ]);
        let a = check(&b, &AirSettings::default());
        assert_eq!(a.silicone.pockets.len(), 1, "{:?}", a.silicone.pockets);
        let p = &a.silicone.pockets[0];
        near(p.volume_cm3, exact, 0.05);
        near(p.volume_step_mm, a.silicone.step_mm / 8.0, 1e-9);
        assert!((p.height_mm - 5.0).abs() < 1e-9, "{p:?}");
    }
    // A pocket of ordinary size keeps the grid's step, and a thin one is still marked.
    let b = machinability::reader::load(&data("examples/blind-pocket.brep.json")).expect("part");
    let a = check(&b, &AirSettings::default());
    assert_eq!(a.silicone.pockets[0].volume_step_mm, a.silicone.step_mm);
}

#[test]
fn a_cup_on_the_board_gets_no_silicone_and_is_no_trapped_air() {
    // Clear of the board the cup keeps its 30 x 30 x 25 mm = 22.5 cm3 of air.
    let a = check(&cup(), &AirSettings::default());
    near(a.silicone.pockets[0].volume_cm3, 22.5, 0.01);
    assert!(a.silicone.pockets[0].at_bottom);
    assert_eq!(a.silicone.board_cm3, 0.0);
    let text = findings::render_text(&a.report.findings[0]);
    assert!(text.contains("If the master stands on the board"), "{text}");
    // On the board no silicone gets in: no pocket and no finding, 22.5 cm3 closed by the board.
    let on_board = AirSettings {
        board: true,
        ..AirSettings::default()
    };
    let a = check(&cup(), &on_board);
    assert!(a.silicone.pockets.is_empty() && a.report.findings.is_empty());
    assert!(a.silicone.small.is_empty(), "{:?}", a.silicone.small);
    near(a.silicone.board_cm3, 22.5, 0.01);
    assert_eq!(a.silicone.closed_cm3, 0.0);
    // The rim of the cup lies on the board, so it is no level roof; the cup's floor has no
    // silicone under it either.
    assert_eq!(a.silicone.level_roof_cm2, 0.0);
    // A notch 10 mm wide and 5 mm high through the rim lets the silicone in, up to its top: the
    // 20 mm above stay, 30 x 30 x 20 mm = 18 cm3.
    let notch = ([0.0, 15.0, 0.0], [5.0, 25.0, 5.0]);
    let room = ([5.0, 5.0, 0.0], [35.0, 35.0, 25.0]);
    let a = check(&cut_box([40.0, 40.0, 30.0], &[room, notch]), &on_board);
    near(a.silicone.pockets[0].volume_cm3, 18.0, 0.01);
    assert!(!a.silicone.pockets[0].at_bottom);
    assert_eq!(a.silicone.board_cm3, 0.0);
    // A closed void is still a closed void, and a pocket above the board is still a pocket: the
    // blind pocket in a block that stands 10 mm higher on a foot.
    let void = ([10.0, 10.0, 12.0], [20.0, 20.0, 22.0]);
    let pocket = ([25.0, 10.0, 10.0], [35.0, 20.0, 20.0]);
    let under = ([20.0, 0.0, 0.0], [40.0, 40.0, 10.0]);
    let a = check(
        &cut_box([40.0, 40.0, 30.0], &[void, pocket, under]),
        &on_board,
    );
    near(a.silicone.closed_cm3, 1.0, 0.03);
    near(a.silicone.pockets[0].volume_cm3, 1.0, 0.03);
    assert_eq!(a.silicone.board_cm3, 0.0);
    let part = save("cup.json", &cup());
    let text = run(&[&part, "--board"]).expect("text");
    assert!(text.contains("+Z up: 0 pocket(s), 0.00 cm3"), "{text}");
    assert!(text.contains("the board closes 22.50 cm3"), "{text}");
    assert!(!text.contains("[RESIN-AIR]"), "{text}");
}

#[test]
fn a_vacuum_after_the_pour_leaves_a_small_share() {
    // 30 mbar of 1013.25 are left: 3.6 cm3 x 30 / 1013.25 = 0.1066 cm3.
    assert!((after_vacuum(3.6, 30.0) - 0.106_587).abs() < 1e-6);
    assert_eq!(after_vacuum(3.6, 1013.25), 3.6);
    let part = data("examples/blind-pocket.brep.json");
    let text = run(&[&part, "--vacuum", "30"]).expect("text");
    assert!(text.contains("with 30 mbar left"), "{text}");
    assert!(text.contains("about 0.11 cm3 stays"), "{text}");
    // Then 4 bar on what is left: 0.1066 x 1.01325 / 5.01325 = 0.0215 cm3.
    let text = run(&[&part, "--vacuum", "30", "--pressure", "4"]).expect("text");
    assert!(text.contains("the air shrinks to 0.022 cm3"), "{text}");
    assert!(text.contains("still not vented"), "{text}");
    assert!(text.contains("0.01 bar for each 100 mm"), "{text}");
    for bad in ["0", "-5", "1013.3", "x"] {
        let e = run(&[&part, "--vacuum", bad]).expect_err("refused");
        assert!(e.contains("above 0 and no more than 1013.25"), "{bad}: {e}");
    }
}

#[test]
fn a_pocket_of_the_filling_shrinks_under_pressure() {
    // The medallion filled rim up: its center keeps (pi x 12^2 x 1.6 - 15.9) mm3 = 0.708 cm3
    // (tests/air.rs). At one atmosphere above the atmosphere half of it is left.
    let part = data("examples/medallion.brep.json");
    let b = machinability::reader::load(&part).expect("part");
    let s = AirSettings {
        silicone_up: DOWN,
        ..AirSettings::default()
    };
    let kept = check(&b, &s).fill.pockets[0].volume_cm3;
    near(kept, 0.708, 0.01);
    assert!((pressed(kept, 1.01325) - kept / 2.0).abs() < 1e-12);
    let text = run(&[&part, "--silicone-up", "-z", "--pressure", "1.01325"]).expect("text");
    let what = format!("the mold filled with +Z up keeps {kept:.2} cm3 of air");
    assert!(text.contains(&what), "{text}");
    let left = format!("the air shrinks to {:.2} cm3", kept / 2.0);
    assert!(text.contains(&left), "{text}");
}

#[test]
fn both_pours_can_rise_the_same_way() {
    // The blind pocket faces down in both pours. The silicone keeps 3.6 cm3 in it; the filling
    // rises to the part's top, which is the opening, and keeps none.
    let part = data("examples/blind-pocket.brep.json");
    let text = run(&[&part, "--silicone-up", "+z", "--fill-up", "+z"]).expect("text");
    assert!(text.contains("silicone over the master, +Z up: 1 pocket(s), 3.60 cm3"));
    assert!(
        text.contains("filling the mold, +Z up: 0 pocket(s), 0.00 cm3"),
        "{text}"
    );
    // The default way of the filling is written without a negative zero.
    let json = run(&[&part, "--format", "json"]).expect("json");
    assert!(!json.contains("-0.0"), "{json}");
    let v: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    assert_eq!(v["fill"]["up"], serde_json::json!([0.0, 0.0, -1.0]));
}

#[test]
fn a_ring_groove_round_a_post_poured_along_its_axis() {
    // A post of 20 mm radius with a groove 10 mm deep from z = 10 to 20. The groove is open to
    // the side over its whole height, so it is no pocket; its roof is level, pi x (20^2 - 10^2)
    // = 942 mm2. On the board the post's own foot has no silicone under it.
    let on_board = AirSettings {
        board: true,
        ..AirSettings::default()
    };
    let square = [[10.0, 10.0], [10.0, 20.0], [20.0, 20.0]];
    let a = check(&post(square), &on_board);
    assert!(a.silicone.pockets.is_empty(), "{:?}", a.silicone.pockets);
    near(a.silicone.level_roof_cm2, PI * 3.0, 0.03);
    // Clear of the board the foot is level roof too: pi x 20^2 more.
    let a = check(&post(square), &AirSettings::default());
    near(a.silicone.level_roof_cm2, PI * 7.0, 0.03);
    // A roof that rises by 5 mm to the post's core keeps a ring of air above the groove's
    // mouth. By hand, with the height 5 (20 - r) / 10 over the radius r from 10 to 20:
    // 2 pi x 5 / 10 x (20^3 / 6 - 20 x 10^2 / 2 + 10^3 / 3) = 2094 mm3.
    let a = check(&post([[10.0, 10.0], [10.0, 25.0], [20.0, 20.0]]), &on_board);
    assert_eq!(a.silicone.pockets.len(), 1, "{:?}", a.silicone.pockets);
    near(a.silicone.pockets[0].volume_cm3, PI * 2.0 / 3.0, 0.02);
    assert!((a.silicone.pockets[0].height_mm - 5.0).abs() < 0.03);
    assert!(a.silicone.level_roof_cm2 < 0.1, "{:?}", a.silicone);
}

/// A post of 20 mm radius and 40 mm high round Z, with a groove of this outline from (20, 10).
fn post(groove: [[f64; 2]; 3]) -> Brep {
    let mut outline = vec![[0.0, 0.0], [20.0, 0.0], [20.0, 10.0]];
    outline.extend(groove);
    outline.extend([[20.0, 40.0], [0.0, 40.0]]);
    turned(&outline)
}

#[test]
fn a_recess_too_low_to_measure_is_counted_and_its_roof_is_named() {
    // A recess 100 x 100 mm and 0.09 mm deep, facing down: 0.9 cm3, but under the 0.1 mm of the
    // reader's mesh. It is one of the small high points, and its 100 cm2 are level roof, with the
    // 44 cm2 of the face round it.
    let recess = ([10.0, 10.0, 0.0], [110.0, 110.0, 0.09]);
    let b = cut_box([120.0, 120.0, 10.0], &[recess]);
    let a = check(&b, &AirSettings::default());
    assert!(a.silicone.pockets.is_empty(), "{:?}", a.silicone.pockets);
    assert_eq!(a.silicone.small.len(), 1);
    near(a.silicone.level_roof_cm2, 144.0, 0.025);
    let text = run(&[&save("recess.json", &b)]).expect("text");
    assert!(text.contains("1 more high point(s) with a pocket under 0.1 mm high"));
    assert!(
        text.contains("cm2 of the master face straight down"),
        "{text}"
    );
}
