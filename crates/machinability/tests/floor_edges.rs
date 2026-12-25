//! A round along the floor of a pocket is a floor edge, measured by the depth of the pocket; an
//! upright corner is measured by its length, as before (CamCraftLabs#1287).
//! Provenance: our own geometry, pockets built here.

use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub, unit};
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, analyze};
use std::f64::consts::FRAC_PI_2;

const UP: V = [0.0, 0.0, 1.0];

/// A pocket in the top of a block: half its width and half its length, its depth, the radius along
/// the floor of its two long walls, the radius of its four upright corners (0: sharp), and how far
/// the floor goes up for each mm along the pocket.
#[derive(Clone, Copy)]
struct Pocket {
    a: f64,
    b: f64,
    deep: f64,
    r: f64,
    rc: f64,
    slope: f64,
}

const WIDE: Pocket = Pocket {
    a: 20.0,
    b: 30.0,
    deep: 8.0,
    r: 3.0,
    rc: 0.0,
    slope: 0.0,
};

/// Adds a face of these polygons, each turned so that it looks along `to`.
fn face(out: &mut Vec<Face>, to: V, polygons: Vec<Vec<V>>) -> &mut Face {
    let (mut vertices, mut triangles, mut area) = (Vec::new(), Vec::new(), 0.0);
    for mut p in polygons {
        // The first corner that is a real one: a rounded foot starts with straight sides.
        if dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), to) < 0.0 {
            p.reverse();
        }
        let first = vertices.len();
        for i in 1..p.len() - 1 {
            triangles.push([first, first + i, first + i + 1]);
            area += len(cross(sub(p[i], p[0]), sub(p[i + 1], p[0]))) / 2.0;
        }
        vertices.extend(p);
    }
    let id = out.len();
    out.push(Face {
        id,
        kind: "plane".into(),
        area,
        normal: unit(to),
        origin: Some(vertices[0]),
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices,
        triangles,
    });
    &mut out[id]
}

/// Adds a quarter of a hollow cylinder.
fn round(out: &mut Vec<Face>, to: V, (axis, origin, r): (V, V, f64), strips: Vec<Vec<V>>) {
    let f = face(out, to, strips);
    let along = f.vertices.iter().map(|v| dot(*v, axis));
    let (lo, hi) = along.fold((f64::MAX, f64::MIN), |m, t| (m.0.min(t), m.1.max(t)));
    f.kind = "cylinder".into();
    f.area = r * FRAC_PI_2 * (hi - lo);
    (f.axis, f.origin) = (Some(axis), Some(origin));
    (f.radius, f.concave) = (Some(r), Some(true));
}

/// A quarter circle in steps of 10 degrees, as sine and cosine.
fn quarter() -> Vec<(f64, f64)> {
    let at = |i: i32| f64::from(i * 10).to_radians().sin_cos();
    (0..=9).map(at).collect()
}

fn part(p: Pocket) -> Brep {
    let Pocket {
        a, b, deep, r, rc, ..
    } = p;
    let (x, y, high) = (a + 10.0, b + 10.0, 20.0 + deep);
    let floor = |y: f64| 20.0 + p.slope * y;
    let straight = b - rc;
    let mut f = Vec::new();
    let quad = |x0: f64, y0: f64, x1: f64, y1: f64, z: &dyn Fn(f64) -> f64| {
        let at = |x: f64, y: f64| [x, y, z(y)];
        vec![at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)]
    };
    let top = |_: f64| high;
    // The outside of the block.
    face(&mut f, [0.0, 0.0, -1.0], vec![quad(-x, -y, x, y, &|_| 0.0)]);
    for s in [1.0, -1.0] {
        let side = |u: f64, z: f64| [s * x, u * y, z];
        let end = |u: f64, z: f64| [u * x, s * y, z];
        let c = [(-1.0, 0.0), (1.0, 0.0), (1.0, high), (-1.0, high)];
        let polygons = vec![c.map(|(u, z)| side(u, z)).to_vec()];
        face(&mut f, [s, 0.0, 0.0], polygons);
        let polygons = vec![c.map(|(u, z)| end(u, z)).to_vec()];
        face(&mut f, [0.0, s, 0.0], polygons);
    }
    let mut rim = vec![
        quad(-x, b, x, y, &top),
        quad(-x, -y, x, -b, &top),
        quad(a, -b, x, b, &top),
        quad(-x, -b, -a, b, &top),
    ];
    let mut floors = vec![quad(r - a, -straight, a - r, straight, &floor)];
    let q = quarter();
    // The round along the floor of the wall at `s`, seen along the pocket.
    let foot =
        |s: f64, (sin, cos): (f64, f64), y: f64| [s * (a - r + r * cos), y, floor(y) + r - r * sin];
    // The upright corner at `s`, `e`.
    let corner =
        |s: f64, e: f64, (sin, cos): (f64, f64)| [s * (a - rc + rc * cos), e * (b - rc + rc * sin)];
    for e in [1.0, -1.0] {
        let mut wall = vec![[rc - a, e * b, high], [a - rc, e * b, high]];
        if rc > 0.0 {
            let low = floor(e * b);
            wall.extend([[a - rc, e * b, low], [rc - a, e * b, low]]);
            let right = q.iter().map(|k| corner(1.0, e, *k));
            let left = q.iter().rev().map(|k| corner(-1.0, e, *k));
            floors.push(right.chain(left).map(|[x, y]| [x, y, floor(y)]).collect());
        } else {
            wall.extend(q.iter().map(|k| foot(1.0, *k, e * b)));
            wall.extend(q.iter().rev().map(|k| foot(-1.0, *k, e * b)));
        }
        face(&mut f, [0.0, -e, 0.0], vec![wall]);
    }
    for s in [1.0, -1.0] {
        let ends = [-straight, straight];
        let [low, up] = [floor(ends[0]) + r, floor(ends[1]) + r];
        let wall = [
            [s * a, ends[0], low],
            [s * a, ends[1], up],
            [s * a, ends[1], high],
            [s * a, ends[0], high],
        ];
        face(&mut f, [-s, 0.0, 0.0], vec![wall.to_vec()]);
        let strip = |w: &[(f64, f64)]| {
            let [k, m] = [w[0], w[1]];
            vec![
                foot(s, k, ends[0]),
                foot(s, k, ends[1]),
                foot(s, m, ends[1]),
                foot(s, m, ends[0]),
            ]
        };
        let axis = unit([0.0, 1.0, p.slope]);
        let on = [s * (a - r), 0.0, floor(0.0) + r];
        round(
            &mut f,
            [-s, 0.0, 1.0],
            (axis, on, r),
            q.windows(2).map(strip).collect(),
        );
        for e in [1.0, -1.0].into_iter().filter(|_| rc > 0.0) {
            // The round along the floor ends short of the upright corner.
            let y = e * straight;
            let cap =
                |w: &[(f64, f64)]| vec![[s * a, y, floor(y)], foot(s, w[0], y), foot(s, w[1], y)];
            face(&mut f, [0.0, e, 0.0], q.windows(2).map(cap).collect());
            let strip = |w: &[(f64, f64)]| {
                let [k, m] = [corner(s, e, w[0]), corner(s, e, w[1])];
                vec![
                    [k[0], k[1], floor(k[1])],
                    [m[0], m[1], floor(m[1])],
                    [m[0], m[1], high],
                    [k[0], k[1], high],
                ]
            };
            let on = [s * (a - rc), e * (b - rc), 0.0];
            round(
                &mut f,
                [-s, -e, 0.0],
                (UP, on, rc),
                q.windows(2).map(strip).collect(),
            );
            rim.extend(q.windows(2).map(|w| {
                let [k, m] = [corner(s, e, w[0]), corner(s, e, w[1])];
                vec![[s * a, e * b, high], [k[0], k[1], high], [m[0], m[1], high]]
            }));
        }
    }
    face(&mut f, UP, rim);
    face(&mut f, [0.0, -p.slope, 1.0], floors);
    Brep {
        volume: 8.0 * x * y * high / 2.0 - 4.0 * a * b * deep,
        faces: f,
        edges: Vec::new(),
    }
}

/// The part with every point and direction through `turn`.
fn turned(mut b: Brep, turn: impl Fn(V) -> V) -> Brep {
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(|v| *v = turn(*v));
        f.normal = turn(f.normal);
        (f.axis, f.origin) = (f.axis.map(&turn), f.origin.map(&turn));
    }
    b
}

fn about_z(deg: f64) -> impl Fn(V) -> V {
    let (s, c) = deg.to_radians().sin_cos();
    move |v| [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}

fn about_x(deg: f64) -> impl Fn(V) -> V {
    let (s, c) = deg.to_radians().sin_cos();
    move |v| [v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]]
}

fn rate(b: &Brep, directions: Option<&[V]>) -> Analysis {
    let mut s = Settings::default();
    if let Some(d) = directions {
        s.directions = d.to_vec();
    }
    analyze("pocket", b, &s).expect("analyze")
}

/// The radius findings of a rating, without their titles, sorted.
fn radii(a: &Analysis) -> Vec<String> {
    let mut out: Vec<String> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id.ends_with("-RADIUS"))
        .map(|f| f.what.split_once(": ").expect("title").1.to_string())
        .collect();
    out.sort();
    out
}

#[test]
fn a_floor_edge_with_a_common_radius_is_a_tool_line_and_no_finding() {
    let a = rate(&part(WIDE), None);
    assert_eq!(radii(&a), Vec::<String>::new());
    assert_eq!(a.tools.len(), 1, "{:?}", a.tools);
    assert!(
        a.tools[0]
            .text
            .starts_with("bull-nose or ball end mill with an R3.00 corner: rounded floor edge"),
        "{:?}",
        a.tools
    );
    assert_eq!(a.tools[0].faces.len(), 2, "both edges: {:?}", a.tools);
    // Seen from a side too, the pocket stays a pocket.
    let six = rate(&part(WIDE), Some(&six_axes()));
    assert_eq!(radii(&six), Vec::<String>::new());
}

#[test]
fn a_small_floor_edge_is_measured_by_the_depth_of_the_pocket() {
    let p = Pocket { r: 1.0, ..WIDE };
    let shallow = rate(&part(Pocket { deep: 6.0, ..p }), None);
    let small = "rounded floor edge, R1.00";
    assert_eq!(radii(&shallow), [small, small]);
    assert!(shallow.tools.is_empty(), "the findings name the tool");
    let deep = rate(&part(Pocket { deep: 20.0, ..p }), None);
    let found = "rounded floor edge, R1.00, 20.0 mm deep";
    assert_eq!(radii(&deep), [small, small, found, found]);
    for f in &deep.report.findings {
        let why = &f.why.text;
        if f.rule_id.ends_with("-RADIUS") {
            assert!(why.contains("ball end mill with an R1.00 corner"), "{why}");
        }
        if f.rule_id == "MACH-DEEP-RADIUS" {
            assert_eq!(
                f.why.measured.as_deref(),
                Some("depth 10.0 x tool diameter")
            );
        }
    }
}

/// A bull-nose end mill is as thick as the pocket has room for: a deep pocket with R3 along the
/// floor is a finding only when it is narrow.
#[test]
fn the_room_of_the_pocket_sets_the_tool_of_a_common_radius() {
    let deep = Pocket { deep: 30.0, ..WIDE };
    assert_eq!(radii(&rate(&part(deep), None)), Vec::<String>::new());
    let groove = Pocket { a: 3.01, ..deep };
    let found = radii(&rate(&part(groove), None));
    assert_eq!(found, ["rounded floor edge, R3.00, 30.0 mm deep"]);
}

#[test]
fn a_part_at_an_angle_has_the_same_findings() {
    let b = part(Pocket {
        r: 1.0,
        deep: 20.0,
        ..WIDE
    });
    let straight = radii(&rate(&b, None));
    for deg in [17.0, 45.0, 90.0] {
        let t = rate(&turned(b.clone(), about_z(deg)), None);
        assert_eq!(radii(&t), straight, "turned {deg}");
    }
}

/// On a sloped floor, or in a part that leans, the round is between the two: it is a floor edge up
/// to 45 degrees, and its depth is that of its deepest place, never its length.
#[test]
fn a_round_on_a_sloped_floor_is_measured_by_its_wall() {
    let depth = |a: &Analysis| -> f64 {
        let r = radii(a);
        let deep = r.iter().find_map(|w| {
            w.strip_prefix("rounded floor edge, R1.00, ")?
                .strip_suffix(" mm deep")
        });
        deep.unwrap_or_else(|| panic!("{r:?}")).parse().expect("mm")
    };
    let p = Pocket {
        r: 1.0,
        deep: 15.0,
        ..WIDE
    };
    // The wall is 15 + 0.2 x 24 = 19.8 high at the last place that is measured.
    let sloped = depth(&rate(&part(Pocket { slope: 0.2, ..p }), None));
    assert!((sloped - 19.8).abs() < 0.2, "{sloped}");
    // The wall of a leaning pocket is measured along the tool: 15 / cos 20.
    let leaning = depth(&rate(&turned(part(p), about_x(20.0)), None));
    assert!((leaning - 15.96).abs() < 0.3, "{leaning}");
}

/// Where a floor edge and an upright corner of one radius meet, each is told as what it is.
#[test]
fn a_floor_edge_and_an_upright_corner_that_meet_stay_two_findings() {
    let b = part(Pocket {
        b: 6.0,
        r: 2.0,
        rc: 2.0,
        deep: 20.0,
        ..WIDE
    });
    let one = [
        "inside radius R2.00",
        "inside radius R2.00 is 20.0 mm deep",
        "rounded floor edge, R2.00",
        "rounded floor edge, R2.00, 20.0 mm deep",
    ];
    let want: Vec<&str> = one.into_iter().flat_map(|w| [w, w]).collect();
    assert_eq!(radii(&rate(&b, None)), want);
}
