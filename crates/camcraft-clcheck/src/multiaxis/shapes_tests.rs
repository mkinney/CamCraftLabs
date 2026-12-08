use super::*;
use crate::multiaxis::kin::Pose as ToolPose;

/// The OBJ text of a closed box with outward faces (the part for tests).
pub(crate) fn box_obj(min: [f64; 3], max: [f64; 3]) -> String {
    let (a, b) = (min, max);
    let v = [
        [a[0], a[1], a[2]],
        [b[0], a[1], a[2]],
        [b[0], b[1], a[2]],
        [a[0], b[1], a[2]],
        [a[0], a[1], b[2]],
        [b[0], a[1], b[2]],
        [b[0], b[1], b[2]],
        [a[0], b[1], b[2]],
    ];
    let mut s = String::from("# box\n");
    for p in v {
        s += &format!("v {} {} {}\n", p[0], p[1], p[2]);
    }
    for f in [
        "1 4 3 2", // bottom
        "5 6 7 8", // top
        "1 2 6 5", // front (-y)
        "4 8 7 3", // back (+y)
        "1 5 8 4", // left (-x)
        "2 3 7 6", // right (+x)
    ] {
        s += &format!("f {f}\n");
    }
    s
}

fn flat(flute: f64) -> ToolSpec {
    ToolSpec {
        kind: CutterKind::FlatEnd,
        diameter: 6.0,
        corner_r: 0.0,
        flute_len: flute,
        shank_d: 6.0,
        shank_len: 20.0,
        holder_d: 20.0,
        holder_len: 30.0,
    }
}

fn pose(tip: [f64; 3], axis: [f64; 3]) -> Pose {
    world(&ToolPose { tip, axis })
}

fn part() -> Obstacle {
    Obstacle::from_obj(&box_obj([-10.0; 3], [10.0; 3])).expect("box")
}

#[test]
fn a_ball_above_the_top_face_has_the_gap_to_the_surface() {
    let t = ToolSpec {
        kind: CutterKind::BallNose,
        ..flat(20.0)
    };
    let a = Assembly::new(&t).expect("tool");
    // The tip is 2 above the face; the ball (r 3) has its centre 5 above.
    let g = a.parts[0]
        .gap(&pose([0.0, 0.0, 12.0], [0.0, 0.0, 1.0]), &part(), 5.0)
        .expect("q");
    assert!((g.expect("near") - 2.0).abs() < 1e-3, "{g:?}");
    // Pushed 1 into the face: the overlap is 1.
    let g = a.parts[0]
        .gap(&pose([0.0, 0.0, 9.0], [0.0, 0.0, 1.0]), &part(), 5.0)
        .expect("q");
    assert!((g.expect("near") + 1.0).abs() < 1e-3, "{g:?}");
    // Far away: no contact within the prediction.
    let g = a.parts[0]
        .gap(&pose([0.0, 0.0, 40.0], [0.0, 0.0, 1.0]), &part(), 5.0)
        .expect("q");
    assert!(g.is_none());
}

#[test]
fn the_tool_frame_follows_the_axis() {
    // A flat tool lying along +X from the origin: 5 mm flutes end 5 from a wall at x=10.
    let wall = Obstacle::cuboid([10.0, -50.0, -50.0], [12.0, 50.0, 50.0]).expect("box");
    let a = Assembly::new(&flat(5.0)).expect("tool");
    let g = a.parts[0]
        .gap(&pose([0.0; 3], [1.0, 0.0, 0.0]), &wall, 20.0)
        .expect("q");
    assert!((g.expect("near") - 5.0).abs() < 1e-3, "{g:?}");
    // The shank starts where the flutes end (x 5..25), so it overlaps the wall.
    let shank = &a.parts[1];
    assert_eq!((shank.name, shank.cutting), ("shank", false));
    let g = shank
        .gap(&pose([0.0; 3], [1.0, 0.0, 0.0]), &wall, 20.0)
        .expect("q");
    assert!(g.expect("near") < 0.0);
    // Reversed axis: the tool points away from the wall.
    let g = a.parts[0]
        .gap(&pose([0.0; 3], [-1.0, 0.0, 0.0]), &wall, 20.0)
        .expect("q");
    assert!(g.is_none_or(|g| g > 5.0));
}

#[test]
fn a_tool_wholly_inside_the_part_is_found_by_its_axis_probes() {
    let a = Assembly::new(&flat(4.0)).expect("tool");
    let p = pose([0.0, 0.0, -4.0], [0.0, 0.0, 1.0]);
    // Flutes 4 long from z=-4 to 0 inside a 20 mm box: more than the radius
    // (3) from every face, so the surface contact alone does not see it. The
    // probe at mid-flute (z=-2) is 8 from the nearest face (the bottom), so
    // the depth is at least 8.
    let c = &a.parts[0];
    let g = c.gap(&p, &part(), 0.0).expect("q");
    assert!(g.is_none_or(|g| g >= 0.0), "surface contact reads {g:?}");
    assert!(
        (c.sunk(&p, &part()) - 8.0).abs() < 1e-3,
        "{}",
        c.sunk(&p, &part())
    );
    // Outside: nothing.
    assert_eq!(
        c.sunk(&pose([0.0, 0.0, 20.0], [0.0, 0.0, 1.0]), &part()),
        0.0
    );
}

#[test]
fn a_tip_touching_a_floor_is_not_sunk_by_the_radius() {
    // The tip at the top face, or 0.002 into it: the true depth is about 0.
    for kind in [CutterKind::FlatEnd, CutterKind::BallNose] {
        let t = ToolSpec { kind, ..flat(20.0) };
        let a = Assembly::new(&t).expect("tool");
        for dz in [0.0, -0.002] {
            let p = pose([0.0, 0.0, 10.0 + dz], [0.0, 0.0, 1.0]);
            let d = a.parts[0].sunk(&p, &part());
            assert!(d < 0.01, "{kind:?} dz {dz}: sunk {d}");
        }
    }
}

#[test]
fn obj_polygons_negative_indices_and_errors() {
    let quad = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nv 0 0 1\nv 1 0 1\nv 1 1 1\nv 0 1 1\n";
    // Fan of a quad and `a/b/c` indices; negative indices count from the end.
    let faces = "f 1/1/1 4 3 2\nf 5 6 7 8\nf 1 2 6 5\nf 4 8 7 3\nf 1 5 8 4\nf -7 -6 -2 -1\n";
    assert!(Obstacle::from_obj(&format!("{quad}{faces}")).is_ok());
    let e = |t: &str| {
        Obstacle::from_obj(t)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default()
    };
    assert!(e("v 0 0\n").contains("line 1: bad vertex"));
    assert!(e("v 0 0 x\n").contains("bad vertex"));
    assert!(e("v 0 0 0\nf 1 2 3\n").contains("line 2: bad face"));
    assert!(e("v 0 0 0\nv 1 0 0\nf 1 2\n").contains("bad face"));
    assert!(!e("# nothing\n").is_empty(), "an empty mesh is an error");
}

#[test]
fn solids_and_tools_refuse_bad_dimensions() {
    assert!(Obstacle::cuboid([0.0; 3], [0.0, 1.0, 1.0]).is_err());
    assert!(Obstacle::cuboid([0.0; 3], [f64::NAN, 1.0, 1.0]).is_err());
    assert!(Obstacle::cylinder_z([0.0; 3], 0.0, 5.0).is_err());
    let zero = ToolSpec {
        diameter: 0.0,
        ..flat(5.0)
    };
    assert!(Assembly::new(&zero).is_err());
    let no_d = ToolSpec {
        holder_d: 0.0,
        ..flat(5.0)
    };
    assert!(
        Assembly::new(&no_d)
            .expect_err("holder")
            .to_string()
            .contains("holder_d")
    );
    let bull = ToolSpec {
        kind: CutterKind::BullNose,
        corner_r: 0.0,
        ..flat(5.0)
    };
    assert!(
        Assembly::new(&bull)
            .expect_err("corner")
            .to_string()
            .contains("corner_r")
    );
    let bull = ToolSpec {
        kind: CutterKind::BullNose,
        corner_r: 1.0,
        ..flat(5.0)
    };
    assert_eq!(Assembly::new(&bull).expect("bull").parts.len(), 4);
}

#[test]
fn reach_is_the_flutes_shank_and_holder() {
    let a = Assembly::new(&flat(10.0)).expect("tool");
    assert_eq!(a.reach, 60.0);
    let none = ToolSpec {
        holder_d: 0.0,
        holder_len: 0.0,
        ..flat(10.0)
    };
    assert_eq!(Assembly::new(&none).expect("tool").reach, 30.0);
}

#[test]
fn a_cylinder_fixture_stands_on_its_base() {
    let c = Obstacle::cylinder_z([0.0, 0.0, 0.0], 5.0, 10.0).expect("cyl");
    let a = Assembly::new(&ToolSpec {
        kind: CutterKind::BallNose,
        ..flat(20.0)
    })
    .expect("tool");
    // Ball centre 3 above the tip. Tip at z = 10 + 1: centre 4 above the top: gap 1.
    let g = a.parts[0]
        .gap(&pose([0.0, 0.0, 11.0], [0.0, 0.0, 1.0]), &c, 5.0)
        .expect("q");
    assert!((g.expect("near") - 1.0).abs() < 1e-3, "{g:?}");
    // Beside it: tip at x = 5 + 4: gap 1 (centre at x=9, radius 3, cylinder to 5).
    let g = a.parts[0]
        .gap(&pose([9.0, 0.0, 5.0], [0.0, 0.0, 1.0]), &c, 5.0)
        .expect("q");
    assert!((g.expect("near") - 1.0).abs() < 1e-3, "{g:?}");
}

#[test]
fn the_spindle_body_stands_on_the_tool_and_is_checked_like_the_holder() {
    let t = Assembly::new(&flat(10.0)).expect("tool");
    let reach = t.reach;
    assert_eq!(reach, 10.0 + 20.0 + 30.0);
    let a = t.with_spindle(90.0, 110.0).expect("spindle");
    assert_eq!(a.reach, reach, "the reach stays the end of the holder");
    let spindle = a
        .parts
        .iter()
        .find(|p| p.name == "spindle")
        .expect("a spindle part");
    assert!(!spindle.cutting, "the spindle is checked like the holder");
    let up = pose([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let slab =
        |z0: f64, z1: f64| Obstacle::cuboid([-45.0, -45.0, z0], [45.0, 45.0, z1]).expect("box");
    // A slab across the middle of the body: the body is inside it, a negative gap.
    let g = spindle
        .gap(&up, &slab(reach + 50.0, reach + 60.0), 0.5)
        .expect("gap");
    assert!(g.is_some_and(|d| d < 0.0), "{g:?}");
    // A slab below the end of the tool: nothing near the spindle.
    let g = spindle
        .gap(&up, &slab(reach - 10.0, reach - 1.0), 0.5)
        .expect("gap");
    assert!(g.is_none(), "{g:?}");
    assert!(
        Assembly::new(&flat(10.0))
            .expect("tool")
            .with_spindle(0.0, 10.0)
            .is_err()
    );
    assert!(
        Assembly::new(&flat(10.0))
            .expect("tool")
            .with_spindle(90.0, -1.0)
            .is_err()
    );
}

#[test]
fn a_cylinder_stock_lies_across_x_and_the_bounds_come_from_the_vertices() {
    // The stock of the wrapped catalog case: a cylinder on the X axis.
    let stock = Obstacle::cylinder_x([0.0, 0.0, 0.0], 2.0, 10.0).expect("cyl");
    let tool = Assembly::new(&flat(10.0)).expect("tool");
    let flutes = &tool.parts[0];
    // Upright at the origin the flutes (r 3, z 0..10) stand in the stock (r 2).
    let up = pose([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let g = flutes.gap(&up, &stock, 0.5).expect("gap");
    assert!(g.is_some_and(|d| d < 0.0), "{g:?}");
    // Lifted above it: nothing near.
    let up = pose([0.0, 0.0, 10.0], [0.0, 0.0, 1.0]);
    assert!(flutes.gap(&up, &stock, 0.5).expect("gap").is_none());
    assert!(Obstacle::cylinder_x([0.0; 3], 0.0, 1.0).is_err());
    assert!(Obstacle::cylinder_x([0.0; 3], 1.0, 0.0).is_err());
    // The bounds of an OBJ are the bounds of its vertices.
    let (min, max) =
        Obstacle::obj_bounds(&box_obj([-1.0, -2.0, -3.0], [4.0, 5.0, 6.0])).expect("bounds");
    assert_eq!(min, [-1.0, -2.0, -3.0]);
    assert_eq!(max, [4.0, 5.0, 6.0]);
    assert!(Obstacle::obj_bounds("v 0 0 x").is_err());
    assert!(Obstacle::obj_bounds("# nothing").is_err());
}
