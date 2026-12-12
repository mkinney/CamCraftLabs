//! Tests of the STL reader: both forms of the file, its refusals, and the faces it finds.

use super::*;

/// A box as triangles that face out.
fn cube(x: f64, y: f64, z: f64) -> Vec<[V; 3]> {
    let p = |i: usize| {
        [
            if i & 1 > 0 { x } else { 0.0 },
            if i & 2 > 0 { y } else { 0.0 },
            if i & 4 > 0 { z } else { 0.0 },
        ]
    };
    [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ]
    .iter()
    .flat_map(|q| [[p(q[0]), p(q[1]), p(q[2])], [p(q[0]), p(q[2]), p(q[3])]])
    .collect()
}

/// A round bar of `n` sides about Z, its ends closed.
fn bar(n: usize, r: f64, h: f64) -> Vec<[V; 3]> {
    let p = |i: usize, z: f64| {
        let a = std::f64::consts::TAU * (i % n) as f64 / n as f64;
        [r * a.cos(), r * a.sin(), z]
    };
    (0..n)
        .flat_map(|i| {
            [
                [p(i, 0.0), p(i + 1, 0.0), p(i + 1, h)],
                [p(i, 0.0), p(i + 1, h), p(i, h)],
                [[0.0, 0.0, h], p(i, h), p(i + 1, h)],
                [[0.0; 3], p(i + 1, 0.0), p(i, 0.0)],
            ]
        })
        .collect()
}

fn to_binary(tris: &[[V; 3]], header: &[u8]) -> Vec<u8> {
    let mut b = header.to_vec();
    b.resize(80, 0);
    b.extend((tris.len() as u32).to_le_bytes());
    for t in tris {
        b.extend([0u8; 12]);
        for x in t.iter().flatten() {
            b.extend((*x as f32).to_le_bytes());
        }
        b.extend([0u8; 2]);
    }
    b
}

fn to_text(tris: &[[V; 3]]) -> Vec<u8> {
    let mut s = String::from("solid part\n");
    for t in tris {
        s.push_str(" facet normal 0 0 0\n  outer loop\n");
        for v in t {
            s.push_str(&format!("   vertex {:e} {:e} {:e}\n", v[0], v[1], v[2]));
        }
        s.push_str("  endloop\n endfacet\n");
    }
    (s + "endsolid part\n").into_bytes()
}

fn kinds(b: &Brep) -> (usize, usize, usize) {
    let n = |k: &str| b.faces.iter().filter(|f| f.kind == k).count();
    (n("plane"), n("cylinder"), n("other"))
}

#[test]
fn both_forms_give_the_six_faces_and_twelve_edges_of_a_box() {
    let t = cube(30.0, 20.0, 10.0);
    // A binary file whose header starts with the word of the text form is still binary.
    for file in [
        to_text(&t),
        to_binary(&t, b""),
        to_binary(&t, b"solid facet"),
    ] {
        let b = read(&file, 1.0).expect("box");
        assert_eq!(kinds(&b), (6, 0, 0));
        assert_eq!(b.edges.len(), 12);
        assert!(b.edges.iter().all(|e| e.line));
        assert!((b.volume - 6000.0).abs() < 0.01, "{}", b.volume);
        let area: f64 = b.faces.iter().map(|f| f.area).sum();
        assert!((area - 2200.0).abs() < 0.01, "{area}");
    }
}

#[test]
fn the_unit_scales_the_part() {
    let b = read(&to_text(&cube(1.0, 1.0, 1.0)), 25.4).expect("inch box");
    assert!((b.volume - 25.4f64.powi(3)).abs() < 1e-3);
    assert!(read(&to_text(&cube(1.0, 1.0, 1.0)), 0.0).is_err());
}

#[test]
fn a_round_bar_is_one_cylinder_and_its_two_ends() {
    for n in [12, 24, 96] {
        for file in [
            to_text(&bar(n, 5.0, 12.0)),
            to_binary(&bar(n, 5.0, 12.0), b""),
        ] {
            let b = read(&file, 1.0).expect("bar");
            assert_eq!(kinds(&b), (2, 1, 0), "{n} sides");
            let c = b
                .faces
                .iter()
                .find(|f| f.kind == "cylinder")
                .expect("round");
            assert!((c.radius.expect("radius") - 5.0).abs() < 1e-4);
            assert_eq!(c.axis, Some([0.0, 0.0, 1.0]));
            assert_eq!(c.concave, Some(false));
            assert_eq!(b.edges.len(), 2, "{n} sides: one edge for each end");
        }
    }
    // Six and eight flats are a nut, not a round bar.
    for n in [6, 8] {
        let b = read(&to_text(&bar(n, 5.0, 12.0)), 1.0).expect("nut");
        assert_eq!(kinds(&b), (n + 2, 0, 0));
    }
}

#[test]
fn an_inside_out_solid_is_turned() {
    let mut t = bar(24, 5.0, 12.0);
    for c in &mut t {
        c.swap(1, 2);
    }
    let b = read(&to_text(&t), 1.0).expect("turned");
    assert_eq!(kinds(&b), (2, 1, 0));
    let c = b
        .faces
        .iter()
        .find(|f| f.kind == "cylinder")
        .expect("round");
    assert_eq!(c.concave, Some(false), "still an outside face");
    let top = b.faces.iter().find(|f| f.normal[2] > 0.9).expect("top");
    assert!(top.vertices.iter().all(|v| v[2] > 11.9));
}

#[test]
fn a_file_that_is_no_closed_solid_is_refused_with_the_reason() {
    let t = cube(3.0, 2.0, 1.0);
    let open = read(&to_text(&t[1..]), 1.0).expect_err("a hole");
    assert!(open.contains("not one closed solid"), "{open}");
    let mut turned = t.clone();
    turned[4].swap(0, 1);
    assert!(read(&to_text(&turned), 1.0).is_err(), "one triangle turned");
    let bin = to_binary(&t, b"");
    let cut = read(&bin[..bin.len() - 60], 1.0).expect_err("cut");
    assert!(cut.contains("cut short"), "{cut}");
    let mut nan = t.clone();
    nan[0][0][0] = f64::NAN;
    assert!(read(&to_binary(&nan, b""), 1.0).is_err());
    for bad in [
        &b""[..],
        b"hello",
        b"solid x\nendsolid x\n",
        b"solid\nfacet\nvertex 1 2\n",
        b"solid\nfacet\nvertex 1 2 3\nendfacet",
        &[0u8; 84],
        &[255u8; 200],
    ] {
        assert!(read(bad, 1.0).is_err(), "{bad:?}");
    }
    let mut huge = vec![0u8; 80];
    huge.extend(u32::MAX.to_le_bytes());
    huge.extend([0u8; 100]);
    assert!(read(&huge, 1.0).is_err());
}

/// One total volume cannot show that one of two bodies is inside out, and its false inside corners
/// and undercuts would be reported as real ones.
#[test]
fn separate_surfaces_are_refused_whichever_way_they_face() {
    let part = cube(10.0, 10.0, 10.0);
    // A body beside the part, a hollow inside it, and a body that touches it at one corner.
    for (size, at) in [(8.0, [20.0, 0.0, 0.0]), (4.0, [3.0; 3]), (8.0, [10.0; 3])] {
        for turned in [false, true] {
            let mut two = part.clone();
            two.extend(cube(size, size, size).iter().map(|t| {
                let [a, b, c] = t.map(|p| [0, 1, 2].map(|k| p[k] + at[k]));
                if turned { [a, c, b] } else { [a, b, c] }
            }));
            for file in [to_text(&two), to_binary(&two, b"")] {
                let e = read(&file, 1.0).err();
                assert!(
                    e.as_ref()
                        .is_some_and(|e| e.contains("2 separate closed surfaces")),
                    "{size} mm at {at:?}, turned: {turned}: {e:?}"
                );
            }
        }
    }
}

#[test]
fn bytes_after_the_last_triangle_do_not_matter() {
    let mut bin = to_binary(&cube(3.0, 2.0, 1.0), b"");
    bin.extend(b"colour table");
    assert_eq!(kinds(&read(&bin, 1.0).expect("box")), (6, 0, 0));
}
