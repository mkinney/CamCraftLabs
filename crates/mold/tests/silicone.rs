//! Silicone molds (CamCraftLabs#236): `--process resin-silicone` writes a silicone block with
//! 12.7 mm walls, split at the parting plane, with keys, a pour spout and vents; a metal goes
//! into silicone only below the silicone's rating, so Zamak is refused until a silicone rated
//! above its melting range is cited.

mod make_common;

use make_common::{made_silicone, part, silicone_settings};
use mold::data::{parse_table, silicone_for_metal};
use mold::fit::Tables;
use mold::make_script::COMMANDS;
use mold::shape::Shape;
use mold::silicone::{GATE_MM, SPOUT_MM, VENT_MM, make, make_with};
use mold::silicone_script::{LOWER_BODY, script};
use serde_json::{Value, json};

const IN: f64 = 25.4;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

fn resin() -> mold::silicone::SiliconeMade {
    made_silicone("boss", "resin-silicone", "smooth-cast-300", "mold-star")
}

#[test]
fn the_silicone_block_has_half_inch_walls_round_the_scaled_part() {
    let m = resin();
    let p = &m.plan;
    // RESIN-BOX: 1/2 in of silicone (Smooth-On Mold Star and Mold Max bulletins, PDF p. 2).
    assert!(close(p.wall_mm, 0.5 * IN));
    let (lo, hi) = part("boss").bbox();
    let sc = |q: [f64; 3], k: usize| p.origin[k] + (q[k] - p.origin[k]) * p.factor;
    for k in 0..3 {
        assert!(close(sc(lo, k) - p.block_min[k], 12.7), "min {k}: {p:?}");
        assert!(close(p.block_max[k] - sc(hi, k), 12.7), "max {k}");
    }
    // The parting plane is at the part's lowest point, as `mold check` puts it.
    assert!(close(p.parting, lo[2]));
}

#[test]
fn the_shrinkage_is_the_resin_plus_the_silicone() {
    let m = resin();
    // Smooth-Cast 300 0.0065-0.01 in/in (middle 0.825 %) plus Mold Star under 0.001 in/in (0.1 %).
    assert!(close(m.plan.shrink_pct, 0.925), "{}", m.plan.shrink_pct);
    assert!(close(m.plan.factor, 1.00925));
    let mut s = silicone_settings("boss", "resin-silicone", "smooth-cast-300", "mold-star");
    s.shrink_pct = Some(1.5);
    let own = make("boss.brep.json", &part("boss"), &s).expect("make");
    assert!(close(own.plan.factor, 1.015));
    let f = own
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MOLD-SHRINK");
    assert!(f.is_some_and(|f| f.what.contains("given")));
    // Mold Max 10-40 shrinks more (0.001-0.004 in/in, middle 0.25 %).
    let tin = made_silicone(
        "boss",
        "resin-silicone",
        "smooth-cast-300",
        "mold-max-10-40",
    );
    assert!(close(tin.plan.shrink_pct, 0.825 + 0.25));
}

#[test]
fn spout_gate_and_vents_reach_the_cavity_and_the_top() {
    let m = resin();
    let p = &m.plan;
    let find = |piece: &str| {
        p.cuts
            .iter()
            .find(|c| c.piece == piece)
            .map(|c| c.shape.clone())
            .expect(piece)
    };
    let Shape::Cylinder {
        base,
        radius,
        height,
        axis,
    } = find("Pour spout")
    else {
        panic!("spout")
    };
    assert_eq!(axis, [0.0, 0.0, 1.0]);
    assert!(close(radius * 2.0, SPOUT_MM));
    // In the middle of the -X wall, from the gate's floor up through the top of the block.
    assert!(close(base[0], p.block_min[0] + p.wall_mm / 2.0));
    assert!(close(base[2], p.parting - GATE_MM / 2.0));
    assert!(base[2] + height > p.block_max[2]);
    let Shape::Cylinder {
        base: gb,
        radius: gr,
        height: gh,
        axis: ga,
    } = find("Gate")
    else {
        panic!("gate")
    };
    assert_eq!(ga, [1.0, 0.0, 0.0]);
    assert!(close(gr * 2.0, GATE_MM) && close(gb[2], p.parting));
    // The gate runs from the spout into the cavity, at the low point of the fill.
    assert!(close(gb[0], base[0]) && close(gb[1], base[1]));
    let cavity_x = p.block_min[0] + p.wall_mm;
    assert!(gb[0] + gh > cavity_x, "the gate meets the cavity");
    // Vents: one per flat top of the boss plate with nothing above it, up through the top.
    let vents: Vec<_> = p
        .cuts
        .iter()
        .filter(|c| c.piece.starts_with("Vent"))
        .collect();
    assert!(vents.len() >= 2, "{vents:?}");
    for v in vents {
        let Shape::Cylinder {
            base,
            radius,
            height,
            ..
        } = v.shape
        else {
            panic!("vent")
        };
        assert!(close(radius * 2.0, VENT_MM));
        assert!(base[2] > p.parting && base[2] + height > p.block_max[2]);
    }
}

#[test]
fn three_keys_on_the_parting_face_join_the_lower_half_and_are_cut_from_the_upper() {
    let m = resin();
    let p = &m.plan;
    assert_eq!(p.keys.len(), 3);
    let inner = (
        [p.block_min[0] + p.wall_mm, p.block_min[1] + p.wall_mm],
        [p.block_max[0] - p.wall_mm, p.block_max[1] - p.wall_mm],
    );
    for k in &p.keys {
        let Shape::Sphere { center, radius } = *k else {
            panic!("key")
        };
        assert!(close(center[2], p.parting) && close(radius, p.wall_mm / 4.0));
        // In the wall, clear of the cavity and the block's sides.
        let out_x = center[0] + radius < inner.0[0] || center[0] - radius > inner.1[0];
        let out_y = center[1] + radius < inner.0[1] || center[1] - radius > inner.1[1];
        assert!(out_x || out_y, "{k:?}");
        assert!(center[0] - radius > p.block_min[0] && center[0] + radius < p.block_max[0]);
        assert!(center[1] - radius > p.block_min[1] && center[1] + radius < p.block_max[1]);
    }
    // Not symmetric: the halves close one way only.
    let mid = [
        (p.block_min[0] + p.block_max[0]) / 2.0,
        (p.block_min[1] + p.block_max[1]) / 2.0,
    ];
    let c: Vec<[f64; 2]> = p
        .keys
        .iter()
        .map(|k| match k {
            Shape::Sphere { center, .. } => [center[0], center[1]],
            _ => [0.0; 2],
        })
        .collect();
    // The upper half turned half a turn, or flipped about either axis, finds no key under one of
    // its seats.
    let moves: [&dyn Fn([f64; 2]) -> [f64; 2]; 3] = [
        &|a| [2.0 * mid[0] - a[0], 2.0 * mid[1] - a[1]],
        &|a| [2.0 * mid[0] - a[0], a[1]],
        &|a| [a[0], 2.0 * mid[1] - a[1]],
    ];
    for f in moves {
        let fits = c.iter().all(|a| {
            c.iter()
                .any(|b| close(b[0], f(*a)[0]) && close(b[1], f(*a)[1]))
        });
        assert!(!fits, "{c:?}");
    }
    // The script: after the split, each key is joined to the lower half and cut from the upper.
    let s = script(p);
    let cmds = s["commands"].as_array().expect("commands");
    let split = cmds
        .iter()
        .position(|c| c["command"] == "solid.split_body")
        .expect("split");
    let spheres: Vec<&Value> = cmds[split + 1..].iter().collect();
    assert_eq!(spheres.len(), 6);
    for pair in spheres.chunks(2) {
        assert_eq!(pair[0]["params"]["operation"], "join");
        assert_eq!(pair[0]["params"]["targets"], json!([LOWER_BODY]));
        assert_eq!(pair[1]["params"]["operation"], "cut");
        assert_eq!(pair[1]["params"]["targets"], json!(["Mold"]));
        assert_eq!(pair[0]["params"]["center"], pair[1]["params"]["center"]);
    }
}

#[test]
fn the_script_uses_only_the_commands_of_section_6_1() {
    let m = resin();
    let s = script(&m.plan);
    for c in s["commands"].as_array().expect("commands") {
        let name = c["command"].as_str().unwrap_or("");
        assert!(COMMANDS.contains(&name), "{name}");
    }
    assert_eq!(s["commands"][0]["command"], "solid.scale");
    assert!(!s["note"].as_str().unwrap_or("").contains('/'));
    let part_s = mold::silicone_script::part_script(&m.plan);
    assert_eq!(part_s["commands"].as_array().map(Vec::len), Some(1));
}

#[test]
fn the_resin_findings_carry_their_sources() {
    let m = resin();
    let ids: Vec<&str> = m
        .report
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    for id in ["RESIN-BOX", "RESIN-DEGAS", "RESIN-INHIBIT", "MOLD-SHRINK"] {
        assert!(ids.contains(&id), "{id}: {ids:?}");
    }
    let doc = |id: &str| {
        m.report
            .findings
            .iter()
            .find(|f| f.rule_id == id)
            .and_then(|f| f.why.source.document.clone())
            .unwrap_or_default()
    };
    assert!(
        doc("RESIN-BOX").contains("PDF p. 2"),
        "{}",
        doc("RESIN-BOX")
    );
    assert!(doc("MOLD-SHRINK").contains("Smooth-Cast 300"));
    assert!(m.plan.notes.iter().any(|n| n.contains("Our own sizes")));
}

#[test]
fn zamak_into_silicone_is_refused_until_a_silicone_rated_above_its_melting_range_is_cited() {
    for process in ["pewter-silicone", "resin-silicone"] {
        for metal in ["zamak-2", "zamak-3", "zamak-5", "za-8", "za-12"] {
            let s = silicone_settings("clean", process, metal, "mold-max-60");
            let e = make("clean.brep.json", &part("clean"), &s).expect_err(metal);
            assert!(
                e.contains("into silicone is refused") && e.contains("OPEN-ZAMAK-GRAVITY"),
                "{process} {metal}: {e}"
            );
        }
    }
    let s = silicone_settings("clean", "pewter-silicone", "zamak-3", "mold-max-60");
    let e = make("clean.brep.json", &part("clean"), &s).expect_err("zamak");
    // Zamak 3 melts up to 387 C (Nyrstar); Mold Max 60 is rated 560 F, about 293 C.
    assert!(e.contains("387 C") && e.contains("293 C"), "{e}");

    // Cite a silicone rated above it (and a pour), and the same make goes through.
    let t = Tables::shipped().expect("tables");
    let mut mats: Value = serde_json::from_str(mold::MATERIALS_JSON).expect("json");
    mats["rows"]["hot-silicone"] = json!({"name": "Hot silicone", "kind": "silicone", "values": {
        "service": {"max": 450, "unit": "C", "src": "moldmax", "page": "PDF p. 1", "checked": true},
        "shrink": {"max": 0.001, "unit": "in/in", "src": "moldmax", "page": "PDF p. 1", "checked": true}}});
    let mut procs: Value = serde_json::from_str(mold::PROCESSES_JSON).expect("json");
    let row = &mut procs["rows"]["pewter-silicone"];
    row["mold_materials"] = json!(["mold-max-60", "hot-silicone"]);
    row["materials"] = json!(["pewter-low-melt", "zamak-3"]);
    let table = |v: &Value| parse_table("t", &v.to_string()).expect("table");
    let rated_only = Tables {
        materials: table(&mats),
        processes: table(&procs),
        ..t
    };
    let e = make_with("clean.brep.json", &part("clean"), &s, &rated_only).expect_err("no pour");
    assert!(e.contains("no pour temperature"), "{e}");
    mats["rows"]["zamak-3"]["values"]["pour"] =
        json!({"max": 420, "unit": "C", "src": "nyrstar", "page": "PDF p. 1", "checked": true});
    let t = Tables {
        materials: table(&mats),
        ..rated_only
    };
    let metal = &t.materials.rows["zamak-3"];
    let (id, gap) = silicone_for_metal(
        &t.processes.rows["pewter-silicone"],
        "zamak-3",
        metal,
        &t.materials,
    )
    .expect("cited");
    assert_eq!((id.as_str(), gap), ("hot-silicone", 30.0));
    let mut s = s;
    s.mold_material = None;
    let m = make_with("clean.brep.json", &part("clean"), &s, &t).expect("zamak in hot silicone");
    assert_eq!(m.plan.mold_material, "hot-silicone");
    assert_eq!(m.plan.pour_gap_c, Some(30.0));
}

#[test]
fn low_melting_pewter_goes_into_mold_max_60_and_the_rest_is_refused() {
    let mut s = silicone_settings("clean", "pewter-silicone", "pewter-low-melt", "mold-max-60");
    // materials.json gives no shrinkage for the pewter: the tool asks for one.
    let e = make("clean.brep.json", &part("clean"), &s).expect_err("shrink");
    assert!(e.contains("--shrink"), "{e}");
    s.shrink_pct = Some(0.5);
    let m = make("clean.brep.json", &part("clean"), &s).expect("pewter");
    // About 290 C (Smooth-On tutorial) under 560 F (Mold Max 60): no margin added.
    let gap = m.plan.pour_gap_c.expect("gap");
    assert!(gap > 0.0 && gap < 5.0, "{gap}");
    assert!(
        m.plan
            .notes
            .iter()
            .any(|n| n.contains("OPEN-PEWTER-MARGIN"))
    );
    let ids: Vec<&str> = m
        .report
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    assert!(
        ids.contains(&"CAST-DRY") && ids.contains(&"CAST-SHRINK"),
        "{ids:?}"
    );
    assert!(!ids.contains(&"RESIN-INHIBIT"), "{ids:?}");
    // The pewter alloys melt up to 560 F (McCreight p. 89), the rating of Mold Max 60: an alloy
    // still melting at the rating cannot be poured below it, and is refused.
    let p = silicone_settings("clean", "pewter-silicone", "pewter", "mold-max-60");
    let e = make("clean.brep.json", &part("clean"), &p).expect_err("pewter");
    assert!(e.contains("into silicone is refused"), "{e}");
}

#[test]
fn bad_silicone_settings_are_refused() {
    let base = || silicone_settings("boss", "resin-silicone", "smooth-cast-300", "mold-star");
    let run = |s: &mold::make::MakeSettings| make("boss.brep.json", &part("boss"), s);
    let mut s = base();
    s.machine = "morgan-g100t".into();
    assert!(run(&s).is_err_and(|e| e.contains("--machine")));
    let mut s = base();
    s.add_draft = true;
    assert!(run(&s).is_err_and(|e| e.contains("--add-draft")));
    let mut s = base();
    s.check.material = "pp".into();
    assert!(run(&s).is_err_and(|e| e.contains("casting resin or a metal")));
    let mut s = base();
    s.mold_material = Some("sika-ec415".into());
    assert!(run(&s).is_err_and(|e| e.contains("--mold-material")));
    let mut s = base();
    s.check.pull = [1.0, 0.0, 0.0];
    assert!(run(&s).is_err_and(|e| e.contains("+Z")));
    let mut s = base();
    s.check.parting = Some(1000.0);
    assert!(run(&s).is_err_and(|e| e.contains("outside the part")));
    let mut s = base();
    s.process = "injection".into();
    assert!(run(&s).is_err());
    // No material: the process's first (Smooth-Cast 300); no silicone: its first (Mold Star).
    let mut s = base();
    s.check.material = String::new();
    s.mold_material = None;
    let m = run(&s).expect("defaults");
    assert_eq!(
        (m.plan.material.as_str(), m.plan.mold_material.as_str()),
        ("smooth-cast-300", "mold-star")
    );
}
