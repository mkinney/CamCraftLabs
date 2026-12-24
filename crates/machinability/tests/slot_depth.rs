//! Slot regression geometry; provenance: our own rectangular channel mesh and CamCraftLabs#639 cases.
use machinability::brep::{Brep, Edge, Face};
use machinability::{Settings, analyze};

fn channel(width: f64, depth: f64, length: f64, angle: f64) -> Brep {
    let mut faces = Vec::new();
    // An open channel: the floor and two side walls. Edges identify it as a pocket floor.
    for (normal, vertices) in [
        (
            [0., 0., 1.],
            vec![
                [0., 0., 0.],
                [width, 0., 0.],
                [width, length, 0.],
                [0., length, 0.],
            ],
        ),
        (
            [1., 0., 0.],
            vec![
                [0., 0., 0.],
                [0., length, 0.],
                [0., length, depth],
                [0., 0., depth],
            ],
        ),
        (
            [-1., 0., 0.],
            vec![
                [width, length, 0.],
                [width, 0., 0.],
                [width, 0., depth],
                [width, length, depth],
            ],
        ),
        // tops let the existing ray measurement find wall height from inside the stock
        (
            [0., 0., 1.],
            vec![
                [-2., 0., depth],
                [0., 0., depth],
                [0., length, depth],
                [-2., length, depth],
            ],
        ),
        (
            [0., 0., 1.],
            vec![
                [width, 0., depth],
                [width + 2., 0., depth],
                [width + 2., length, depth],
                [width, length, depth],
            ],
        ),
    ] {
        faces.push(Face {
            tolerance: 0.0,
            id: faces.len(),
            kind: "plane".into(),
            area: length * width,
            normal,
            vertices,
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            origin: None,
            axis: None,
            radius: None,
            concave: None,
        });
    }
    let rotate = |v: [f64; 3]| {
        [
            v[0] * angle.cos() - v[1] * angle.sin(),
            v[0] * angle.sin() + v[1] * angle.cos(),
            v[2],
        ]
    };
    for f in &mut faces {
        f.normal = rotate(f.normal);
        for v in &mut f.vertices {
            *v = rotate(*v);
        }
    }
    Brep {
        volume: 1.,
        faces,
        edges: vec![Edge {
            faces: vec![0, 1],
            line: true,
            a: [0.; 3],
            b: [0.; 3],
            mid: [0.; 3],
            normals: None,
        }],
    }
}
fn count(b: &Brep, material: &str) -> usize {
    let a = analyze(
        "channel",
        b,
        &Settings {
            material: material.into(),
            ..Settings::default()
        },
    )
    .expect("analysis");
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-SLOT-DEPTH")
        .count()
}
#[test]
fn issue_cases_and_rotation() {
    for angle in [0., 0.2, 0.7] {
        assert_eq!(count(&channel(10., 15., 60., angle), "steel-1018"), 1);
        assert_eq!(count(&channel(10., 15., 60., angle), "aluminum-6061"), 0);
        assert_eq!(count(&channel(30., 15., 30., angle), "steel-1018"), 0);
        assert_eq!(count(&channel(10., 10., 60., angle), "steel-1018"), 0);
    }
}

#[test]
fn material_groups_and_general_ratio() {
    let b = channel(10., 15., 60., 0.);
    for material in ["stainless-304", "cast-iron-gray", "titanium-6al4v"] {
        assert_eq!(count(&b, material), 1, "{material}");
    }
    assert_eq!(count(&b, "brass-c360"), 0);
    // Below the smallest common end mill's 10% band is not classified as full width.
    assert_eq!(count(&channel(0.5, 2., 10., 0.), "steel-1018"), 0);
    assert_eq!(count(&channel(10., 45., 60., 0.), "aluminum-6061"), 1);
    let a = analyze(
        "channel",
        &b,
        &Settings {
            material: "aluminum-6061".into(),
            max_depth_ratio: 1.,
            ..Settings::default()
        },
    )
    .expect("analysis");
    assert!(
        a.report
            .findings
            .iter()
            .any(|f| f.rule_id == "MACH-SLOT-DEPTH")
    );
}

#[test]
fn material_ratios_and_checked_source_are_explicit() {
    let table = machinability::material::table().expect("materials");
    for m in table.materials.values() {
        let expected = matches!(m.group.as_str(), "P" | "M" | "K" | "S").then_some(1.0);
        assert_eq!(m.slot_depth_ratio, expected, "{}", m.name);
    }
    let r = machinability::rules::rules().expect("rules");
    assert!(r.rules["MACH-SLOT-DEPTH"].source_checked);
    assert_eq!(r.rules["MACH-SLOT-DEPTH"].pages, vec!["4.69"]);
}
