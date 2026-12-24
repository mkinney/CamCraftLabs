//! `check-part` for other plugins (CamCraftLabs#1228): its parameters, the part read from
//! SolidCraft's lists, and what it refuses. The real host runs it in package-tests/check-part-*.json.

use moldability_plugin::check_part::{check, chosen, draft_used, shorten, wanted};
use moldability_plugin::direct::{Listed, brep};
use moldability_plugin::mesh_size::chord;
use serde_json::{Value, json};

const SIZE: [f64; 3] = [40.0, 30.0, 10.0];

/// A block from the origin as SolidCraft lists it: six flat faces, two triangles each, in the order
/// of the faces.
fn block() -> Listed {
    let corner = |i: usize| [0, 1, 2].map(|k| if i >> k & 1 == 1 { SIZE[k] } else { 0.0 });
    // The corners of each side, right-handed outwards.
    let sides: [([usize; 4], [f64; 3]); 6] = [
        ([0, 2, 3, 1], [0.0, 0.0, -1.0]),
        ([4, 5, 7, 6], [0.0, 0.0, 1.0]),
        ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
        ([2, 6, 7, 3], [0.0, 1.0, 0.0]),
        ([0, 4, 6, 2], [-1.0, 0.0, 0.0]),
        ([1, 3, 7, 5], [1.0, 0.0, 0.0]),
    ];
    let mid = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|k| (a[k] + b[k]) / 2.0);
    let dist = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt();
    let (mut faces, mut triangles, mut edges) = (Vec::new(), Vec::new(), Vec::new());
    for (i, (q, n)) in sides.iter().enumerate() {
        let c = q.map(corner);
        faces.push(json!({
            "index": i, "name": format!("Block:{i}"), "surface_type": "plane", "exact": true,
            "area": dist(c[0], c[1]) * dist(c[1], c[2]), "plane_normal": n,
            "centroid": mid(c[0], c[2]), "point": mid(c[0], c[2])
        }));
        triangles.push(json!([q[0], q[1], q[2]]));
        triangles.push(json!([q[0], q[2], q[3]]));
        for k in 0..4 {
            let (a, b) = (q[k], q[(k + 1) % 4]);
            if a < b {
                let (a, b) = (corner(a), corner(b));
                edges.push(json!({"start": a, "end": b, "mid": mid(a, b), "length": dist(a, b)}));
            }
        }
    }
    let positions: Vec<Value> = (0..8).map(|i| json!(corner(i))).collect();
    Listed {
        faces: json!({ "faces": faces }),
        edges: json!({ "edges": edges }),
        mesh: json!({"positions": positions, "triangles": triangles}),
    }
}

#[test]
fn a_block_is_read_from_its_lists() {
    let b = brep(&[(block(), 0.1)]).expect("read");
    assert_eq!((b.faces.len(), b.edges.len()), (6, 12));
    assert!((b.volume - 12_000.0).abs() < 1e-6, "{}", b.volume);
    assert!(b.faces.iter().all(|f| f.triangles.len() == 2));
    assert!(b.edges.iter().all(|e| e.line && e.faces.len() == 2));
    // Each edge has the outward normals of its two faces.
    for e in &b.edges {
        let n = e.normals.expect("normals");
        assert_eq!(n, [b.faces[e.faces[0]].normal, b.faces[e.faces[1]].normal]);
    }
}

#[test]
fn the_reply_names_the_faces_and_the_draft_it_asked_for() {
    let ask = wanted(&json!({"material": "pp", "pull": "+z", "parting": 0.0})).expect("params");
    let bodies = ["Block".to_string()];
    let c = check(&ask.settings, &bodies, &[(block(), 0.1)], None).expect("check");
    assert_eq!(c.reply["checked"], true);
    assert_eq!(
        c.reply["draft_used"],
        json!({"outside_deg": 0.5, "inside_deg": 1.0})
    );
    let findings = c.reply["findings"].as_array().expect("findings");
    let draft = findings
        .iter()
        .find(|f| f["rule_id"] == "MOLD-DRAFT")
        .expect("straight walls have no draft");
    let mut faces: Vec<&str> = draft["faces"]
        .as_array()
        .expect("faces")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    faces.sort_unstable();
    assert_eq!(faces, ["Block:2", "Block:3", "Block:4", "Block:5"]);
}

#[test]
fn a_mesh_that_does_not_fit_the_faces_is_refused() {
    // Moved, as the mesh of a part in a moved component is.
    let mut moved = block();
    for p in moved.mesh["positions"].as_array_mut().expect("positions") {
        p[0] = json!(p[0].as_f64().expect("x") + 5.0);
    }
    assert!(brep(&[(moved, 0.1)]).is_err());
    let mut short = block();
    short.mesh["triangles"].as_array_mut().expect("list").pop();
    assert!(brep(&[(short, 0.1)]).is_err());
    let mut other_order = block();
    other_order.mesh["triangles"]
        .as_array_mut()
        .expect("list")
        .rotate_left(2);
    assert!(brep(&[(other_order, 0.1)]).is_err());
}

#[test]
fn the_parting_is_an_exact_coordinate() {
    let parting = |p: Value| wanted(&p).map(|w| w.settings.parting);
    assert_eq!(parting(json!({})), Ok(None));
    assert_eq!(parting(json!({"parting": null})), Ok(None));
    assert_eq!(parting(json!({"parting": -3.5})), Ok(Some(-3.5)));
    assert!(parting(json!({"parting": "low"})).is_err());
}

#[test]
fn bad_parameters_are_named() {
    let error = |p: Value| wanted(&p).err().expect("refused");
    assert!(error(json!({"material": 5})).contains("material"));
    assert!(error(json!({"material": "nonsense"})).contains("nonsense"));
    assert!(error(json!({"bodies": "Block"})).contains("bodies"));
    assert!(error(json!({"bodies": [1]})).contains("bodies"));
}

#[test]
fn only_bodies_of_the_design_are_checked() {
    let design = || vec!["A".to_string(), "B".to_string()];
    assert_eq!(chosen(&[], design()), Ok(design()));
    assert_eq!(chosen(&["B".into()], design()), Ok(vec!["B".to_string()]));
    assert!(chosen(&["C".into()], design()).unwrap_err().contains("`C`"));
    assert!(chosen(&[], Vec::new()).is_err());
    let many: Vec<String> = (0..65).map(|i| i.to_string()).collect();
    assert!(chosen(&[], many).unwrap_err().contains("65"));
}

#[test]
fn a_mesh_over_solidcrafts_limit_is_refused_before_it_is_asked_for() {
    assert_eq!(chord(&block().faces), Ok(0.1));
    let ball = json!({"surface_type": "sphere", "area": 1256.6, "sphere": {"radius": 10.0}});
    let balls = |n: usize| json!({"faces": vec![ball.clone(); n]});
    assert_eq!(chord(&balls(1)), Ok(0.1));
    // SolidCraft 0.68.0 gave 17,540 triangles for a plate with 25 balls (50 half balls), over 16,384.
    assert!(chord(&balls(50)).is_err());
    let flat = json!({"surface_type": "plane", "area": 1.0});
    assert!(chord(&json!({"faces": vec![flat; 1501]})).is_err());
    let mesh = json!({"faces": [{"surface_type": "other", "exact": false, "area": 100.0}]});
    assert!(chord(&mesh).unwrap_err().contains("mesh"));
}

#[test]
fn a_long_reply_keeps_its_worst_findings() {
    // SolidCraft ends a run, the caller's too, whose reply is over 1 MiB.
    let of = |n: usize, what: usize| {
        let one = json!({"what": "x".repeat(what), "faces": vec!["F"; 80], "row": "1|0.1"});
        let mut reply = json!({"findings": vec![one; n], "finding_count": n, "hints": [1]});
        shorten(&mut reply);
        reply
    };
    let short = of(3, 10);
    assert_eq!(
        (&short["finding_count"], &short["findings_left_out"]),
        (&json!(3), &json!(0))
    );
    assert_eq!(
        short["findings"][0]["faces"].as_array().map(Vec::len),
        Some(50)
    );
    assert_eq!(short["findings"][0]["row"], Value::Null);
    let many = of(130, 10);
    assert_eq!(
        (&many["finding_count"], &many["findings_left_out"]),
        (&json!(100), &json!(30))
    );
    let wide = of(100, 100_000);
    assert!(wide.to_string().len() < 600_000);
    assert_eq!(
        wide["finding_count"],
        json!(wide["findings"].as_array().map(Vec::len))
    );
}

#[test]
fn the_draft_follows_the_material() {
    let of = |p: Value| draft_used(&wanted(&p).expect("params").settings).expect("draft");
    let glass = of(json!({"material": "pa66-gf"}));
    assert_eq!(glass["outside_deg"], 1.0);
    // The casting rules have a draft of their own.
    assert_eq!(
        of(json!({"process": "rotational", "material": "hdpe"})),
        Value::Null
    );
}
