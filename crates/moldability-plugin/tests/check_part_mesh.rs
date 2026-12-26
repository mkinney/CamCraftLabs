//! When `check-part` trusts SolidCraft's mesh of a part (CamCraftLabs#1321). The real host runs it in
//! package-tests/check-part-bottle*.json, check-part-half-pipe*.json and check-part-cup.json.

use moldability_plugin::direct::{Listed, brep};
use moldability_plugin::in_place::in_moved_component;
use serde_json::{Value, json};
use std::f64::consts::PI;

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
/// take any move in their own plane. The ends of the edges show such a shift.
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

/// Whether the bodies are in a moved component, with `list` as SolidCraft's `component.list`. None:
/// the list was not asked for.
fn moved(bodies: Vec<Listed>, list: &Value) -> Option<bool> {
    let bodies: Vec<(Listed, f64)> = bodies.into_iter().map(|b| (b, 0.1)).collect();
    let mut asked = false;
    let reply = in_moved_component(&bodies, || {
        asked = true;
        Ok::<_, ()>(list.clone())
    });
    asked.then(|| reply.expect("a reply"))
}

fn within(mut b: Listed, component: u64) -> Listed {
    b.mesh["component"] = json!(component);
    b.faces["body"] = json!("Block");
    b
}

/// CamCraftLabs#1321: a turn about the axis of a bottle can bring the ends of its edges to other
/// corners of the same rims, so the placement of its component decides.
#[test]
fn the_placement_of_the_component_shows_a_turn() {
    // A quarter turn about Z, column by column.
    let turn = json!([[0, 1, 0, 0], [-1, 0, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]);
    let at =
        |id: u64, parent: u64| json!({"id": id, "name": "P", "parent": parent, "grounded": false});
    let turned = |id: u64, parent: u64| {
        let mut o = at(id, parent);
        o["transform"] = turn.clone();
        o
    };
    // Component 1 is in the design, 2 is in 1, 3 is placed twice, 4 nowhere.
    let list = |one: Value, two: Value, three: Value, pending: Value| {
        json!({"components": [
            {"id": 0, "parent": null, "occurrences": []},
            {"id": 1, "parent": 0, "occurrences": [one]},
            {"id": 2, "parent": 1, "occurrences": [two]},
            {"id": 3, "parent": 0, "occurrences": [at(13, 0), three]},
            {"id": 4, "parent": 0, "occurrences": []}
        ], "pending_moves": pending})
    };
    let still = list(at(11, 0), at(12, 1), at(14, 0), json!([]));
    let of = |c: u64, list: &Value| moved(vec![within(freeform_block(), c)], list);
    // In the design itself nothing is asked.
    assert_eq!(of(0, &still), None);
    for c in 1..=3 {
        assert_eq!(of(c, &still), Some(false), "component {c}");
    }
    let one = list(turned(11, 0), at(12, 1), at(14, 0), json!([]));
    assert_eq!(of(1, &one), Some(true), "turned");
    assert_eq!(of(2, &one), Some(true), "in a turned one");
    assert_eq!(of(3, &one), Some(false), "beside a turned one");
    let two = list(at(11, 0), turned(12, 1), turned(14, 0), json!([]));
    assert_eq!(of(1, &two), Some(false), "holds a turned one");
    assert_eq!(of(2, &two), Some(true));
    assert_eq!(of(3, &two), Some(true), "a copy whose name is not known");
    let both = vec![within(freeform_block(), 1), within(freeform_block(), 2)];
    assert_eq!(moved(both, &two), Some(true), "one of two bodies");
    // A move that is not captured yet is not in the transform.
    let pending = list(at(11, 0), at(12, 1), at(14, 0), json!([11]));
    assert_eq!(of(2, &pending), Some(true), "a pending move");
    // What the list does not say is not trusted.
    assert_eq!(of(4, &still), Some(true), "placed nowhere");
    assert_eq!(of(9, &still), Some(true), "not in the list");
    assert_eq!(of(1, &json!({})), Some(true), "no list");
    assert_eq!(
        moved(vec![freeform_block()], &still),
        Some(true),
        "no component"
    );
}

/// CamCraftLabs#1321: a body under its own name is at the first placement of its component, so a copy
/// at another place does not refuse it. The name of a copy can be any placement but the first.
#[test]
fn a_moved_copy_does_not_refuse_the_first_placement() {
    let there = json!([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [200, 0, 0, 1]]);
    let at = |id: u64, parent: u64, moved: bool| {
        let transform = if moved { there.clone() } else { Value::Null };
        json!({"id": id, "parent": parent, "transform": transform})
    };
    // The block is in component 2, and that one is in component 1.
    let list = |outer: Value, inner: Value, pending: Value| {
        json!({"components": [
            {"id": 1, "parent": 0, "bodies": [], "occurrences": outer},
            {"id": 2, "parent": 1, "bodies": ["Block"], "occurrences": inner}
        ], "pending_moves": pending})
    };
    let of = |name: &str, list: &Value| {
        let mut b = within(freeform_block(), 2);
        b.faces["body"] = json!(name);
        moved(vec![b], list)
    };
    let (own, copy) = ("Block", "Block (Part:2)");
    let one = json!([at(11, 0, false)]);
    for (outer, inner, pending, own_moved, case) in [
        (
            one.clone(),
            json!([at(21, 1, false), at(22, 1, true)]),
            json!([]),
            false,
            "second",
        ),
        (
            one.clone(),
            json!([at(21, 1, true), at(22, 1, false)]),
            json!([]),
            true,
            "first",
        ),
        (
            one.clone(),
            json!([at(21, 1, false), at(22, 1, false)]),
            json!([22]),
            false,
            "second, pending",
        ),
        (
            one.clone(),
            json!([at(21, 1, false), at(22, 1, false)]),
            json!([21]),
            true,
            "first, pending",
        ),
        (
            json!([at(11, 0, false), at(12, 0, true)]),
            json!([at(21, 1, false)]),
            json!([]),
            false,
            "second outer",
        ),
        (
            json!([at(11, 0, true), at(12, 0, false)]),
            json!([at(21, 1, false)]),
            json!([]),
            true,
            "first outer",
        ),
    ] {
        let list = list(outer, inner, pending);
        assert_eq!(of(own, &list), Some(own_moved), "{case} moved");
        assert_eq!(of(copy, &list), Some(true), "{case} moved, the copy");
    }
    let still = list(one, json!([at(21, 1, false), at(22, 1, false)]), json!([]));
    assert_eq!(of(own, &still), Some(false));
    assert_eq!(of(copy, &still), Some(false), "no placement is moved");
}

/// Half a pipe as SolidCraft lists it: radius 20 and 17, 10 high along Z, on the side y >= 0, with no
/// freeform face. Its mesh is turned about the pipe's axis by `turn`, as in a turned component.
fn half_pipe(turn: f64) -> Listed {
    const STEPS: usize = 18;
    let at = |r: f64, a: f64, z: f64| json!([r * a.cos(), r * a.sin(), z]);
    // Of each step four corners: outside and inside at the bottom, then the same at the top.
    let (mut positions, mut parts) = (Vec::new(), vec![Vec::new(); 6]);
    for k in 0..=STEPS {
        let a = PI * k as f64 / STEPS as f64 + turn;
        for (r, z) in [(20.0, 0.0), (17.0, 0.0), (20.0, 10.0), (17.0, 10.0)] {
            positions.push(at(r, a, z));
        }
    }
    let mut four = |face: usize, q: [usize; 4]| {
        parts[face].extend([json!([q[0], q[1], q[2]]), json!([q[0], q[2], q[3]])]);
    };
    for k in (0..STEPS).map(|k| 4 * k) {
        four(0, [k, k + 1, k + 5, k + 4]);
        four(1, [k + 2, k + 6, k + 7, k + 3]);
        four(2, [k, k + 4, k + 6, k + 2]);
        four(3, [k + 5, k + 1, k + 3, k + 7]);
    }
    let last = 4 * STEPS;
    four(4, [1, 0, 2, 3]);
    four(5, [last, last + 1, last + 3, last + 2]);

    let flat = |area: f64, n: [f64; 3], p: Value| json!({"surface_type": "plane", "area": area, "plane_normal": n, "point": p});
    let round = |r: f64| {
        json!({"surface_type": "cylinder", "area": PI * r * 10.0, "point": at(r, PI / 2.0, 5.0),
            "cylinder": {"origin": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0], "radius": r}})
    };
    let ring = PI * (400.0 - 289.0) / 2.0;
    let faces = json!([
        flat(ring, [0.0, 0.0, -1.0], at(18.5, PI / 2.0, 0.0)),
        flat(ring, [0.0, 0.0, 1.0], at(18.5, PI / 2.0, 10.0)),
        round(20.0),
        round(17.0),
        flat(30.0, [0.0, -1.0, 0.0], json!([18.5, 0.0, 5.0])),
        flat(30.0, [0.0, -1.0, 0.0], json!([-18.5, 0.0, 5.0])),
    ]);
    let edge = |a: Value, b: Value, mid: Value, length: f64| json!({"start": a, "end": b, "mid": mid, "length": length});
    let mut edges = Vec::new();
    for r in [20.0, 17.0] {
        for z in [0.0, 10.0] {
            edges.push(edge(
                at(r, 0.0, z),
                at(r, PI, z),
                at(r, PI / 2.0, z),
                PI * r,
            ));
        }
        for a in [0.0, PI] {
            edges.push(edge(at(r, a, 0.0), at(r, a, 10.0), at(r, a, 5.0), 10.0));
        }
    }
    for a in [0.0, PI] {
        for z in [0.0, 10.0] {
            edges.push(edge(at(17.0, a, z), at(20.0, a, z), at(18.5, a, z), 3.0));
        }
    }
    Listed {
        faces: json!({ "faces": faces }),
        edges: json!({ "edges": edges }),
        mesh: json!({"positions": positions, "triangles": parts.concat()}),
    }
}

/// CamCraftLabs#1321: turned over about its own axis, a half pipe lies on the same surfaces again, on
/// the wrong side. Only the placement of its component shows it.
#[test]
fn a_part_without_freeform_faces_can_be_turned_onto_its_own_surfaces() {
    let read = |turn: f64| brep(&[(half_pipe(turn), 0.1)]);
    let right = read(0.0).expect("in its place");
    assert_eq!((right.faces.len(), right.edges.len()), (6, 12));
    assert_eq!(
        (right.faces[2].concave, right.faces[3].concave),
        (Some(false), Some(true))
    );
    for deg in [5.0_f64, 90.0] {
        assert!(read(deg.to_radians()).is_err(), "turned {deg}");
    }
    // The surfaces take the half turn: the mesh alone does not refuse it.
    let over = read(PI).expect("on the same surfaces");
    let y = over.faces.iter().flat_map(|f| &f.vertices).map(|v| v[1]);
    assert!(y.fold(f64::MIN, f64::max) < 1e-6, "on the wrong side");

    let list = |transform: Value| {
        json!({"components": [{"id": 1, "parent": 0, "occurrences": [
            {"id": 11, "parent": 0, "transform": transform}]}], "pending_moves": []})
    };
    let half = json!([[-1, 0, 0, 0], [0, -1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]);
    let of = |turn: f64, list: &Value| moved(vec![within(half_pipe(turn), 1)], list);
    assert_eq!(of(PI, &list(half)), Some(true), "turned over");
    assert_eq!(of(0.0, &list(Value::Null)), Some(false), "in its place");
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
