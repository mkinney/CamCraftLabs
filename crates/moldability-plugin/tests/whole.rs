//! A part whose mesh comes in another order than its faces is checked for a silicone mold as one
//! face (whole.rs, CamCraftLabs#961), and for every other process it is refused as before.
//! Provenance: our own tests on our own block (tests/listed).

use moldability_plugin::direct::{Listed, brep};
use moldability_plugin::options::settings;
use moldability_plugin::{check_part, whole};
use serde_json::json;

mod listed;
use listed::block;

/// The block with its triangles in the opposite order: each face's own are no longer at its place.
fn shuffled() -> Listed {
    let mut b = block();
    b.mesh["triangles"]
        .as_array_mut()
        .expect("triangles")
        .reverse();
    b
}

#[test]
fn a_mesh_in_another_order_is_read_as_one_face() {
    assert!(brep(&[(shuffled(), 0.1)]).is_err());
    let (b, as_one) = whole::or_whole(&[(shuffled(), 0.1)]).expect("one face");
    assert!(as_one);
    assert_eq!((b.faces.len(), b.edges.len()), (1, 0));
    assert!((b.volume - 12_000.0).abs() < 1e-6, "{}", b.volume);
    assert!(
        (b.faces[0].area - 3_800.0).abs() < 1e-6,
        "{}",
        b.faces[0].area
    );
    // A part that direct.rs takes keeps its faces.
    let (b, as_one) = whole::or_whole(&[(block(), 0.1)]).expect("faces");
    assert!(!as_one);
    assert_eq!(b.faces.len(), 6);
}

#[test]
fn an_open_or_moved_mesh_is_still_refused() {
    let mut open = shuffled();
    open.mesh["triangles"]
        .as_array_mut()
        .expect("triangles")
        .pop();
    assert!(whole::or_whole(&[(open, 0.1)]).is_err());
    let mut moved = shuffled();
    for p in moved.mesh["positions"].as_array_mut().expect("positions") {
        p[0] = json!(p[0].as_f64().expect("x") + 3.0);
    }
    assert!(whole::or_whole(&[(moved, 0.1)]).is_err());
    let mut inside_out = shuffled();
    for t in inside_out.mesh["triangles"]
        .as_array_mut()
        .expect("triangles")
    {
        let (a, b) = (t[0].clone(), t[1].clone());
        (t[0], t[1]) = (b, a);
    }
    assert!(whole::or_whole(&[(inside_out, 0.1)]).is_err());
}

#[test]
fn only_the_check_for_a_silicone_mold_takes_it() {
    let bodies = ["Block".to_string()];
    let ask = |process: &str, material: &str| {
        let s = settings(&json!({"process": process, "material": material, "pull": "+z"}))
            .expect("settings");
        check_part::check(&s, &bodies, &[(shuffled(), 0.1)], None)
    };
    let c = ask("resin-silicone", "resin-own").expect("checked");
    assert_eq!(c.reply["whole_mesh"], true);
    assert_eq!(c.reply["checked"], true);
    // The reply says what the check could not judge, for a program that has no panel to read
    // (CamCraftLabs#1693).
    let open = c.reply["open"].as_array().expect("open");
    assert!(
        open.iter()
            .any(|x| x.as_str().is_some_and(|x| x.contains("as one surface"))),
        "{open:?}"
    );
    let lines = c.reply["silicone"]["lines"].as_array().expect("lines");
    assert!(
        lines[1].as_str().expect("text").contains("as one surface"),
        "{lines:?}"
    );
    assert_eq!(c.reply["silicone"]["pockets"], json!([0, 0]));
    for f in c.reply["findings"].as_array().into_iter().flatten() {
        assert_eq!(f["faces"], json!([]), "{f}");
    }
    // Its stretch is not measured, so nothing found is not "Ready to make".
    let steps = &c.panel.steps;
    assert!(steps.open.iter().any(|x| x.contains("as one surface")));
    assert_eq!(steps.top()[0], "Not ready: check incomplete");
    assert!(ask("injection", "pp").is_err());
    // The same block in the order of its faces says nothing of it.
    let s = settings(&json!({"process": "resin-silicone", "material": "resin-own", "pull": "+z"}))
        .expect("settings");
    let c = check_part::check(&s, &bodies, &[(block(), 0.1)], None).expect("checked");
    assert!(c.reply.get("whole_mesh").is_none());
    assert_eq!(c.reply["open"], json!([]));
}

#[test]
fn a_piece_of_a_built_mold_is_read_by_its_smooth_patches() {
    let b = whole::in_patches(&shuffled()).expect("patches");
    assert_eq!(
        b.faces.len(),
        6,
        "the six sides, each ending at its sharp sides"
    );
    assert!((b.volume - 12_000.0).abs() < 1e-6, "{}", b.volume);
    let area: f64 = b.faces.iter().map(|f| f.area).sum();
    assert!((area - 3_800.0).abs() < 1e-6, "{area}");
    for (i, f) in b.faces.iter().enumerate() {
        assert_eq!((f.id, f.triangles.len(), f.vertices.len()), (i, 2, 4));
        let along = f.normal.iter().filter(|c| c.abs() > 0.999).count();
        assert_eq!(along, 1, "{:?}", f.normal);
    }
    let mut open = shuffled();
    open.mesh["triangles"]
        .as_array_mut()
        .expect("triangles")
        .pop();
    assert!(whole::in_patches(&open).is_err());
}
