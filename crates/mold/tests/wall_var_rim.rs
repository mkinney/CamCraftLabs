//! MOLD-WALL-VAR (CamCraftLabs#1068): the rim of a box and the bead of a cup are not main walls;
//! a rim at least as wide as the nominal wall is a wall of its own. The sweep counts the runs whose
//! reported range ends outside the wall and the floor.
//! Provenance: our own test geometry; the issue's example box is CamCraftLabs#1068's.
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub};
use mold::Settings;

/// The measured texts of the MOLD-WALL-VAR findings of a part.
fn measured(part: &Brep, material: &str, spacing: f64) -> Vec<String> {
    let s = Settings {
        material: material.into(),
        spacing,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

#[derive(Default)]
struct Builder {
    faces: Vec<Face>,
}

impl Builder {
    fn face(&mut self, normal: V, quads: Vec<[V; 4]>) {
        let id = self.faces.len();
        let mut f = Face {
            tolerance: 0.0,
            id,
            kind: "plane".into(),
            area: 0.0,
            normal,
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        for q in quads {
            // Wind the quad so its normal agrees with the intended one.
            let q = if dot(cross(sub(q[1], q[0]), sub(q[2], q[0])), normal) < 0.0 {
                [q[0], q[2], q[1], q[3]]
            } else {
                q
            };
            let at = f.vertices.len();
            f.vertices.extend(q);
            f.triangles.push([at, at + 1, at + 2]);
            f.triangles.push([at, at + 2, at + 3]);
            f.area += len(cross(sub(q[2], q[0]), sub(q[3], q[1]))) / 2.0;
        }
        self.faces.push(f);
    }

    /// A quad with the given normal.
    fn quad(&mut self, normal: V, q: [V; 4]) {
        self.face(normal, vec![q]);
    }

    /// A disk of radius `rad` at height `z`: facing down when `down`.
    fn fan(&mut self, rad: f64, z: f64, down: bool) {
        let k = 96;
        let id = self.faces.len();
        let mut f = Face {
            tolerance: 0.0,
            id,
            kind: "plane".into(),
            area: 0.0,
            normal: [0.0, 0.0, if down { -1.0 } else { 1.0 }],
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices: vec![[0.0, 0.0, z]],
            triangles: Vec::new(),
        };
        for i in 0..k {
            let t = (if down { -(i as f64) } else { i as f64 }) * std::f64::consts::TAU / k as f64;
            let at = f.vertices.len();
            f.vertices.push([rad * t.cos(), rad * t.sin(), z]);
            f.triangles
                .push([0, at, if down { (at + 1) % k + 1 } else { (at % k) + 1 }]);
            f.area += rad * rad * std::f64::consts::PI / k as f64;
        }
        self.faces.push(f);
    }

    /// A cylindrical shell of radius `rad` from z0 to z1: facing in when `inner`.
    fn shell(&mut self, rad: f64, z0: f64, z1: f64, inner: bool) {
        let k = 96;
        let id = self.faces.len();
        let mut f = Face {
            tolerance: 0.0,
            id,
            kind: "cylinder".into(),
            area: 0.0,
            normal: [0.0; 3],
            origin: Some([0.0, 0.0, z0]),
            axis: Some([0.0, 0.0, 1.0]),
            radius: Some(rad),
            concave: Some(inner),
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        for i in 0..k {
            let t0 = i as f64 * std::f64::consts::TAU / k as f64;
            let t1 = (i + 1) as f64 * std::f64::consts::TAU / k as f64;
            let p = |t: f64, z: f64| [rad * t.cos(), rad * t.sin(), z];
            let (a, b, c, d) = (p(t0, z0), p(t1, z0), p(t1, z1), p(t0, z1));
            let at = f.vertices.len();
            f.vertices.extend([a, b, c, d]);
            if inner {
                f.triangles.push([at, at + 2, at + 1]);
                f.triangles.push([at, at + 3, at + 2]);
            } else {
                f.triangles.push([at, at + 1, at + 2]);
                f.triangles.push([at, at + 2, at + 3]);
            }
            f.area += rad * (t1 - t0) * (z1 - z0);
        }
        self.faces.push(f);
    }

    /// A flat annulus from `r0` to `r1` at height `z`: facing down when `down`.
    fn annulus(&mut self, r0: f64, r1: f64, z: f64, down: bool) {
        let k = 96;
        let id = self.faces.len();
        let mut f = Face {
            tolerance: 0.0,
            id,
            kind: "plane".into(),
            area: 0.0,
            normal: [0.0, 0.0, if down { -1.0 } else { 1.0 }],
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        let pt = |rad: f64, i: usize| {
            let t = (if down { -(i as f64) } else { i as f64 }) * std::f64::consts::TAU / k as f64;
            [rad * t.cos(), rad * t.sin(), z]
        };
        for i in 0..k {
            let j = (i + 1) % k;
            let (a, b, c, d) = (pt(r0, i), pt(r1, i), pt(r1, j), pt(r0, j));
            let at = f.vertices.len();
            f.vertices.extend([a, b, c, d]);
            f.triangles.push([at, at + 1, at + 2]);
            f.triangles.push([at, at + 2, at + 3]);
            f.area += (r1 * r1 - r0 * r0) * std::f64::consts::PI / k as f64;
        }
        self.faces.push(f);
    }
}

impl From<Builder> for Brep {
    fn from(b: Builder) -> Brep {
        Brep {
            volume: 1.0,
            faces: b.faces,
            edges: Vec::new(),
        }
    }
}

/// A square open box `s` x `s` x `h` high, walls `w`, floor `f`, with a rim around the outside of
/// the top edge: `rw` wide (outward) and `rh` high (down from the top).
fn rimmed_box(s: f64, h: f64, w: f64, f: f64, rw: f64, rh: f64) -> Brep {
    let (ro, ri) = (s / 2.0 + rw, s / 2.0 - w);
    let hs = s / 2.0;
    let zb = h - rh;
    let mut b = Builder::default();
    b.quad(
        [0.0, 0.0, -1.0],
        [
            [-hs, -hs, 0.0],
            [hs, -hs, 0.0],
            [hs, hs, 0.0],
            [-hs, hs, 0.0],
        ],
    );
    b.quad(
        [0.0, 0.0, 1.0],
        [[-ri, -ri, f], [ri, -ri, f], [ri, ri, f], [-ri, ri, f]],
    );
    // Cavity sides, facing in.
    b.quad(
        [-1.0, 0.0, 0.0],
        [[ri, -ri, f], [ri, ri, f], [ri, ri, h], [ri, -ri, h]],
    );
    b.quad(
        [1.0, 0.0, 0.0],
        [[-ri, -ri, f], [-ri, ri, f], [-ri, ri, h], [-ri, -ri, h]],
    );
    b.quad(
        [0.0, -1.0, 0.0],
        [[-ri, ri, f], [ri, ri, f], [ri, ri, h], [-ri, ri, h]],
    );
    b.quad(
        [0.0, 1.0, 0.0],
        [[-ri, -ri, f], [ri, -ri, f], [ri, -ri, h], [-ri, -ri, h]],
    );
    // Outer wall sides below the rim, facing out.
    b.quad(
        [0.0, -1.0, 0.0],
        [
            [-hs, -hs, 0.0],
            [hs, -hs, 0.0],
            [hs, -hs, zb],
            [-hs, -hs, zb],
        ],
    );
    b.quad(
        [0.0, 1.0, 0.0],
        [[-hs, hs, 0.0], [hs, hs, 0.0], [hs, hs, zb], [-hs, hs, zb]],
    );
    b.quad(
        [-1.0, 0.0, 0.0],
        [
            [-hs, -hs, 0.0],
            [-hs, hs, 0.0],
            [-hs, hs, zb],
            [-hs, -hs, zb],
        ],
    );
    b.quad(
        [1.0, 0.0, 0.0],
        [[hs, -hs, 0.0], [hs, hs, 0.0], [hs, hs, zb], [hs, -hs, zb]],
    );
    // Rim underside, z = zb, facing down: four bands under the rim only (outside the wall).
    b.quad(
        [0.0, 0.0, -1.0],
        [[-ro, hs, zb], [ro, hs, zb], [ro, ro, zb], [-ro, ro, zb]],
    );
    b.quad(
        [0.0, 0.0, -1.0],
        [[-ro, -ro, zb], [ro, -ro, zb], [ro, -hs, zb], [-ro, -hs, zb]],
    );
    b.quad(
        [0.0, 0.0, -1.0],
        [[hs, -ro, zb], [ro, -ro, zb], [ro, ro, zb], [hs, ro, zb]],
    );
    b.quad(
        [0.0, 0.0, -1.0],
        [[-ro, -ro, zb], [-hs, -ro, zb], [-hs, ro, zb], [-ro, ro, zb]],
    );
    // Rim outer sides, facing out.
    b.quad(
        [0.0, -1.0, 0.0],
        [[-ro, -ro, zb], [ro, -ro, zb], [ro, -ro, h], [-ro, -ro, h]],
    );
    b.quad(
        [0.0, 1.0, 0.0],
        [[-ro, ro, zb], [ro, ro, zb], [ro, ro, h], [-ro, ro, h]],
    );
    b.quad(
        [-1.0, 0.0, 0.0],
        [[-ro, -ro, zb], [-ro, ro, zb], [-ro, ro, h], [-ro, -ro, h]],
    );
    b.quad(
        [1.0, 0.0, 0.0],
        [[ro, -ro, zb], [ro, ro, zb], [ro, ro, h], [ro, -ro, h]],
    );
    // Top ring, z = h, facing up: from the cavity to the rim outer.
    b.quad(
        [0.0, 0.0, 1.0],
        [[-ro, ri, h], [ro, ri, h], [ro, ro, h], [-ro, ro, h]],
    );
    b.quad(
        [0.0, 0.0, 1.0],
        [[-ro, -ro, h], [ro, -ro, h], [ro, -ri, h], [-ro, -ri, h]],
    );
    b.quad(
        [0.0, 0.0, 1.0],
        [[ri, -hs, h], [ro, -hs, h], [ro, hs, h], [ri, hs, h]],
    );
    b.quad(
        [0.0, 0.0, 1.0],
        [[-ro, -hs, h], [-ri, -hs, h], [-ri, hs, h], [-ro, hs, h]],
    );
    b.into()
}

/// A cup: outside radius `r`, height `h`, walls and floor `w` and `f`, with a bead around the
/// outside near the top: `bw` wide and `bh` high.
fn rimmed_cup(r: f64, h: f64, w: f64, f: f64, bw: f64, bh: f64) -> Brep {
    let (ri, rb, zb) = (r - w, r + bw, h - bh);
    let mut b = Builder::default();
    // Bottom disk, facing down; floor top, facing up.
    b.fan(r, 0.0, true);
    b.fan(ri, f, false);
    // Cavity wall at ri, facing in; outer wall at r below the bead; bead outer at rb.
    b.shell(ri, f, h, true);
    b.shell(r, 0.0, zb, false);
    b.shell(rb, zb, h, false);
    // Bead underside, facing down; top ring, facing up.
    b.annulus(r, rb, zb, true);
    b.annulus(ri, rb, h, false);
    b.into()
}

/// The two ends of a measured text: "variation 30.1 % (1.50 to 1.95 mm, nominal wall 1.50 mm)".
fn ends(measure: &str) -> (f64, f64) {
    let part = measure.split('(').nth(1).unwrap_or("");
    let nums: Vec<f64> = part
        .split(['(', ')', ','])
        .flat_map(|w| w.split(" to "))
        .filter_map(|w| w.split(' ').next().and_then(|t| t.parse().ok()))
        .collect();
    (nums[0], nums[1])
}

/// True when a run of the sweep is wrong: a finding whose range ends outside the wall and the
/// floor, or no finding where the wall and the floor differ and the floor is within the rule's
/// reach -- a floor over the thick limit of the nominal wall is MOLD-THICK's, not this rule's
/// (CamCraftLabs#1068).
fn wrong(found: &[String], wall: f64, floor: f64, spacing: f64) -> bool {
    let Some(m) = found.first() else {
        return (wall - floor).abs() > 1e-9 && floor <= wall / 0.6 + spacing / 2.0 + 0.01;
    };
    let (lo, hi) = ends(m);
    let near = |x: f64| (x - wall).abs() < 0.01 || (x - floor).abs() < 0.01;
    !near(lo) || !near(hi)
}

#[test]
fn the_rim_of_the_issue_box_is_not_a_wall() {
    // The issue's example: 45 x 45 x 15, wall 3.3, floor 5, rim 1.4 wide and 2.45 high. At 2 mm
    // main gives 77.3 % (2.45 to 5.00 mm): the height of the rim for a wall. The right answer is
    // 3.30 to 5.00, the wall and the floor.
    let found = measured(&rimmed_box(45.0, 15.0, 3.3, 5.0, 1.4, 2.45), "pp", 2.0);
    assert_eq!(
        found,
        vec!["variation 51.5 % (3.30 to 5.00 mm, nominal wall 3.30 mm)".to_string()],
        "{found:?}"
    );
    // At finer samples the ends stay the wall and the floor; the nominal text may land on the
    // rim-and-wall measure (4.70 mm), which lies between them (CamCraftLabs#1068).
    for spacing in [1.0, 0.5, 0.25] {
        let found = measured(&rimmed_box(45.0, 15.0, 3.3, 5.0, 1.4, 2.45), "pp", spacing);
        assert_eq!(found.len(), 1, "{spacing}: {found:?}");
        assert!(found[0].contains("3.30 to 5.00 mm"), "{spacing}: {found:?}");
    }
}

#[test]
fn the_bead_of_a_cup_is_not_a_wall() {
    // A cup with 1.5 mm wall and floor, 15 mm radius and height, a bead 1.2 mm wide and 1.95 high.
    // Main reports 30.1 % (1.50 to 1.95 mm) at every spacing: the height of the bead for a wall.
    // The bead is narrower than the wall, so its height is not a wall and the cup gives nothing.
    for spacing in [2.0, 1.0, 0.5, 0.25] {
        let found = measured(&rimmed_cup(15.0, 15.0, 1.5, 1.5, 1.2, 1.95), "pp", spacing);
        assert!(found.is_empty(), "{spacing}: {found:?}");
    }
}

#[test]
fn a_rim_as_wide_as_the_wall_is_a_wall_of_its_own() {
    // A rim 2.5 mm wide on a 2 mm wall: wider than the nominal wall, it is a shelf the part stands
    // on, not a ledge (the decision of CamCraftLabs#1068). Its height counts as a wall, so the
    // range runs from the rim's height to the floor.
    let found = measured(&rimmed_box(30.0, 15.0, 2.0, 3.0, 2.5, 1.5), "pp", 1.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("1.50 to 3.00 mm"), "{found:?}");
}

/// A sweep of the runs that were wrong on main: boxes and cups with a rim narrower than the wall,
/// two resins and three spacings. A run is wrong when its range ends outside the wall and the
/// floor, or when the wall and the floor differ and there is no finding.
fn sweep(
    boxes: &[(f64, f64, f64, f64, f64, f64)],
    cups: &[(f64, f64, f64, f64)],
    materials: &[&str],
    spacings: &[f64],
) -> Vec<String> {
    let mut bad = Vec::new();
    for &(s, h, w, f, rw, rh) in boxes {
        for m in materials {
            for &sp in spacings {
                let found = measured(&rimmed_box(s, h, w, f, rw, rh), m, sp);
                if wrong(&found, w, f, sp) {
                    bad.push(format!(
                        "box {s}x{s}x{h} w{w} f{f} rim {rw}x{rh} {m} at {sp}: {found:?}"
                    ));
                }
            }
        }
    }
    for &(r, w, bw, bh) in cups {
        for m in materials {
            for &sp in spacings {
                let found = measured(&rimmed_cup(r, r, w, w, bw, bh), m, sp);
                if wrong(&found, w, w, sp) {
                    bad.push(format!(
                        "cup r{r} w{w} bead {bw}x{bh} {m} at {sp}: {found:?}"
                    ));
                }
            }
        }
    }
    bad
}

/// A few boxes and cups at 1 mm and half a mm, in debug as well: the shape of the rule holds over
/// the sweep, not only on the two parts above.
#[test]
fn a_few_rimmed_boxes_and_cups_are_not_walls() {
    let boxes = [
        (30.0, 15.0, 2.0, 3.0, 0.8, 1.2),
        (45.0, 15.0, 3.0, 5.0, 1.6, 2.45),
        (60.0, 20.0, 2.0, 3.0, 1.2, 2.0),
    ];
    let cups = [(15.0, 1.5, 1.2, 1.95), (25.0, 2.5, 1.6, 1.2)];
    let bad = sweep(&boxes, &cups, &["pp"], &[1.0, 0.5]);
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
}

/// Every box and cup of the grid, at 2, 1 and 0.5 mm. A debug build needs over half an hour, so
/// only a release build runs it (or `--include-ignored`); the few runs above run in both.
#[test]
#[cfg_attr(debug_assertions, ignore = "slow in a debug build")]
fn the_sweep_of_rimmed_boxes_and_cups_is_right() {
    let mut boxes = Vec::new();
    for s in [30.0, 45.0, 60.0] {
        for w in [2.0, 3.0] {
            for f in [3.0, 5.0] {
                // A floor over the thick limit of the nominal wall is MOLD-THICK's, not this
                // rule's; with it out of reach the wall measure through the rim (w + rw), a real
                // thickness at the height of the rim, can be the thick end (CamCraftLabs#1068).
                if f > w / 0.6 + 1.0 {
                    continue;
                }
                for rw in [0.8, 1.2, 1.6] {
                    if rw < w {
                        for rh in [1.2, 2.0, 2.45] {
                            boxes.push((s, 15.0, w, f, rw, rh));
                        }
                    }
                }
            }
        }
    }
    let mut cups = Vec::new();
    for r in [15.0, 20.0, 25.0] {
        for w in [1.5, 2.0, 2.5] {
            for bw in [0.8, 1.2, 1.6] {
                if bw < w {
                    for bh in [1.2, 1.95] {
                        cups.push((r, w, bw, bh));
                    }
                }
            }
        }
    }
    let bad = sweep(&boxes, &cups, &["pp", "abs"], &[2.0, 1.0, 0.5]);
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
}
