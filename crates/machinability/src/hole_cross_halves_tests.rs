//! Unit tests of the seam of one cone (CamCraftLabs#1637): a countersink or a drill point in two
//! half cones is no curved end of the hole, and a face of another surface behind the cone keeps
//! the finding. Parts are meshed here from their equations, as in the parent file.

use super::*;
/// An edge of two cone faces: the seam of one cone, or the step between two. `normals` are the
/// reader's exact normals of the two faces at the middle of the edge.
fn seam(faces: [usize; 2], a: V, b: V, normals: Option<[V; 2]>) -> Edge {
    Edge {
        faces: faces.to_vec(),
        line: true,
        a,
        b,
        mid: scale(add(a, b), 0.5),
        normals,
    }
}

/// The countersink of `stepped(true)`, with the cone in two half cones as many CAD programs write
/// it (CamCraftLabs#1637): the band is cut at the angles 0 and 180 degrees, and the two halves
/// share the two straight seams between them. `seams` are the normals of the cone surface at the
/// two seams, given to both faces of each seam when the file carries edge normals.
fn countersink_halves(seams: Option<[[f64; 3]; 2]>) -> Vec<Hit> {
    let (a, b) = (Bore::z(0.0, 0.0, 3.0), Bore::z(0.0, 0.0, 5.0));
    let (low, mid, top) = (a.line(|_| 0.0), a.line(|_| 12.0), b.line(|_| 20.0));
    let half = N / 2;
    let up = [0.0, 0.0, 1.0];
    let mut wall = a.wall(0);
    band(&mut wall, &low, &mid);
    let mut first = face(1, "cone", up);
    let mut second = face(2, "cone", up);
    band(&mut first, &mid[..=half], &top[..=half]);
    band(&mut second, &mid[half..], &top[half..]);
    let flat = flat(3, up, [0.0, 0.0, 20.0], &top, 3.0);
    // The cone opens from D6 at z 12 to D10 at z 20: its surface normal at the angle t points
    // into the hole, out of the material: (-cos t, -sin t, 1/4), which the tests give as `seams`.
    let pair = seams.map(|s| [unit(s[0]), unit(s[1])]);
    run(
        vec![wall, first, second, flat],
        vec![
            edge([0, 1], &mid[..=half]),
            edge([0, 2], &mid[half..]),
            seam([1, 2], mid[0], top[0], pair.map(|p| [p[0], p[0]])),
            seam([1, 2], mid[half], top[half], pair.map(|p| [p[1], p[1]])),
            edge([1, 3], &top[..=half]),
            edge([2, 3], &top[half..]),
        ],
    )
}

#[test]
fn a_countersink_in_two_half_cones_is_not_a_curved_end() {
    let seams = Some([[-1.0, 0.0, 0.25], [1.0, 0.0, 0.25]]);
    assert!(countersink_halves(seams).is_empty());
}

#[test]
fn an_old_file_without_edge_normals_joins_the_half_cones() {
    assert!(countersink_halves(None).is_empty());
}

/// A blind hole D5 whose drill point is two half cones (CamCraftLabs#1637): the wall ends at
/// z 0, where the point closes the hole down to a tip at z -3, in two halves that share two
/// seams. `seams` are as in [`countersink_halves`].
fn drill_point_halves(seams: Option<[[f64; 3]; 2]>) -> Vec<Hit> {
    let g = Bore::z(0.0, 0.0, 2.5);
    let (low, high) = (g.line(|_| 0.0), g.line(|_| 10.0));
    let half = N / 2;
    let tip = [0.0, 0.0, -3.0];
    let mut wall = g.wall(0);
    band(&mut wall, &low, &high);
    let mut first = face(1, "cone", [0.0, 0.0, 1.0]);
    let mut second = face(2, "cone", [0.0, 0.0, 1.0]);
    for i in 0..half {
        tri(&mut first, [low[i], low[i + 1], tip]);
    }
    for i in half..N {
        tri(&mut second, [low[i], low[i + 1], tip]);
    }
    // The point closes from D5 at z 0 down to the tip: its surface normal at the angle t points
    // into the hole: (-cos t, -sin t, 2.5/3).
    let pair = seams.map(|s| [unit(s[0]), unit(s[1])]);
    run(
        vec![wall, first, second],
        vec![
            edge([0, 1], &low[..=half]),
            edge([0, 2], &low[half..]),
            seam([1, 2], low[0], tip, pair.map(|p| [p[0], p[0]])),
            seam([1, 2], low[half], tip, pair.map(|p| [p[1], p[1]])),
        ],
    )
}

#[test]
fn a_drill_point_in_two_half_cones_is_not_a_curved_end() {
    let seams = Some([[-1.0, 0.0, 2.5 / 3.0], [1.0, 0.0, 2.5 / 3.0]]);
    assert!(drill_point_halves(seams).is_empty());
}

/// A countersunk hole on a round shaft (CamCraftLabs#1637): the finding stays, and the two half
/// cones of the countersink are no ends of it. The hole is D5 from z 0 to z 6, the countersink
/// opens it to D11 on the shaft of radius 10 along X.
fn shaft_countersink(seams: Option<[[f64; 3]; 2]>) -> Vec<Hit> {
    let g = Bore::z(0.0, 0.0, 2.5);
    let (low, mid) = (g.line(|_| 0.0), g.line(|_| 6.0));
    // At the angle t the countersink meets the shaft at
    // (5.5 cos t, 5.5 sin t, sqrt(100 - (5.5 sin t)^2)), which lies on the shaft.
    let out = (0..=N)
        .map(|i| {
            let a = TAU * i as f64 / N as f64;
            let s = a.sin();
            [5.5 * a.cos(), 5.5 * s, (100.0 - 30.25 * s * s).sqrt()]
        })
        .collect::<Vec<V>>();
    let half = N / 2;
    let up = [0.0, 0.0, 1.0];
    let mut wall = g.wall(0);
    band(&mut wall, &low, &mid);
    let mut first = face(2, "cone", up);
    let mut second = face(3, "cone", up);
    band(&mut first, &mid[..=half], &out[..=half]);
    band(&mut second, &mid[half..], &out[half..]);
    let mut shaft = Face {
        tolerance: 0.0,
        origin: Some([0.0; 3]),
        axis: Some([1.0, 0.0, 0.0]),
        radius: Some(10.0),
        concave: Some(false),
        ..face(1, "cylinder", [0.0, 0.0, 1.0])
    };
    let far: Vec<V> = out.iter().map(|p| [p[0] * 3.0, p[1], p[2]]).collect();
    band(&mut shaft, &out, &far);
    let floor = flat(4, [0.0, 0.0, -1.0], [0.0; 3], &low, 2.0);
    // The countersink opens from D5 at z 6 to D11: its surface normal at the angle t points into
    // the hole: (-cos t, -sin t, 3/4).
    let pair = seams.map(|s| [unit(s[0]), unit(s[1])]);
    run(
        vec![wall, shaft, first, second, floor],
        vec![
            edge([0, 2], &mid[..=half]),
            edge([0, 3], &mid[half..]),
            seam([2, 3], mid[0], out[0], pair.map(|p| [p[0], p[0]])),
            seam([2, 3], mid[half], out[half], pair.map(|p| [p[1], p[1]])),
            edge([2, 1], &out[..=half]),
            edge([3, 1], &out[half..]),
            edge([0, 4], &low),
        ],
    )
}

#[test]
fn a_countersunk_hole_on_a_round_shaft_keeps_the_finding() {
    let seams = Some([[-1.0, 0.0, 0.75], [1.0, 0.0, 0.75]]);
    let h = shaft_countersink(seams);
    assert_eq!(h.len(), 1, "{h:?}");
    let f = &h[0].finding;
    assert_eq!(f.rule_id, "MACH-HOLE-CROSS");
    assert!(
        f.what
            .ends_with("D5.00 hole starts or ends on curved face 1"),
        "{}",
        f.what
    );
    assert_eq!(h[0].faces, vec![0, 1]);
}

/// [`same_cone`] on a part of cone faces: 1 and 2 are the halves of one cone (their seam has the
/// two exact normals of the surface), 3 is another cone at a step (the normals differ there),
/// 4 and 5 share a seam in a file without normals, 5 and 6 are two cones that meet at a curved
/// edge in a file without normals, and 1 and 7 are a cone and a cylinder of one smooth seam.
#[test]
fn same_cone_reads_the_seam_of_one_cone_and_not_a_step() {
    let faces = vec![
        face(1, "cone", [0.0; 3]),
        face(2, "cone", [0.0; 3]),
        face(3, "cone", [0.0; 3]),
        face(4, "cone", [0.0; 3]),
        face(5, "cone", [0.0; 3]),
        face(6, "cone", [0.0; 3]),
        face(7, "cylinder", [0.0; 3]),
    ];
    let n = unit([-1.0, 0.0, 0.25]);
    let edges = vec![
        seam([1, 2], [2.5, 0.0, 0.0], [0.0, 0.0, -3.0], Some([n, n])),
        seam(
            [2, 3],
            [5.0, 0.0, 0.0],
            [0.0, 0.0, 4.0],
            Some([n, unit([0.0, -1.0, 0.0])]),
        ),
        seam([4, 5], [1.0, 0.0, 0.0], [0.0, 0.0, 2.0], None),
        Edge {
            faces: vec![5, 6],
            line: false,
            a: [1.0, 0.0, 0.0],
            b: [0.0, 0.0, 2.0],
            mid: [0.5, 0.0, 1.0],
            normals: None,
        },
        seam([1, 7], [2.5, 0.0, 0.0], [2.5, 0.0, 5.0], Some([n, n])),
    ];
    let brep = Brep {
        volume: 1.0,
        faces,
        edges,
    };
    assert!(
        crate::edgegeo::same_cone(&brep, 1, 2),
        "the two halves of one cone"
    );
    assert!(
        !crate::edgegeo::same_cone(&brep, 2, 3),
        "a step between two cones"
    );
    assert!(
        crate::edgegeo::same_cone(&brep, 4, 5),
        "a seam of a file without normals"
    );
    assert!(
        !crate::edgegeo::same_cone(&brep, 5, 6),
        "a curved edge is not a seam"
    );
    assert!(
        !crate::edgegeo::same_cone(&brep, 1, 7),
        "a cylinder is no cone"
    );
    assert!(
        !crate::edgegeo::same_cone(&brep, 1, 3),
        "no edge between them"
    );
}
