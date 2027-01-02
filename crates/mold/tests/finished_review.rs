//! The look at a finished silicone mold after its review (CamCraftLabs#961): the silicone under
//! an opening or a parting face, the scale by lengths and by the volume of a mesh, an insert
//! without silicone bodies, and a shrinkage out of range. Each answer is worked by hand.
//! Provenance: our own parts and sums.

#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, brep, cut_box, face};
use machinability::brep::Brep;
use mold::finished::{Body, Cover, Finished, Mold, Piece, SCALE_RULE, finished};
use std::f64::consts::PI;

fn body(name: &str, brep: Brep) -> Body {
    Body {
        name: name.into(),
        brep,
    }
}

fn look(mold: &Mold) -> Result<Finished, String> {
    finished(&mold::rules::rules().expect("rules"), mold)
}

/// A solid turned about Z from its outline (radius, height), with `around` flat sides. A face
/// that stands along Z is a `cylinder` for the reader, one across Z a `plane`.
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
        let mut f = face(k, v, t);
        f.kind = if p[1] == q[1] { "plane" } else { "cylinder" }.into();
        f
    };
    brep((0..outline.len()).map(side).collect())
}

/// The pieces of silicone round this master.
fn pieces(master: &[[f64; 2]], silicone: &[&[[f64; 2]]], around: [usize; 2]) -> Vec<Piece> {
    let mold = Mold {
        master: body("master", turned(master, around[0])),
        silicone: silicone
            .iter()
            .map(|s| body("silicone", turned(s, around[1])))
            .collect(),
        inserts: Vec::new(),
        part: None,
    };
    look(&mold).expect("finished").silicone
}

#[test]
fn a_thin_layer_under_the_opening_is_measured() {
    // A mushroom: a cap of 10 mm radius from z = 20 to 29.5, and a stem of 4 mm that comes out
    // through the top of the block at z = 30. So 0.5 mm of silicone lies over the cap's shoulder.
    let master = [
        [0.0, 20.0],
        [10.0, 20.0],
        [10.0, 29.5],
        [4.0, 29.5],
        [4.0, 35.0],
        [0.0, 35.0],
    ];
    // Faces: 0 below, 1 outside, 2 top, 3 round the stem, 4 over the shoulder, 5 and 6 the cap.
    let block: &[[f64; 2]] = &[
        [0.0, 12.0],
        [20.0, 12.0],
        [20.0, 30.0],
        [4.0, 30.0],
        [4.0, 29.5],
        [10.0, 29.5],
        [10.0, 20.0],
        [0.0, 20.0],
    ];
    // With 4 flat sides every face is exact; then two round meshes that do not match.
    for around in [[4, 4], [32, 25]] {
        let p = &pieces(&master, &[block], around)[0];
        assert_eq!(
            (&p.cavity[..], &p.openings[..]),
            (&[3, 4, 5, 6][..], &[2][..])
        );
        let g = p.to_opening.expect("a layer under the top");
        assert!((g.mm - 0.5).abs() < 1e-9, "{g:?}");
        assert_eq!((g.from_face, g.to_face), (4, 2));
        assert!(g.from[2] == 29.5 && (g.to[2] - 30.0).abs() < 1e-9, "{g:?}");
        // The other number does not see it: 8 mm below, and about 10 mm at the side.
        assert!(p.thinnest.expect("a wall").mm > 7.0, "{p:?}");
    }
}

#[test]
fn the_rim_of_an_opening_gives_no_thin_layer() {
    // A straight pocket of 30 x 25 mm, open at the top: its walls stand square on the top face.
    let cavity = ([10.0, 12.0, 8.0], [40.0, 37.0, 31.0]);
    let master = cut_box([30.0, 25.0, 22.0], &[]);
    let at = |mut b: Brep| {
        for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
            *p = [p[0] + 10.0, p[1] + 12.0, p[2] + 8.0];
        }
        b
    };
    // The same with the top of a higher block cut down round the opening.
    let step: (P, P) = ([8.0, 10.0, 30.0], [45.0, 45.0, 41.0]);
    for block in [
        cut_box([60.0, 50.0, 30.0], &[cavity]),
        cut_box([60.0, 50.0, 40.0], &[cavity, step]),
    ] {
        let mold = Mold {
            master: body("master", at(master.clone())),
            silicone: vec![body("block", block)],
            inserts: Vec::new(),
            part: None,
        };
        let p = &look(&mold).expect("finished").silicone[0];
        assert!(!p.openings.is_empty() && p.to_opening.is_none(), "{p:?}");
        assert!((p.thinnest.expect("a wall").mm - 8.0).abs() < 1e-9);
    }
    // A cone that is narrower at the opening: the silicone leans over it and runs out to nothing
    // at the rim. The cone face meets the top face, so the lip is left out, not called 0.
    let cone = [
        [0.0, 10.0],
        [10.0, 10.0],
        [4.0, 30.0],
        [4.0, 35.0],
        [0.0, 35.0],
    ];
    let block: &[[f64; 2]] = &[
        [0.0, 0.0],
        [20.0, 0.0],
        [20.0, 30.0],
        [4.0, 30.0],
        [10.0, 10.0],
        [0.0, 10.0],
    ];
    let p = &pieces(&cone, &[block], [16, 16])[0];
    assert_eq!((&p.cavity[..], &p.openings[..]), (&[3, 4][..], &[2][..]));
    assert!(p.to_opening.is_none(), "{p:?}");
}

#[test]
fn a_thin_layer_under_the_parting_face() {
    // Parted at z = 15. A flange of 10 mm radius from z = 10 to 14 lies in the lower half, 1 mm
    // under the parting face; the body of 4 mm radius goes on to z = 25 in the upper half.
    let master = [
        [0.0, 10.0],
        [10.0, 10.0],
        [10.0, 14.0],
        [4.0, 14.0],
        [4.0, 25.0],
        [0.0, 25.0],
    ];
    // Faces: 0 below, 1 outside, 2 the parting face, 3 round the body, 4 over the flange, 5, 6.
    let low: &[[f64; 2]] = &[
        [0.0, 0.0],
        [20.0, 0.0],
        [20.0, 15.0],
        [4.0, 15.0],
        [4.0, 14.0],
        [10.0, 14.0],
        [10.0, 10.0],
        [0.0, 10.0],
    ];
    // Faces: 0 over the body, 1 round it, 2 the parting face, 3 outside, 4 top.
    let high: &[[f64; 2]] = &[
        [0.0, 25.0],
        [4.0, 25.0],
        [4.0, 15.0],
        [20.0, 15.0],
        [20.0, 30.0],
        [0.0, 30.0],
    ];
    let p = pieces(&master, &[low, high], [4, 4]);
    let g = p[0].to_opening.expect("a layer under the parting face");
    assert!((g.mm - 1.0).abs() < 1e-9, "{g:?}");
    assert_eq!((g.from_face, g.to_face), (4, 2));
    // The upper half stands square on the parting face, with 5 mm over the body.
    assert_eq!(p[1].openings, [2]);
    assert!(p[1].to_opening.is_none(), "{:?}", p[1]);
    assert!((p[1].thinnest.expect("a wall").mm - 5.0).abs() < 1e-9);
}

/// What `finished` says of this master beside this part: the scale and the finding's two texts.
fn scale(master: Brep, part: Brep, pct: f64) -> (mold::finished::Scale, Option<[String; 2]>) {
    let mold = Mold {
        master: body("master", master),
        silicone: Vec::new(),
        inserts: Vec::new(),
        part: Some((body("part", part), pct)),
    };
    let f = look(&mold).expect("finished");
    let texts = f.report.findings.first().map(|one| {
        one.validate().expect("a whole finding");
        assert_eq!(one.rule_id, SCALE_RULE);
        let measured = one.why.measured.clone().unwrap_or_default();
        [one.what.clone(), measured]
    });
    (f.scale.expect("a scale"), texts)
}

fn flat_box(size: P) -> Brep {
    let mut b = cut_box(size, &[]);
    b.faces.iter_mut().for_each(|f| f.kind = "plane".into());
    b
}

/// A rod of the radius `r` and the height `h` along Z, with `around` sides. `exact` gives it the
/// volume of the true cylinder, as the STEP reader of the command line does.
fn rod(r: f64, h: f64, around: usize, exact: bool) -> Brep {
    let mut b = turned(&[[0.0, 0.0], [r, 0.0], [r, h], [0.0, h]], around);
    b.volume = if exact { PI * r * r * h } else { 0.0 };
    b
}

#[test]
fn a_flat_part_is_held_to_its_lengths() {
    // A cube of 10 mm, its master 3 % longer along X alone, for a shrinkage of 1 %. By volume
    // that is 1.03^(1/3) = 1.0099, which fits 1.0100; but X must be 10.100 to 10.101 mm, not 10.3.
    let (s, texts) = scale(flat_box([10.3, 10.0, 10.0]), flat_box([10.0; 3]), 1.0);
    assert!(s.volume_exact && (s.by_volume - 1.03f64.cbrt()).abs() < 1e-12);
    let [what, _] = texts.expect("a finding");
    assert!(
        what.contains("its lengths do not (X 1.0300, Y 1.0000, Z 1.0000)"),
        "{what}"
    );
    // 0.002 mm too long is the rounding of a file, 0.02 mm is not.
    let x = |more: f64| {
        scale(
            flat_box([10.1 + more, 10.1, 10.1]),
            flat_box([10.0; 3]),
            1.0,
        )
        .1
    };
    assert_eq!(x(0.0), None);
    assert_eq!(x(0.002), None);
    assert!(x(0.02).is_some());
    // The same cube when the reader calls no face a plane: 0.2 mm are allowed, as before.
    let (_, texts) = scale(cut_box([10.3, 10.0, 10.0], &[]), flat_box([10.0; 3]), 1.0);
    assert_eq!(texts, None);
}

#[test]
fn a_round_part_at_the_right_scale_passes() {
    // A rod of 20 mm across, and its master 2 % larger with 25 sides: no corner of the master lies
    // at -X, so its mesh is 10.2 * (1 - cos(180 / 25)) = 0.080 mm short there. Along Z both end
    // on planes and the height is exact.
    let (s, texts) = scale(rod(10.2, 20.4, 25, true), rod(10.0, 20.0, 32, true), 2.0);
    assert_eq!(texts, None, "{s:?}");
    assert!(s.volume_exact && (s.by_volume - 1.02).abs() < 1e-12);
    assert!((s.along_xyz[0] - 1.016).abs() < 1e-4 && (s.along_xyz[2] - 1.02).abs() < 1e-12);
    // A master of 1.019 across and 1.023 high: by volume (1.019^2 * 1.023)^(1/3) = 1.0203 fits.
    // Across, 20.38 mm is within 0.2 mm of 20.4. The height between two flat ends is exact: it
    // must be 20.400 to 20.408 mm, and is 20.46.
    let (_, texts) = scale(rod(10.19, 20.46, 25, true), rod(10.0, 20.0, 32, true), 2.0);
    let [what, _] = texts.expect("a finding");
    assert!(
        what.contains("its lengths do not") && what.contains("Z 1.0230"),
        "{what}"
    );
}

#[test]
fn the_volume_of_a_mesh_is_not_held_to_the_exact_limit() {
    // A rod of 10 mm across with 48 sides, and its master at 1.02 with 16 sides. A mesh with n
    // sides has sin(360 / n) / (2 pi / n) of the round volume: 0.97450 for 16 and 0.99714 for 48.
    // So by the meshes the scale reads 1.02 * (0.97450 / 0.99714)^(1/3) = 1.0122, with nothing
    // wrong. It may be off by 0.1 * (2 / 5.1 + 2 / 5) / 3 = 0.0264 (a little more, since the
    // meshes are smaller than the rods), and 0.0005.
    let (s, texts) = scale(rod(5.1, 20.4, 16, false), rod(5.0, 20.0, 48, false), 2.0);
    assert_eq!(texts, None, "{s:?}");
    assert!(
        !s.volume_exact && (s.by_volume - 1.0122).abs() < 1e-4,
        "{s:?}"
    );
    assert!((s.volume_off - 0.0269).abs() < 5e-4, "{s:?}");
    // The other way round, a master at 1.012 reads 1.012 * 1.00769 = 1.0198 and looks right by
    // the meshes. The height between the flat ends shows it: 20.24 mm, not 20.4. The text does
    // not say that the volume is right.
    let (s, texts) = scale(rod(5.06, 20.24, 48, false), rod(5.0, 20.0, 16, false), 2.0);
    let [what, _] = texts.expect("a finding");
    assert!(
        !s.volume_exact && (s.by_volume - 1.0198).abs() < 1e-4,
        "{s:?}"
    );
    assert!(
        what.contains("cannot say") && what.contains("Z 1.0120"),
        "{what}"
    );
    // With exact volumes the volume shows it too.
    let (s, texts) = scale(rod(5.06, 20.24, 48, true), rod(5.0, 20.0, 16, true), 2.0);
    let [what, measured] = texts.expect("a finding");
    assert!(s.volume_exact && s.volume_off == 0.0005, "{s:?}");
    assert!(what.contains("is 1.0120 times"), "{what}");
    assert!(
        measured.starts_with("1.0120 times by volume;"),
        "{measured}"
    );
    // A master at 1.06 is found from the meshes too, and the text says how good the number is:
    // 1.06 * 0.99237 = 1.0519, above 1.0204 + 0.0269.
    let (_, texts) = scale(rod(5.3, 21.2, 16, false), rod(5.0, 20.0, 48, false), 2.0);
    let [what, measured] = texts.expect("a finding");
    assert!(what.contains("is 1.0519 times"), "{what}");
    assert!(
        measured.starts_with("1.0519 times by the volume of the meshes, good to 0.02"),
        "{measured}"
    );
    // A body of planes alone has an exact mesh, so a file without a volume does no harm.
    let (s, texts) = scale(flat_box([10.0; 3]), flat_box([10.0; 3]), 0.1);
    assert!(s.volume_exact && texts.is_some(), "{s:?}");
}

#[test]
fn a_shrinkage_out_of_range_is_refused_by_the_library_too() {
    for pct in [100.0, 10.5, -11.0, f64::NAN, f64::INFINITY] {
        let mold = Mold {
            master: body("master", flat_box([10.0; 3])),
            silicone: Vec::new(),
            inserts: Vec::new(),
            part: Some((body("part", flat_box([10.0; 3])), pct)),
        };
        let e = look(&mold).expect_err("refused");
        assert!(e.contains("from -10 to 10"), "{pct}: {e}");
    }
}

#[test]
fn an_insert_without_silicone_bodies_is_not_called_covered() {
    let dir = std::env::temp_dir().join(format!("mold-finished-review-{}", std::process::id()));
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
    // A plate 4 mm beside a cube, and no silicone body.
    let master = save("master.json", &flat_box([10.0; 3]));
    let mut plate = flat_box([4.0, 10.0, 10.0]);
    for p in plate.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        p[0] -= 8.0;
    }
    let plate = save("plate.json", &plate);
    // A rod of 10 mm with 16 sides and no volume in its file, beside itself: good to
    // 2 * 0.1 * 2 / (5 * cos(180 / 16)) / 3 + 0.0005 = 0.0277.
    let rod = save("rod.json", &rod(5.0, 20.0, 16, false));
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::finished_cli::run(&args).expect("runs")
    };
    let text = run(&["--master", &master, "--insert", &plate]);
    assert!(text.contains("plate.json: 4.00 mm from the part"), "{text}");
    assert!(
        text.contains("\n    no --silicone was given, so it is not checked"),
        "{text}"
    );
    assert!(!text.contains("[RESIN-INSERT]"), "{text}");
    let json = run(&["--master", &master, "--insert", &plate, "--format", "json"]);
    let v: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    assert_eq!(v["inserts"][0]["cover"], "unknown");
    assert_eq!(Cover::Unknown, Cover::Unknown);
    let text = run(&["--master", &rod, "--part", &rod, "--shrink", "0"]);
    assert!(
        text.contains("\n    a file gives no volume, so the mesh of a round body was measured: the scale by volume is good to 0.0277 only"),
        "{text}"
    );
    assert!(!text.contains('{'), "{text}");
    std::fs::remove_dir_all(&dir).expect("the folder goes");
}
