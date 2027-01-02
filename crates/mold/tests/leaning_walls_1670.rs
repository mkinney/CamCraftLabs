//! CamCraftLabs#1670: a tray or a cup whose walls lean outward is no undercut. The default parting
//! plane goes to its rim, and a core of the other half forms its inside through the plane; turned
//! over, the plane stays at the rim below. A side hole, a hook and a rim that closes inward stay
//! found, and `mold make` refuses a mold with such a core, which its flat split does not make.
//! Provenance: our own geometry, meshed here from a profile; the cases are from the issue.

#[allow(dead_code)]
#[path = "support/rounded_block.rs"]
mod rounded_block;

use machinability::brep::{Brep, Edge};
use machinability::geom::{V, scale};
use mold::{Check, Settings};
use rounded_block::{add, line};

/// A lean of 1 degree: mm outward for each mm up.
const LEAN: f64 = 0.017_455;

/// A part round Z from its profile (half width, height), from the middle of the bottom outward, up
/// and back to the middle: square for n = 4 (each of its sides a plane), else round. A band that is
/// flat is one face. `at` moves and turns each point.
fn part(n: usize, profile: &[[f64; 2]], at: impl Fn(V) -> V) -> Brep {
    let mut b = Brep {
        volume: 0.0,
        faces: vec![],
        edges: vec![],
    };
    let ring = |p: [f64; 2]| -> Vec<V> { line(p, n).into_iter().map(&at).collect() };
    let mut below: Vec<usize> = vec![];
    for w in profile.windows(2) {
        let (low, high) = (ring(w[0]), ring(w[1]));
        let mut sides = rounded_block::band(&low, &high);
        for side in &mut sides {
            side.retain(|t| {
                let n = machinability::geom::cross(
                    machinability::geom::sub(t[1], t[0]),
                    machinability::geom::sub(t[2], t[0]),
                );
                machinability::geom::len(n) > 1e-9
            });
        }
        let flat = w[0][1] == w[1][1];
        let ids = if flat {
            vec![add(&mut b, "plane", sides.concat()); n]
        } else if n == 4 {
            let plane = |t| add(&mut b, "plane", t);
            sides.into_iter().map(plane).collect()
        } else {
            let id = add(&mut b, "cone", sides.concat());
            b.faces[id].axis = Some([0.0, 0.0, 1.0]);
            vec![id; n]
        };
        let mut join = |faces: [usize; 2], p: V, q: V| {
            if faces[0] != faces[1] {
                b.edges.push(Edge {
                    faces: faces.to_vec(),
                    line: true,
                    a: p,
                    b: q,
                    mid: scale([p[0] + q[0], p[1] + q[1], p[2] + q[2]], 0.5),
                    normals: None,
                });
            }
        };
        for k in 0..n {
            let next = (k + 1) % n;
            if let Some(under) = below.get(k) {
                join([*under, ids[k]], low[k], low[next]);
            }
            join([ids[k], ids[next]], low[next], high[next]);
        }
        below = ids;
    }
    assert!(b.volume > 0.0, "the part is inside out");
    b
}

/// The profile of a tray 20 mm high: 2 mm wall and floor, its walls leaning outward by `lean` mm
/// for each mm up, with a flange `flange` mm wide and 2 mm thick at the rim.
fn tray(lean: f64, flange: f64) -> Vec<[f64; 2]> {
    let out = |z: f64| 20.0 + lean * z;
    let mut p = vec![[0.0, 0.0], [out(0.0), 0.0]];
    if flange > 0.0 {
        let wide = out(18.0) + flange;
        p.extend([[out(18.0), 18.0], [wide, 18.0], [wide, 20.0]]);
    } else {
        p.push([out(20.0), 20.0]);
    }
    p.extend([[out(20.0) - 2.0, 20.0], [out(2.0) - 2.0, 2.0], [0.0, 2.0]]);
    p
}

fn same(p: V) -> V {
    p
}

/// Turned over about X, with the rim at height 0.
fn over(p: V) -> V {
    [p[0], -p[1], 20.0 - p[2]]
}

fn check(b: &Brep, parting: Option<f64>) -> Check {
    let s = Settings {
        parting,
        material: "abs".to_string(),
        spacing: 2.5,
        ..Settings::default()
    };
    mold::check("part", b, &s).expect("a check")
}

fn held(c: &Check) -> Vec<usize> {
    let rules = ["MOLD-UNDERCUT", "MOLD-STRIP"];
    let marks = c.marks.iter();
    marks
        .filter(|m| rules.contains(&m.rule_id.as_str()))
        .flat_map(|m| m.faces.clone())
        .collect()
}

/// The square tray, the round cup, both with a flange at the rim, by the lean of their walls. At
/// the least lean here the wall is under the draft that it needs, which is a note of its own.
#[test]
fn an_open_part_that_widens_to_its_rim_has_no_undercut() {
    for n in [4, 48] {
        for flange in [0.0, 5.0] {
            for lean in [0.2 * LEAN, LEAN, 5.0 * LEAN, 1.0] {
                let b = part(n, &tray(lean, flange), same);
                let name = format!("{n} sides, flange {flange}, lean {lean}");
                let c = check(&b, None);
                assert_eq!(held(&c), [0; 0], "{name}");
                let to = if flange > 0.0 { 18.0 } else { 20.0 };
                let r = c.parting_raised.as_ref().expect(&name);
                assert!((r.to - to).abs() < 1e-6 && r.leaning, "{name}: {r:?}");
                assert!(!c.core_faces.is_empty(), "{name}");
                let note = mold::parting::raised_note(r);
                assert!(note.contains("the part is wider at"), "{note}");
                let c = check(&b, Some(20.0));
                assert_eq!(held(&c), [0; 0], "{name}, the plane typed at the rim");
                assert!(c.parting_raised.is_none());
            }
        }
    }
}

/// The same parts upside down stand on their rim: the plane stays there, and their inside is a core
/// of the half below.
#[test]
fn the_same_part_turned_over_keeps_the_plane_at_its_rim() {
    for n in [4, 48] {
        for flange in [0.0, 5.0] {
            let b = part(n, &tray(LEAN, flange), over);
            let c = check(&b, None);
            let name = format!("{n} sides, flange {flange}");
            assert_eq!(held(&c), [0; 0], "{name}");
            assert!(c.parting.abs() < 1e-6, "{name}: {}", c.parting);
            assert!(!c.core_faces.is_empty(), "{name}");
        }
    }
}

/// The draft of the walls is measured the way each of them leaves: 1 degree is enough on both
/// skins, and 0.2 degree is a finding with a step that pulls the way of its faces.
#[test]
fn the_draft_is_measured_the_way_each_wall_leaves() {
    let drafts = |c: &Check| -> Vec<Vec<usize>> {
        let marks = c.marks.iter().filter(|m| m.rule_id == "MOLD-DRAFT");
        marks.map(|m| m.faces.clone()).collect()
    };
    let c = check(&part(4, &tray(1.5 * LEAN, 0.0), same), None);
    assert_eq!(drafts(&c), Vec::<Vec<usize>>::new());
    let c = check(&part(4, &tray(0.2 * LEAN, 0.0), same), None);
    // Faces 1 to 4 are the outside, 6 to 9 the inside.
    let mut found = drafts(&c);
    found.sort();
    assert_eq!(found, [vec![1, 2, 3, 4], vec![6, 7, 8, 9]]);
    let script = c.draft_script.expect("draft steps");
    let steps = script["commands"].as_array().expect("steps");
    let mut pulls: Vec<String> = steps
        .iter()
        .map(|s| {
            let p = &s["params"];
            format!("{} {} {}", p["faces"][0][2], p["pull"][2], p["neutral"])
        })
        .collect();
    pulls.sort();
    assert_eq!(pulls.len(), 2, "{pulls:?}");
    for (step, pull) in pulls.iter().zip(["-1.0", "1.0"]) {
        assert!(step.contains(&format!(" {pull} ")), "{step}");
        assert!(step.contains("\"origin\":[0.0,0.0,20.0]"), "{step}");
    }
}

/// The stored open box with a window in one side, its walls made to lean outward by about 1 degree:
/// the plane goes to the rim, and the window alone is the undercut, as in the upright box.
#[test]
fn a_side_hole_in_a_leaning_wall_stays_found() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/mold/parts/undercut.brep.json"
    );
    let mut b = Brep::from_json(&std::fs::read_to_string(path).expect("a part")).expect("a part");
    let window = held(&check(&b, None));
    assert!(!window.is_empty());
    let (lo, hi) = b.bbox();
    let lean = |p: &mut V| {
        for k in 0..2 {
            let mid = (lo[k] + hi[k]) / 2.0;
            p[k] = mid + (p[k] - mid) * (1.0 + 0.001 * (p[2] - lo[2]));
        }
    };
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(lean);
        let t = f.triangles[0].map(|i| f.vertices[i]);
        let side = |i: usize| machinability::geom::sub(t[i], t[0]);
        f.normal = machinability::geom::unit(machinability::geom::cross(side(1), side(2)));
    }
    for e in &mut b.edges {
        [&mut e.a, &mut e.b, &mut e.mid].into_iter().for_each(lean);
        e.normals = None;
    }
    let c = check(&b, None);
    let r = c.parting_raised.as_ref().expect("raised");
    assert!((r.to - hi[2]).abs() < 1e-6 && r.leaning, "{r:?}");
    assert_eq!(held(&c), window);
}

/// A bead round the inside of a through tube: a core of each half meets the other at the bead. In a
/// cup with the same bead the one core is held.
#[test]
fn two_cores_meet_at_a_bead_in_a_through_tube() {
    let bead = [[10.4, 20.0], [10.4, 10.0], [10.0, 10.0], [10.0, 8.0]];
    let tube = [[10.4, 8.0], [10.4, 0.0], [12.4, 0.0], [12.4, 20.0]];
    let c = check(
        &part(48, &[&tube[..], &bead, &tube[..1]].concat(), same),
        None,
    );
    assert_eq!(held(&c), [0; 0]);
    let cup = [[0.0, 0.0], [12.4, 0.0], [12.4, 20.0]];
    let floor = [[10.4, 8.0], [10.4, 2.0], [0.0, 2.0]];
    let c = check(&part(48, &[&cup[..], &bead, &floor].concat(), same), None);
    assert!(!held(&c).is_empty());
}

/// What no plane frees stays found: a rim that closes inward inside, a groove round the outside of
/// a wall that leans outward, and a hook: a post inside the tray with a head over its neck.
#[test]
fn a_real_undercut_stays_found() {
    for n in [4, 48] {
        // The wall gets thicker to the rim, so the core cannot come out.
        let closes = [
            [0.0, 0.0],
            [20.0, 0.0],
            [20.5, 20.0],
            [17.0, 20.0],
            [18.0, 2.0],
            [0.0, 2.0],
        ];
        let b = part(n, &closes, same);
        for parting in [None, Some(0.0), Some(20.0)] {
            assert!(!held(&check(&b, parting)).is_empty(), "{n}, {parting:?}");
        }
        let groove = [
            [0.0, 0.0],
            [20.0, 0.0],
            [20.2, 8.0],
            [19.0, 8.0],
            [19.0, 12.0],
            [20.3, 12.0],
            [20.5, 20.0],
            [18.0, 20.0],
            [17.5, 2.0],
            [0.0, 2.0],
        ];
        let c = check(&part(n, &groove, same), None);
        assert!(!held(&c).is_empty(), "{n}: the groove");
        let mut hook = tray(LEAN, 0.0);
        hook.pop();
        hook.extend([
            [5.0, 2.0],
            [5.0, 10.0],
            [8.0, 10.0],
            [8.0, 12.0],
            [0.0, 12.0],
        ]);
        let c = check(&part(n, &hook, same), None);
        let r = c.parting_raised.as_ref().expect("raised");
        assert!((r.to - 20.0).abs() < 1e-6, "{n}: {r:?}");
        let faces = held(&c);
        assert!(!faces.is_empty(), "{n}: the hook");
        // The outside of the tray (faces 1 to 4, or the one round face 1) is free.
        let outside = 1..=if n == 4 { 4 } else { 1 };
        assert!(!faces.iter().any(|f| outside.contains(f)), "{n}: {faces:?}");
    }
}

/// A recess that is open to the side at the plane is no closed opening: two blocks under a plate
/// leave a channel between them, which needs a stepped parting line, and it stays held.
#[test]
fn a_channel_to_the_side_stays_held() {
    let mut b = Brep {
        volume: 0.0,
        faces: vec![],
        edges: vec![],
    };
    // A bridge along Y: its section in X and Z, seen from -Y, anticlockwise.
    let s = [
        [-20.0, 0.0],
        [-10.0, 0.0],
        [-10.0, 10.0],
        [10.0, 10.0],
        [10.0, 0.0],
        [20.0, 0.0],
        [20.0, 15.0],
        [-20.0, 15.0],
    ];
    let at = |i: usize, y: f64| [s[i % 8][0], y, s[i % 8][1]];
    for i in 0..8 {
        let (p, q, r, t) = (at(i, -15.0), at(i + 1, -15.0), at(i + 1, 15.0), at(i, 15.0));
        add(&mut b, "plane", vec![[p, r, q], [p, t, r]]);
    }
    for (y, turn) in [(-15.0, false), (15.0, true)] {
        let ends = [
            [0, 1, 2],
            [0, 2, 7],
            [7, 2, 3],
            [7, 3, 6],
            [3, 4, 5],
            [3, 5, 6],
        ];
        let tri = |t: &[usize; 3]| {
            let [p, q, r] = t.map(|i| at(i, y));
            if turn { [p, r, q] } else { [p, q, r] }
        };
        add(&mut b, "plane", ends.iter().map(tri).collect());
    }
    assert!((b.volume.abs() - 30.0 * (40.0 * 15.0 - 200.0)).abs() < 1e-6);
    if b.volume < 0.0 {
        for f in &mut b.faces {
            f.triangles.iter_mut().for_each(|t| t.swap(1, 2));
            f.normal = scale(f.normal, -1.0);
        }
        b.volume = -b.volume;
    }
    let c = check(&b, None);
    assert!(held(&c).contains(&2), "{:?}", held(&c));
    assert!(c.core_faces.is_empty());
}

/// `mold make` splits the block at one plane: the core of the tray would stay loose in the lower
/// half, so the mold is refused, with the reason.
#[test]
fn mold_make_refuses_a_core_through_the_plane() {
    for turned in [false, true] {
        let b = part(4, &tray(LEAN, 0.0), if turned { over } else { same });
        let s = mold::make::MakeSettings {
            check: Settings {
                material: "abs".to_string(),
                ..Settings::default()
            },
            process: "injection".to_string(),
            mold_material: None,
            machine: "morgan-g100t".to_string(),
            crucible: None,
            crucible_cm3: None,
            add_draft: false,
            shrink_pct: None,
            part_body: "Part".to_string(),
            gate_at: None,
            cosmetic_faces: vec![],
            gate: mold::make_gate::GateKind::default(),
            cavities: 1,
            open_mold: false,
        };
        let why = mold::make::make("part", &b, &s).expect_err("a refusal");
        assert!(why.contains("does not draw such a core"), "{why}");
    }
}
