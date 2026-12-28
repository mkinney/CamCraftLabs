//! CamCraftLabs#1406: the core that floats and the thin sand that traps steam reach `check-part`,
//! so another plugin (MoldCraft) can ask for them. The parts are boxes with a channel or a slot cut
//! out, listed the way SolidCraft lists a body. Provenance: our own geometry.

use moldability_plugin::check_part::{check, wanted};
use moldability_plugin::direct::Listed;
use serde_json::{Value, json};
use std::collections::BTreeMap;

type P = [f64; 3];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: P, s: f64) -> P {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len(a: P) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
/// Half the area of the triangle a-b-c.
fn tri(a: P, b: P, c: P) -> f64 {
    len(cross(sub(b, a), sub(c, a))) / 2.0
}

/// The cell planes of the box less the cuts: the coordinate along each axis of every cell wall.
fn planes(size: P, cuts: &[(P, P)]) -> Vec<Vec<f64>> {
    (0..3)
        .map(|k| {
            let mut v = vec![0.0, size[k]];
            v.extend(cuts.iter().flat_map(|(a, b)| [a[k], b[k]]));
            v.retain(|x| (0.0..=size[k]).contains(x));
            v.sort_by(f64::total_cmp);
            v.dedup();
            v
        })
        .collect()
}

/// The square on each side of every full cell whose neighbour is not full, wound outwards: the
/// boundary of the box less the cuts. Every square is flat, so the body is a set of plane faces.
fn quads(size: P, cuts: &[(P, P)]) -> Vec<[P; 4]> {
    let planes = planes(size, cuts);
    let full = |c: [i64; 3]| {
        let mut mid = [0.0; 3];
        for k in 0..3 {
            if c[k] < 0 || c[k] as usize + 1 >= planes[k].len() {
                return false;
            }
            mid[k] = (planes[k][c[k] as usize] + planes[k][c[k] as usize + 1]) / 2.0;
        }
        !cuts
            .iter()
            .any(|(a, b)| (0..3).all(|k| mid[k] > a[k] && mid[k] < b[k]))
    };
    let mut out = Vec::new();
    let n = [0, 1, 2].map(|k| planes[k].len() as i64 - 1);
    for x in 0..n[0] {
        for y in 0..n[1] {
            for z in 0..n[2] {
                let c = [x, y, z];
                for k in 0..3 {
                    for side in [0, 1i64] {
                        let mut next = c;
                        next[k] += 2 * side - 1;
                        if !full(c) || full(next) {
                            continue;
                        }
                        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
                        let at = |du: i64, dv: i64| {
                            let mut p = [0.0; 3];
                            p[k] = planes[k][(c[k] + side) as usize];
                            p[u] = planes[u][(c[u] + du) as usize];
                            p[v] = planes[v][(c[v] + dv) as usize];
                            p
                        };
                        let mut q = [at(0, 0), at(1, 0), at(1, 1), at(0, 1)];
                        if side == 0 {
                            q.reverse();
                        }
                        out.push(q);
                    }
                }
            }
        }
    }
    out
}

/// The squares as SolidCraft lists one body: flat faces named `Part:F<i>`, the mesh in the order of
/// the faces, two triangles per square, and no edges (every face is a plane).
fn listed(quads: &[[P; 4]]) -> Listed {
    let key = |p: P| {
        [
            (p[0] * 1e6).round() as i64,
            (p[1] * 1e6).round() as i64,
            (p[2] * 1e6).round() as i64,
        ]
    };
    let (mut positions, mut seen) = (Vec::new(), BTreeMap::new());
    let mut corners: Vec<Vec<usize>> = Vec::with_capacity(quads.len());
    for q in quads {
        let mut row = Vec::with_capacity(4);
        for p in q {
            let k = key(*p);
            let i = match seen.get(&k) {
                Some(&i) => i,
                None => {
                    let i = positions.len();
                    positions.push(*p);
                    seen.insert(k, i);
                    i
                }
            };
            row.push(i);
        }
        corners.push(row);
    }
    let (mut faces, mut triangles) = (Vec::with_capacity(quads.len()), Vec::new());
    for (i, row) in corners.iter().enumerate() {
        let (a, b, c, d) = (
            positions[row[0]],
            positions[row[1]],
            positions[row[2]],
            positions[row[3]],
        );
        let n = scale(
            cross(sub(b, a), sub(c, a)),
            1.0 / len(cross(sub(b, a), sub(c, a))),
        );
        faces.push(json!({
            "index": i,
            "name": format!("Part:F{i}"),
            "surface_type": "plane",
            "exact": true,
            "area": tri(a, b, c) + tri(a, c, d),
            "plane_normal": n,
            "centroid": scale(add(add(a, b), add(c, d)), 0.25),
            "point": scale(add(add(a, b), add(c, d)), 0.25),
        }));
        triangles.push(json!([row[0], row[1], row[2]]));
        triangles.push(json!([row[0], row[2], row[3]]));
    }
    Listed {
        faces: json!({ "faces": faces }),
        edges: json!({ "edges": [] }),
        mesh: json!({ "positions": positions, "triangles": triangles }),
    }
}

/// The check of one body as a sand casting in aluminium, as another plugin asks for it.
fn sand_casting(size: P, cuts: &[(P, P)]) -> Value {
    let body = listed(&quads(size, cuts));
    let ask =
        wanted(&json!({"process": "gravity-sand", "material": "aluminium-a356"})).expect("params");
    let c = check(&ask.settings, &["Part".to_string()], &[(body, 0.1)], None).expect("check");
    c.reply["findings"].clone()
}

fn finding<'a>(findings: &'a Value, rule: &str) -> &'a Value {
    findings
        .as_array()
        .expect("findings")
        .iter()
        .find(|f| f["rule_id"] == rule)
        .unwrap_or_else(|| panic!("no {rule} in {findings}"))
}

/// CamCraftLabs#1406: the core that floats reaches `check-part`. A 20 x 20 channel runs through
/// the box along X; the sand in it is a core the metal lifts.
#[test]
fn a_sand_casting_asks_for_the_core_lift() {
    let findings = sand_casting(
        [80.0, 80.0, 40.0],
        &[([0.0, 30.0, 10.0], [80.0, 50.0, 30.0])],
    );
    let what = finding(&findings, "CAST-CORE-FLOAT")["what"]
        .as_str()
        .expect("what");
    assert!(what.contains("cm3"), "{what}");
    assert!(what.contains(" g,"), "{what}");
}

/// CamCraftLabs#1406: the thin sand that traps steam reaches `check-part`. A 6 mm slot runs down
/// the middle of the box, leaving two ribs 12 mm wide; the vent goes into that sand.
#[test]
fn a_sand_casting_asks_for_its_vents() {
    let findings = sand_casting(
        [30.0, 80.0, 40.0],
        &[([12.0, 0.0, 10.0], [18.0, 80.0, 40.0])],
    );
    let sand = finding(&findings, "CAST-THIN-SAND");
    let what = sand["what"].as_str().expect("what");
    assert!(what.contains("6.0 mm thick"), "{what}");
    let fix = sand["fix"].as_str().expect("fix");
    assert!(fix.contains("Push a vent"), "{fix}");
}
