//! The plugin panel shows the limit of a picked snap-fit arm (CamCraftLabs#615, Done when: "The
//! panel shows L, h, Y, strain and limit for a picked arm").

use machinability::brep::Brep;
use mold::Settings;
use moldability_plugin::report::{finding_rows, reply};
use serde_json::json;

/// An ABS arm, L 15 mm, h 2 mm, Y 1.5 mm, 6 mm wide, hook 3 mm long: F0 to F6.
fn arm() -> Brep {
    let (l, tip, h, y, w) = (15.0, 18.0, 2.0, 1.5, 6.0);
    let plane = |id: usize, normal: [f64; 3], area: f64, vertices: Vec<[f64; 3]>| {
        // A fan of triangles: the whole check needs a surface mesh.
        let triangles: Vec<[usize; 3]> = (1..vertices.len() - 1).map(|k| [0, k, k + 1]).collect();
        json!({"id": id, "kind": "plane", "area": area, "normal": normal, "origin": null,
               "axis": null, "radius": null, "concave": null, "vertices": vertices,
               "triangles": triangles})
    };
    let side = |s: f64| {
        vec![
            [0.0, s, 0.0],
            [tip, s, 0.0],
            [tip, s, h + y],
            [l, s, h + y],
            [l, s, h],
            [0.0, s, h],
        ]
    };
    let side_area = l * h + 3.0 * (h + y);
    let faces = vec![
        plane(
            0,
            [0.0, 0.0, -1.0],
            tip * w,
            vec![
                [0.0, 0.0, 0.0],
                [tip, 0.0, 0.0],
                [tip, w, 0.0],
                [0.0, w, 0.0],
            ],
        ),
        plane(
            1,
            [0.0, 0.0, 1.0],
            l * w,
            vec![[0.0, 0.0, h], [l, 0.0, h], [l, w, h], [0.0, w, h]],
        ),
        plane(
            2,
            [0.0, 0.0, 1.0],
            3.0 * w,
            vec![
                [l, 0.0, h + y],
                [tip, 0.0, h + y],
                [tip, w, h + y],
                [l, w, h + y],
            ],
        ),
        plane(
            3,
            [-1.0, 0.0, 0.0],
            y * w,
            vec![[l, 0.0, h], [l, w, h], [l, w, h + y], [l, 0.0, h + y]],
        ),
        plane(
            4,
            [1.0, 0.0, 0.0],
            (h + y) * w,
            vec![
                [tip, 0.0, 0.0],
                [tip, w, 0.0],
                [tip, w, h + y],
                [tip, 0.0, h + y],
            ],
        ),
        plane(5, [0.0, -1.0, 0.0], side_area, side(0.0)),
        plane(6, [0.0, 1.0, 0.0], side_area, side(w)),
    ];
    serde_json::from_value(json!({
        "volume": l * w * h + 3.0 * w * (h + y), "faces": faces, "edges": []
    }))
    .expect("brep")
}

#[test]
fn the_panel_text_of_a_picked_arm_has_the_strain_the_sizes_and_the_limit() {
    let s = Settings {
        material: "abs".into(),
        snap_arms: vec![vec![0, 1, 2, 3, 4, 5, 6]],
        ..Settings::default()
    };
    let check = mold::check("arm", &arm(), &s).expect("check");
    let rows: Vec<String> = finding_rows(&check, &[])
        .into_iter()
        .map(|(_, t)| t)
        .collect();
    let panel = rows.join(" ");
    for want in [
        "2.00 %",
        "L 15.0 mm",
        "h 2.00 mm",
        "Y 1.50 mm",
        "1.8 %",
        "1.08 %",
    ] {
        assert!(panel.contains(want), "{want}: {panel}");
    }
    // The reply (for an agent) has it in `what` as well.
    let text = reply(&check, &[], 7, 0).to_string();
    assert!(text.contains("1.08 %"), "{text}");
}
