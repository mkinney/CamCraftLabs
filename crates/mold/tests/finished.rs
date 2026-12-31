//! The look at a finished silicone mold (CamCraftLabs#961, RESIN-INSERT and RESIN-SCALE), on
//! synthetic bodies, each with an answer worked by hand.
//! Provenance: our own parts and sums.

#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, brep, cut_box, face};
use machinability::brep::Brep;
use mold::finished::{Body, Cover, Finished, INSERT_RULE, Mold, SCALE_RULE, finished};
use std::f64::consts::PI;

/// The master is 30 x 25 x 22 mm, with its lowest corner here.
const AT: P = [10.0, 12.0, 8.0];
const SIZE: P = [30.0, 25.0, 22.0];
/// The cavity in the block: open at the top, z = 30.
const CAVITY: (P, P) = (AT, [40.0, 37.0, 31.0]);
const BLOCK: P = [60.0, 50.0, 30.0];

fn moved(mut b: Brep, by: P) -> Brep {
    for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *p = [p[0] + by[0], p[1] + by[1], p[2] + by[2]];
    }
    b
}

/// A box as a reader gives it: each face a plane.
fn a_box(size: P, at: P) -> Brep {
    let mut b = moved(cut_box(size, &[]), at);
    b.faces.iter_mut().for_each(|f| f.kind = "plane".into());
    b
}

fn body(name: &str, brep: Brep) -> Body {
    Body {
        name: name.into(),
        brep,
    }
}

fn look(silicone: Vec<Brep>, inserts: Vec<Brep>) -> Finished {
    let all = |bodies: Vec<Brep>| bodies.into_iter().map(|b| body("body", b)).collect();
    let mold = Mold {
        master: body("master", a_box(SIZE, AT)),
        silicone: all(silicone),
        inserts: all(inserts),
        part: None,
    };
    let f = finished(&mold::rules::rules().expect("rules"), &mold).expect("finished");
    for one in &f.report.findings {
        one.validate().expect("a whole finding");
    }
    f
}

/// The thinnest silicone of a block with these cuts beside the cavity.
fn thinnest(block: P, cuts: &[(P, P)]) -> f64 {
    let cuts: Vec<(P, P)> = [CAVITY].into_iter().chain(cuts.iter().copied()).collect();
    let f = look(vec![cut_box(block, &cuts)], Vec::new());
    f.silicone[0].thinnest.expect("a wall").mm
}

fn near(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-9, "{got}, not {want}");
}

#[test]
fn the_thinnest_silicone_of_a_block() {
    // Walls of 10, 20, 12 and 13 mm, and 8 mm under the cavity.
    let f = look(vec![cut_box(BLOCK, &[CAVITY])], Vec::new());
    let p = &f.silicone[0];
    let g = p.thinnest.expect("a wall");
    near(g.mm, 8.0);
    assert!(g.from[2] == 8.0 && g.to[2] == 0.0, "{g:?}");
    // All of the master but its top, which stands in the opening: 3170 of 3920 mm2.
    near(p.cavity_pct, 100.0 * 3170.0 / 3920.0);
    assert_eq!(p.cavity.len(), 5, "{p:?}");
    // The top of the block round the opening is 8 squares of the test mesh.
    assert_eq!(p.openings.len(), 8, "{p:?}");
    assert!(f.report.findings.is_empty());
}

#[test]
fn a_groove_and_a_pocket_leave_less_silicone_and_a_step_over_air_does_not() {
    // A groove in the top from x = 4 to 7: 3 mm of silicone between it and the cavity.
    near(
        thinnest(BLOCK, &[([4.0, -1.0, 25.0], [7.0, 51.0, 31.0])]),
        3.0,
    );
    // A pocket from below that ends under a corner of the cavity: 3 across, 4 down.
    let below = ([1.0, 1.0, -1.0], [7.0, 11.0, 4.0]);
    near(thinnest(BLOCK, &[below]), (9.0f64 + 1.0 + 16.0).sqrt());
    // The top of a higher block cut down round the opening. The wall of that step stands 2 mm
    // from the cavity, with air between: the 8 mm under the cavity stay the thinnest.
    let step = ([8.0, 10.0, 30.0], [45.0, 45.0, 41.0]);
    near(thinnest([60.0, 50.0, 40.0], &[step]), 8.0);
}

#[test]
fn a_skin_of_silicone_is_measured_and_a_hole_is_named() {
    // 0.1 mm under the cavity: its outside lies as near to the master as the cavity does.
    let block = cut_box(
        [60.0, 50.0, 22.1],
        &[([10.0, 12.0, 0.1], [40.0, 37.0, 23.0])],
    );
    let f = look(vec![moved(block, [0.0, 0.0, 7.9])], Vec::new());
    near(f.silicone[0].thinnest.expect("a wall").mm, 0.1);
    // No silicone at x = 10: the cavity runs out at the side of the block too.
    let hole = cut_box(BLOCK, &[CAVITY, ([-1.0, 20.0, 15.0], [11.0, 25.0, 20.0])]);
    let side = |f: usize| hole.faces[f].vertices.iter().all(|p| p[1] == 20.0);
    let f = look(vec![hole.clone()], Vec::new());
    let named = &f.silicone[0].openings;
    assert!(named.iter().any(|f| side(*f)), "{named:?}");
}

#[test]
fn two_halves_and_a_backing_are_each_taken_alone() {
    // Parted at z = 15: 8 mm under the cavity below; above, 7 mm over nothing but the walls.
    let low = cut_box([60.0, 50.0, 15.0], &[CAVITY]);
    let high = cut_box(
        [60.0, 50.0, 15.0],
        &[([10.0, 12.0, -1.0], [40.0, 37.0, 16.0])],
    );
    let high = moved(high, [0.0, 0.0, 15.0]);
    let backing = a_box([60.0, 50.0, 5.0], [0.0, 0.0, -5.0]);
    let f = look(vec![low, high, backing], Vec::new());
    near(f.silicone[0].thinnest.expect("a wall").mm, 8.0);
    near(f.silicone[1].thinnest.expect("a wall").mm, 10.0);
    assert!(f.silicone[2].cavity.is_empty() && f.silicone[2].thinnest.is_none());
}

/// A solid turned about Z from its outline (radius, height), with `around` flat sides.
fn turned(outline: &[[f64; 2]], around: usize) -> Brep {
    let at = |[r, z]: [f64; 2], i: usize| {
        let a = 2.0 * PI * (i % around) as f64 / around as f64;
        [r * a.cos(), r * a.sin(), z]
    };
    let side = |k: usize| {
        let (p, q) = (outline[k], outline[(k + 1) % outline.len()]);
        let (mut v, mut t) = (Vec::new(), Vec::new());
        for i in 0..around {
            let n = v.len();
            v.extend([at(p, i), at(p, i + 1), at(q, i + 1), at(q, i)]);
            t.extend([[n, n + 1, n + 2], [n, n + 2, n + 3]]);
        }
        face(k, v, t)
    };
    brep((0..outline.len()).map(side).collect())
}

#[test]
fn round_walls_with_meshes_that_do_not_match() {
    // A post of 20 mm in a cup of 30 mm: 5 mm at the side, 7 mm below.
    let master = turned(&[[0.0, 5.0], [10.0, 5.0], [10.0, 30.0], [0.0, 30.0]], 32);
    let cup = [
        [0.0, -2.0],
        [15.0, -2.0],
        [15.0, 30.0],
        [10.0, 30.0],
        [10.0, 5.0],
        [0.0, 5.0],
    ];
    let mold = Mold {
        master: body("master", master),
        silicone: vec![body("cup", turned(&cup, 25))],
        inserts: Vec::new(),
        part: None,
    };
    let f = finished(&mold::rules::rules().expect("rules"), &mold).expect("finished");
    let p = &f.silicone[0];
    assert_eq!((&p.cavity[..], &p.openings[..]), (&[3, 4][..], &[2][..]));
    let g = p.thinnest.expect("a wall");
    assert!((g.mm - 5.0).abs() < 0.2 && g.to_face == 1, "{g:?}");
}

#[test]
fn how_near_an_insert_comes_to_the_part() {
    let block = || vec![cut_box(BLOCK, &[CAVITY])];
    let one = |silicone: Vec<Brep>, insert: Brep| {
        let f = look(silicone, vec![insert]);
        let rules: Vec<_> = f
            .report
            .findings
            .iter()
            .map(|f| f.rule_id.clone())
            .collect();
        assert!(rules.iter().all(|r| r == INSERT_RULE), "{rules:?}");
        (f.inserts[0].cover, f.inserts[0].nearest.mm, rules.len())
    };
    let plate = |x: f64| a_box([4.0, 20.0, 20.0], [x, 15.0, 5.0]);
    // From x = 2 to 6, the part starts at 10: in the silicone, with its pocket or without.
    assert_eq!(one(block(), plate(2.0)), (Cover::Silicone, 4.0, 0));
    let pocket = ([2.0, 15.0, 5.0], [6.0, 35.0, 25.0]);
    let with_pocket = cut_box(BLOCK, &[CAVITY, pocket]);
    assert_eq!(
        one(vec![with_pocket.clone()], plate(2.0)),
        (Cover::Silicone, 4.0, 0)
    );
    // The pocket is then the nearest face behind the cavity.
    let f = look(vec![with_pocket], Vec::new());
    near(f.silicone[0].thinnest.expect("a wall").mm, 4.0);
    // Nothing between the plate and the part.
    let empty = cut_box(BLOCK, &[CAVITY, ([2.0, 14.0, 4.0], [10.0, 36.0, 26.0])]);
    assert_eq!(one(vec![empty], plate(2.0)), (Cover::NoSilicone, 4.0, 1));
    // Flush with the part, through its side, and wholly in it.
    assert_eq!(one(block(), plate(6.0)), (Cover::Touches, 0.0, 1));
    assert_eq!(one(block(), plate(8.0)), (Cover::Touches, 0.0, 1));
    let inner = a_box([4.0, 4.0, 4.0], [20.0, 20.0, 15.0]);
    assert_eq!(one(block(), inner), (Cover::Within, 7.0, 1));
    // Without the silicone the distance alone is given, and nobody knows what covers it.
    assert_eq!(one(Vec::new(), plate(2.0)), (Cover::Unknown, 4.0, 0));
}

#[test]
fn a_thin_cover_counts_wherever_it_lies() {
    // The insert ends at x = 6 and the part starts at 10. The room between them is empty, but for
    // the silicone from `lo` to `hi`.
    let plate = || a_box([4.0, 20.0, 20.0], [2.0, 15.0, 5.0]);
    let cover = |silicone: Vec<Brep>| {
        let f = look(silicone, vec![plate()]);
        near(f.inserts[0].nearest.mm, 4.0);
        let cover = f.inserts[0].cover;
        assert_eq!(
            f.report.findings.len(),
            usize::from(cover != Cover::Silicone)
        );
        cover
    };
    // The room is wider than the insert, then just as wide: the way runs along its corner.
    for [y, z, y2, z2] in [[14.0, 4.0, 36.0, 26.0], [15.0, 5.0, 35.0, 25.0]] {
        let room = |from: f64, to: f64| ([from, y, z], [to, y2, z2]);
        for (lo, hi) in [(9.5, 10.0), (9.99, 10.0), (6.0, 6.5), (7.4, 7.6)] {
            let mut cuts = vec![CAVITY, room(2.0, lo)];
            if hi < 10.0 {
                cuts.push(room(hi, 10.0));
            }
            let silicone = vec![cut_box(BLOCK, &cuts)];
            assert_eq!(cover(silicone), Cover::Silicone, "{y}: {lo} to {hi}");
        }
        let bare = vec![cut_box(BLOCK, &[CAVITY, room(2.0, 10.0)])];
        assert_eq!(cover(bare), Cover::NoSilicone, "{y}");
    }
    // A second piece in the room, just as wide as the insert: the way runs along its outer corner.
    let bare = cut_box(BLOCK, &[CAVITY, ([2.0, 14.0, 4.0], [10.0, 36.0, 26.0])]);
    let flush = a_box([4.0, 20.0, 20.0], [6.0, 15.0, 5.0]);
    assert_eq!(cover(vec![bare, flush]), Cover::Silicone);
}

/// The finding of a master of this size, for a part of 30 x 25 x 22 mm.
fn scale(size: P, pct: f64) -> Option<String> {
    let mold = Mold {
        master: body("master", a_box(size, AT)),
        silicone: Vec::new(),
        inserts: Vec::new(),
        part: Some((body("part", a_box(SIZE, [0.0; 3])), pct)),
    };
    let f = finished(&mold::rules::rules().expect("rules"), &mold).expect("finished");
    let finding = f.report.findings.first()?;
    finding.validate().expect("a whole finding");
    assert_eq!(finding.rule_id, SCALE_RULE);
    Some(finding.what.clone())
}

#[test]
fn the_scale_of_the_master_beside_the_shrinkage() {
    let by = |k: f64| SIZE.map(|x| x * k);
    // 2 % of the casting's size, and 2 % of the mold's.
    assert_eq!(scale(by(1.02), 2.0), None);
    assert_eq!(scale(by(1.0 / 0.98), 2.0), None);
    // A material that grows by 1 %.
    assert_eq!(scale(by(0.99), -1.0), None);
    for (k, pct) in [
        (1.0, 2.0),
        (0.98, 2.0),
        (1.01, -1.0),
        (1.02, 1.0),
        (1.0, 0.1),
    ] {
        let what = scale(by(k), pct).expect("a finding");
        assert!(what.contains(&format!("is {k:.4} times")), "{what}");
    }
    // Longer by 6.1208 % along X alone is 2 % by volume.
    let what = scale([30.0 * 1.02f64.powi(3), 25.0, 22.0], 2.0).expect("a finding");
    assert!(what.contains("X 1.0612, Y 1.0000, Z 1.0000"), "{what}");
}

#[test]
fn what_cannot_be_measured_is_refused() {
    let rules = mold::rules::rules().expect("rules");
    let mut mold = Mold {
        master: body("master.step", a_box(SIZE, [100.0, 0.0, 0.0])),
        silicone: vec![body("block.step", cut_box(BLOCK, &[CAVITY]))],
        inserts: Vec::new(),
        part: None,
    };
    let e = finished(&rules, &mold).expect_err("another place");
    assert!(
        e.contains("no face of the silicone lies on master.step"),
        "{e}"
    );
    mold.master.brep = a_box(SIZE, AT);
    mold.silicone[0].brep.faces.truncate(9);
    let e = finished(&rules, &mold).expect_err("an open mesh");
    assert!(e.contains("block.step is not one closed surface"), "{e}");
}

#[test]
fn the_command_prints_what_it_measured() {
    let dir = std::env::temp_dir().join(format!("mold-finished-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let save = |name: &str, b: &Brep| {
        let faces: Vec<_> = b
            .faces
            .iter()
            .map(|f| {
                serde_json::json!({
                    "id": f.id, "kind": f.kind, "area": f.area, "normal": f.normal,
                    "vertices": f.vertices, "triangles": f.triangles,
                })
            })
            .collect();
        let text = serde_json::json!({"volume": 0.0, "faces": faces, "edges": []}).to_string();
        let path = dir.join(name);
        std::fs::write(&path, text).expect("a file");
        path.to_string_lossy().into_owned()
    };
    let master = save("master.json", &a_box(SIZE, AT));
    let block = save("block.json", &cut_box(BLOCK, &[CAVITY]));
    let plate = save("plate.json", &a_box([4.0, 20.0, 20.0], [2.0, 15.0, 5.0]));
    let flush = save("flush.json", &a_box([4.0, 20.0, 20.0], [6.0, 15.0, 5.0]));
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::finished_cli::run(&args)
    };
    let all = [
        "--master",
        &master,
        "--silicone",
        &block,
        "--insert",
        &plate,
        "--insert",
        &flush,
        "--part",
        &master,
        "--shrink",
        "2",
    ];
    let text = run(&all).expect("text");
    for want in [
        "block.json: thinnest silicone 8.00 mm, from the cavity at faces F",
        "it lies on 81 % of the master's surface; the cavity runs out at F",
        "plate.json: 4.00 mm from the part at its nearest place",
        "the master is 1.0000 times the size of the part by volume",
        "[RESIN-INSERT]",
        "[RESIN-SCALE]",
        "1.0200 times for a shrinkage of 2 %",
        "1.0204 times when",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    assert!(!text.contains('{'), "{text}");
    let json = run(&[&all[..], &["--format", "json"]].concat()).expect("json");
    let v: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    assert_eq!(v["silicone"][0]["thinnest"]["mm"], 8.0);
    assert_eq!(v["inserts"][1]["cover"], "touches");
    for (args, want) in [
        (&["--nope"][..], "unknown argument --nope"),
        (&["--master", &master], "mold finished --master"),
        (&["--silicone", &block], "mold finished --master"),
        (&["--master", &master, "--shrink", "11"], "from -10 to 10"),
        (&["--master", &master, "--shrink", "NaN"], "from -10 to 10"),
        (&["--master", &master, "--shrink", "1"], "go together"),
        (&["--master", &master, "--format", "xml"], "xml"),
        (&["--insert"], "--insert needs a value"),
    ] {
        let e = run(args).expect_err("refused");
        assert!(e.contains(want), "{args:?}: {e}");
    }
    std::fs::remove_dir_all(&dir).expect("the folder goes");
}
