//! When `check-part` trusts SolidCraft's mesh of a part (CamCraftLabs#1321). The real host runs it in
//! package-tests/check-part-bottle*.json and check-part-cup.json.

use moldability_plugin::direct::{Listed, brep};
use serde_json::{Value, json};

mod listed;
use listed::block;

/// The block with its four sides listed as freeform faces, as the sides of a bottle are.
fn freeform_block() -> Listed {
    let mut b = block();
    for f in &mut b.faces["faces"].as_array_mut().expect("faces")[2..] {
        f["surface_type"] = json!("other");
    }
    b
}

/// CamCraftLabs#1321: a freeform face takes a triangle at any place, and the flat top and bottom
/// take any move in their own plane, so only the ends of the edges show such a move.
#[test]
fn a_freeform_part_in_a_moved_component_is_refused() {
    let b = brep(&[(freeform_block(), 0.1)]).expect("in its place");
    assert_eq!((b.faces.len(), b.edges.len()), (6, 12));
    for by in [
        [100.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.3, -0.3, 0.0],
        [0.0, 0.0, 5.0],
    ] {
        let mut moved = freeform_block();
        for p in moved.mesh["positions"].as_array_mut().expect("positions") {
            for (k, d) in by.iter().enumerate() {
                p[k] = json!(p[k].as_f64().expect("coordinate") + d);
            }
        }
        assert!(brep(&[(moved, 0.1)]).is_err(), "moved by {by:?}");
    }
    // Without an edge nothing says where the part is.
    let mut bare = freeform_block();
    bare.edges = json!({"edges": []});
    assert!(brep(&[(bare, 0.1)]).is_err());
}

/// CamCraftLabs#1321: on the fluted cup the mesh is asked for with a chord of 0.4 mm, and its
/// triangles cover less than three quarters of a small rounding.
#[test]
fn a_coarse_mesh_may_cover_less_of_a_small_rounding() {
    // The block made `size` times as large, with a last side that is freeform and of which the
    // mesh covers `share`.
    let read = |size: f64, share: f64, chord: f64| {
        let mut b = block();
        for list in [&mut b.faces, &mut b.edges, &mut b.mesh["positions"]] {
            *list = scaled(list, size);
        }
        for f in b.faces["faces"].as_array_mut().expect("faces") {
            f["area"] = json!(f["area"].as_f64().expect("area") * size * size);
        }
        let last = &mut b.faces["faces"][5];
        last["surface_type"] = json!("other");
        last["area"] = json!(last["area"].as_f64().expect("area") / share);
        brep(&[(b, chord)])
    };
    // 0.75 mm2 of 1.25 mm2: each face keeps its own two triangles.
    let small = read(0.05, 0.6, 0.4).expect("a small face of a coarse mesh");
    assert!(small.faces.iter().all(|f| f.triangles.len() == 2));
    assert!(read(0.05, 0.6, 0.1).is_err(), "a fine mesh covers more");
    assert!(read(0.05, 0.3, 0.4).is_err(), "too much is missing");
    assert!(read(1.0, 0.6, 0.4).is_err(), "a large face");
}

/// `v` with its points `size` times as far from the origin.
fn scaled(v: &Value, size: f64) -> Value {
    match v {
        Value::Array(a) if a.len() == 3 && a.iter().all(Value::is_f64) => {
            a.iter().map(|x| x.as_f64().map(|x| x * size)).collect()
        }
        Value::Array(a) => a.iter().map(|x| scaled(x, size)).collect(),
        Value::Object(o) => o
            .iter()
            .map(|(k, x)| match k.as_str() {
                "plane_normal" => (k.clone(), x.clone()),
                "length" => (k.clone(), json!(x.as_f64().expect("length") * size)),
                _ => (k.clone(), scaled(x, size)),
            })
            .collect(),
        other => other.clone(),
    }
}
